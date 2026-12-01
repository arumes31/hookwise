#!/bin/sh
# Record the Python app and replay the Rust build under env profiles the default recording
# (test.env only) does not cover. Run in the harness toolbox:
#   docker compose -p hw-profiles -f rust/harness/compose.yml up -d pg redis --wait
#   docker compose -p hw-profiles -f rust/harness/compose.yml run --rm -T -e CARGO_BUILD_JOBS=4 \
#     toolbox sh rust/harness/profiles.sh [profile...]
# Per profile: seed under the plain env, apply profiles/<cases>.sql if present, record
# profiles/<cases>.py with the profile's env (the original and the Rust binary both inherit it)
# and replay. The committed default recording in rust/app-cases is moved aside and put back at
# the end; each profile's recording and replay report stay in rust/harness/profile-out/<name>.
set -e
cd /src
H=rust/harness
OUT=$H/profile-out
SAVED=/tmp/app-cases-default
VARS="USE_PROXY PROXY_FIX_COUNT GUI_BASIC_AUTH GUI_TRUSTED_IPS RBAC_ENFORCE FORCE_HTTPS HTTPS_ORIGIN HARNESS_KEEP_LIMITS"
ALL="proxy basic trusted trusted-proxy rbac-log rbac-off https https-origin https-foreign ratelimit"

# name -> "<case file> <env...>"
spec() {
  case "$1" in
    proxy) echo "proxy USE_PROXY=true PROXY_FIX_COUNT=1" ;;
    basic) echo "basic GUI_BASIC_AUTH=true" ;;
    trusted) echo "trusted GUI_TRUSTED_IPS=10.0.0.0/8" ;;
    trusted-proxy) echo "trusted GUI_TRUSTED_IPS=10.0.0.0/8 USE_PROXY=true PROXY_FIX_COUNT=1" ;;
    rbac-log) echo "rbac RBAC_ENFORCE=log" ;;
    rbac-off) echo "rbac RBAC_ENFORCE=off" ;;
    https) echo "https FORCE_HTTPS=true" ;;
    https-origin) echo "https FORCE_HTTPS=true HTTPS_ORIGIN=https://127.0.0.1" ;;
    https-foreign) echo "https FORCE_HTTPS=true HTTPS_ORIGIN=https://hookwise.example.test" ;;
    ratelimit) echo "ratelimit HARNESS_KEEP_LIMITS=1" ;;
    *) echo "unknown profile: $1" >&2; exit 2 ;;
  esac
}

for v in $VARS; do unset "$v"; done
rm -rf "$SAVED" && cp -a rust/app-cases "$SAVED"
trap 'rm -rf rust/app-cases && cp -a "$SAVED" rust/app-cases; rm -f $H/seed.sql' EXIT
mkdir -p "$OUT"
summary=""
for name in ${*:-$ALL}; do
  set -- $(spec "$name")
  cases=$1
  shift
  envs="$*"
  # /health is 400 under FORCE_HTTPS, so that server is ready when its port opens.
  ready="GET /health"
  case "$envs" in *FORCE_HTTPS=true*) ready="" ;; esac
  rm -rf rust/app-cases "$OUT/$name"
  python3 $H/seed.py </dev/null >"$OUT/$name.seed.log" 2>&1
  if [ -f "$H/profiles/$cases.sql" ]; then cat "$H/profiles/$cases.sql" >> $H/seed.sql; fi
  # shellcheck disable=SC2086
  env $envs HARNESS_NO_SEED=1 HARNESS_READY="$ready" HARNESS_CASES="profiles/$cases.py" \
    sh $H/record.sh </dev/null >"$OUT/$name.record.log" 2>&1 || echo "record failed: $name (see $OUT/$name.record.log)"
  # shellcheck disable=SC2086
  env $envs sh $H/replay-rust.sh </dev/null >"$OUT/$name.replay.log" 2>&1 || true
  cp -a rust/app-cases "$OUT/$name" 2>/dev/null || true
  line="$name: $(grep -m1 '^Passed:' rust/app-cases/replay-report.md 2>/dev/null || echo 'no replay report')"
  echo "$line"
  summary="$summary$line
"
done
echo "== profiles"
printf '%s' "$summary"
