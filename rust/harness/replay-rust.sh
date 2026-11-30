#!/bin/sh
# Build the Rust front door and replay the recorded cases against it. Run in the harness toolbox.
set -e
cd /src/rust/app
cargo build 2>&1 | grep -E "^(error|warning: unused)" -A8 | head -80
cd /src
rust-anything app replay . --build rust/app/target/debug/run-original "$@" 2>&1 | tail -30
