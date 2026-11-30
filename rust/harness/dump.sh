#!/bin/sh
# Prints the observable state: every table's rows (stable form) and the app's Redis keys.
set -e
python3 -I /src/rust/harness/db_state.py
python3 -I /src/rust/harness/redis_state.py dump
