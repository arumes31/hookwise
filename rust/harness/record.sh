#!/bin/sh
# Rebuild the fixture, then record the Python app (ADR-004). Run in the harness toolbox.
# /metrics: the CPython runtime block (python_gc_*, python_info) has no Rust counterpart and the
# process_* values are per-process state, so both are masked; hookwise_* stays byte-compared.
# Truncated request ids (`uuid[:16]...`) are random; werkzeug's Allow header order comes from a
# Python set (hash-seeded per process), so method lists are masked too.
set -e
cd /src
# profiles.sh seeds under the plain env itself (HARNESS_NO_SEED) and drops the ready request
# where /health cannot answer 2xx (HARNESS_READY= under FORCE_HTTPS).
[ -n "$HARNESS_NO_SEED" ] || python3 rust/harness/seed.py
python3 rust/harness/gen_inputs.py
READY=${HARNESS_READY-GET /health}
rust-anything app record . --http --no-traps \
  --inputs rust/harness/inputs.jsonl \
  ${READY:+--ready "$READY"} \
  --db-reset "sh /src/rust/harness/reset.sh" --db-dump "sh /src/rust/harness/dump.sh" \
  --effects http --effect-env CW_URL=http-url --effect-env OLLAMA_HOST=http-url \
  --effect-response 'GET /service/boards=200 @rust/harness/fixtures/cw-boards.json' \
  --effect-response 'GET /service/priorities=200 []' \
  --effect-response 'GET /service/boards/1/statuses=200 @rust/harness/fixtures/cw-statuses.json' \
  --effect-response 'GET /service/boards/*/types=404 {"message": "not found"}' \
  --effect-response 'GET /service/boards/*/items=200 @rust/harness/fixtures/cw-items.json' \
  --effect-response 'GET /company/companies*=200 @rust/harness/fixtures/cw-companies.json' \
  --normalize timestamps --normalize uuids --normalize 'minute-key=\b20[0-9]{10}\b' \
  --normalize 'itsdangerous-ts-sig=\.[A-Za-z0-9_-]{6}\.[A-Za-z0-9_-]{27}\b' \
  --normalize 'llm-response-ms="response_ms": ?[0-9]+' \
  --normalize 'uuid-prefix16=\b[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{2}\.\.\.' \
  --normalize 'method-list=\b(?:GET|HEAD|OPTIONS|POST|PUT|PATCH|DELETE)(?:, (?:GET|HEAD|OPTIONS|POST|PUT|PATCH|DELETE))+\b' \
  --normalize 'python-runtime-metrics=(?s)\A(# HELP python_gc_objects_collected_total .*?\n)?# HELP process_virtual_memory_bytes' \
  --normalize 'process-metric-value=(?m)^process_(virtual_memory_bytes|resident_memory_bytes|start_time_seconds|cpu_seconds_total|open_fds|max_fds) .*$' \
  -- sh rust/harness/run-original.sh "$@"
# Some flows put random values (session ids, test tokens, timestamps) into the zlib-compressed
# session cookie, so how much of it two recordings share is chance. Where the recorder had to
# wildcard part of a compressed payload, compare only that a session cookie is set.
sed -i -E 's/^(set-cookie = "session=\.)[^";]*\[\.\.\][^";]*;/\1[..];/' rust/app-cases/http/*.toml
