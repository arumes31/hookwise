#!/bin/sh
# Worker check: run each task once in the Python app (Celery task, in-process) and once in the
# Rust worker (examples/run_task), from the same fixture, and diff the DB, Redis and outbound
# requests they leave behind. Run in the harness toolbox:
#   docker compose -p hw-worker -f rust/harness/compose.yml run --rm -T toolbox sh rust/harness/worker-check.sh [scenario...]
# fwd-dispatch-*: hookwise.dispatch_customer_webhooks on staged deliveries. A delivery that
# reaches a receiver is not covered: targets must be https on port 443 resolving only to public
# addresses with a certificate from the public roots, which no local sink can satisfy.
# *-soft-*: the stub answers slowly and the scenario sets small time limits (worker_scenarios.py
# ENV); worker_run.py arms billiard's soft-limit signal handler, as the prefork pool would.
set -e
cd /src
H=/src/rust/harness
OUT=/tmp/worker-check
STUB_PORT=8099
rm -rf "$OUT" && mkdir -p "$OUT"
unset HTTP_PROXY HTTPS_PROXY http_proxy https_proxy
export CW_URL="http://127.0.0.1:$STUB_PORT/v4_6_release/apis/3.0"
export OLLAMA_HOST="http://127.0.0.1:$STUB_PORT"
export HOOKWISE_ROOT=/src
export CW_CONNECT_TIMEOUT=2 CW_READ_TIMEOUT=5

[ -f "$H/seed.sql" ] || python3 "$H/seed.py" >/dev/null
(cd rust/core && cargo build --example run_task 2>&1 | grep -E "^(error|warning)" -A8 | head -60)
RUN_TASK=/src/rust/core/target/debug/examples/run_task

# Every scenario resets the shared Postgres/Redis: a second check (another toolbox container in
# the same compose project) would corrupt this one's state, so hold an advisory lock (it
# survives the schema resets) and refuse to start while another check holds it.
if [ "$(psql -tAc 'select pg_try_advisory_lock(7710)')" != t ]; then
  echo "worker check: another worker check is using this database (compose project); use another -p" >&2
  exit 2
fi
psql -qc 'select pg_advisory_lock(7710); select pg_sleep(86400)' >/dev/null 2>&1 &
LOCK=$!
python3 -I "$H/worker_stub.py" "$STUB_PORT" "$OUT/requests.log" &
STUB=$!
trap 'kill $STUB $LOCK 2>/dev/null' EXIT
sleep 1

scenarios=${*:-$(python3 "$H/worker_scenarios.py" list)}
pass=0
fail=0
for sc in $scenarios; do
  call=$(python3 "$H/worker_scenarios.py" call "$sc")
  scenv=$(python3 "$H/worker_scenarios.py" env "$sc")
  for side in python rust; do
    sh "$H/reset.sh"
    python3 "$H/worker_scenarios.py" setup "$sc"
    : > "$OUT/requests.log"
    if [ "$side" = python ]; then
      env $scenv python3 "$H/worker_run.py" "$call" >"$OUT/$sc.$side.log" 2>&1 || true
    else
      task=$(echo "$call" | python3 -c 'import json,sys; print(json.load(sys.stdin)["task"])')
      args=$(echo "$call" | python3 -c 'import json,sys; print(json.dumps(json.load(sys.stdin)["args"]))')
      kwargs=$(echo "$call" | python3 -c 'import json,sys; print(json.dumps(json.load(sys.stdin)["kwargs"]))')
      retries=$(echo "$call" | python3 -c 'import json,sys; print(json.load(sys.stdin)["retries"])')
      env $scenv "$RUN_TASK" "$task" "$args" "$kwargs" "$retries" >"$OUT/$sc.$side.log" 2>&1 || true
    fi
    python3 "$H/worker_dump.py" "$OUT/requests.log" > "$OUT/$sc.$side.dump"
  done
  missing=$(python3 "$H/worker_scenarios.py" expect "$sc" | while IFS= read -r want; do
    case "$want" in
      !*) ! grep -qF -- "${want#!}" "$OUT/$sc.python.dump" || echo "unexpected: ${want#!}" ;;
      *) grep -qF -- "$want" "$OUT/$sc.python.dump" || echo "missing: $want" ;;
    esac
  done)
  if [ -n "$missing" ]; then
    fail=$((fail + 1)); echo "FAIL $sc (expectation)"; echo "$missing"
  elif diff -u "$OUT/$sc.python.dump" "$OUT/$sc.rust.dump" > "$OUT/$sc.diff"; then
    pass=$((pass + 1)); echo "PASS $sc"
  else
    fail=$((fail + 1)); echo "FAIL $sc"; head -60 "$OUT/$sc.diff"
  fi
done

# Runtime smoke test: the Rust worker loop picks up a queued job and a due scheduled job,
# stores the polled results and keeps its heartbeat.
if [ -z "$*" ]; then
  sh "$H/reset.sh"
  (cd rust/core && cargo build --example worker 2>&1 | grep -E "^error" -A8 | head -20)
  /src/rust/core/target/debug/examples/worker >"$OUT/worker.log" 2>&1 &
  WORKER=$!
  if python3 - <<'EOF'
import json, time, redis
r = redis.Redis(host="redis")
r.lpush("hookwise:jobs", json.dumps({"id": "smoke-1", "task": "hookwise.run_llm_rca", "args": ["x", {"a": 1}, None], "kwargs": {}, "retries": 0}))
r.zadd("hookwise:jobs:scheduled", {json.dumps({"id": "smoke-2", "task": "hookwise.run_llm_test", "args": ["hi"], "kwargs": {}, "retries": 0}): time.time() - 1})
for _ in range(40):
    if r.get("hookwise:job-result:smoke-1") and r.get("hookwise:job-result:smoke-2") and r.get("hookwise:worker:heartbeat"):
        break
    time.sleep(0.5)
want1 = {"status": "SUCCESS", "result": {"status": "ok", "rca": "Check the disk."}}
want2 = {"status": "SUCCESS", "result": {"status": "success", "result": "Check the disk."}}
got1 = json.loads(r.get("hookwise:job-result:smoke-1") or "null")
got2 = json.loads(r.get("hookwise:job-result:smoke-2") or "null")
ttl = r.ttl("hookwise:worker:heartbeat")
ok = got1 == want1 and got2 == want2 and 0 < ttl <= 30 and r.zcard("hookwise:jobs:scheduled") == 0
print("results:", got1, got2, "heartbeat ttl:", ttl)
raise SystemExit(0 if ok else 1)
EOF
  then pass=$((pass + 1)); echo "PASS worker-runtime"; else fail=$((fail + 1)); echo "FAIL worker-runtime"; tail -20 "$OUT/worker.log"; fi
  kill $WORKER 2>/dev/null || true
fi
echo "worker check: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
