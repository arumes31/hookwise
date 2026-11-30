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
  --effect-response 'GET /service/boards=200 @rust/harness/fixtures/cw-boards.json' \
  --effect-response 'GET /service/priorities=200 []' \
  --effect-response 'GET /service/boards/1/statuses=200 @rust/harness/fixtures/cw-statuses.json' \
  --effect-response 'GET /service/boards/*/types=404 {"message": "not found"}' \
  --effect-response 'GET /service/boards/*/items=200 @rust/harness/fixtures/cw-items.json' \
  --effect-response 'GET /company/companies*=200 @rust/harness/fixtures/cw-companies.json' \
  --normalize timestamps --normalize uuids --normalize 'minute-key=\b20[0-9]{10}\b' \
  -- sh rust/harness/run-original.sh "$@"
