#!/bin/sh
# Puts Postgres and Redis back to the seeded fixture (rust/harness/seed.sql, redis-seed.json).
set -e
export PGOPTIONS="-c client_min_messages=warning"
H=/src/rust/harness
psql -q -v ON_ERROR_STOP=1 -c 'DROP SCHEMA public CASCADE; CREATE SCHEMA public;' >/dev/null
psql -q -v ON_ERROR_STOP=1 -f "$H/seed.sql" >/dev/null
python3 -I "$H/redis_state.py" load "$H/redis-seed.json"
