#!/bin/sh
# Worker check: run each task once in the Python app (Celery task, in-process) and once in the
# Rust worker (examples/run_task), from the same fixture, and diff the DB, Redis and outbound
# requests they leave behind. Run in the harness toolbox:
#   docker compose -p hw-worker -f rust/harness/compose.yml run --rm -T toolbox sh rust/harness/worker-check.sh [scenario...]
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

python3 -I "$H/worker_stub.py" "$STUB_PORT" "$OUT/requests.log" &
STUB=$!
trap 'kill $STUB 2>/dev/null' EXIT
sleep 1

scenarios=${*:-$(python3 "$H/worker_scenarios.py" list)}
pass=0
fail=0
for sc in $scenarios; do
  call=$(python3 "$H/worker_scenarios.py" call "$sc")
  for side in python rust; do
    sh "$H/reset.sh"
    python3 "$H/worker_scenarios.py" setup "$sc"
    : > "$OUT/requests.log"
    if [ "$side" = python ]; then
      python3 "$H/worker_run.py" "$call" >"$OUT/$sc.$side.log" 2>&1 || true
    else
      task=$(echo "$call" | python3 -c 'import json,sys; print(json.load(sys.stdin)["task"])')
      args=$(echo "$call" | python3 -c 'import json,sys; print(json.dumps(json.load(sys.stdin)["args"]))')
      kwargs=$(echo "$call" | python3 -c 'import json,sys; print(json.dumps(json.load(sys.stdin)["kwargs"]))')
      retries=$(echo "$call" | python3 -c 'import json,sys; print(json.load(sys.stdin)["retries"])')
      "$RUN_TASK" "$task" "$args" "$kwargs" "$retries" >"$OUT/$sc.$side.log" 2>&1 || true
    fi
    python3 "$H/worker_dump.py" "$OUT/requests.log" > "$OUT/$sc.$side.dump"
  done
  if diff -u "$OUT/$sc.python.dump" "$OUT/$sc.rust.dump" > "$OUT/$sc.diff"; then
    pass=$((pass + 1)); echo "PASS $sc"
  else
    fail=$((fail + 1)); echo "FAIL $sc"; head -60 "$OUT/$sc.diff"
  fi
done
echo "worker check: $pass passed, $fail failed"
[ "$fail" -eq 0 ]
