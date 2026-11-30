#!/bin/sh
# Rebuild the fixture, then record the Python app (ADR-004). Run in the harness toolbox.
set -e
cd /src
python3 rust/harness/seed.py
python3 rust/harness/gen_inputs.py
rust-anything app record . --http --no-traps \
  --inputs rust/harness/inputs.jsonl \
  --ready "GET /health" \
  --db-reset "sh /src/rust/harness/reset.sh" --db-dump "sh /src/rust/harness/dump.sh" \
  --effects http --effect-env CW_URL=http-url --effect-env OLLAMA_HOST=http-url \
  --normalize timestamps --normalize uuids --normalize 'minute-key=\b20[0-9]{10}\b' \
  -- sh rust/harness/run-original.sh "$@"
