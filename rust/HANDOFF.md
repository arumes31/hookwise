# Handoff (2026-11-30, evening)

State: the Rust core is in place and module ports run in parallel.
- `rust/core` (hookwise-core) is a hand-written unit crate wired into the front door (`rust/app`).
  It runs the whole Flask request cycle (see `rust/core/PORTING.md`). `app lift` accepts
  non-bridge unit crates (it runs fmt/clippy/test plus the "no todo!" check on `src/port.rs`).
- In Rust and verified: /health, /readyz, sign-in/2FA/logout/account routes, /w/<id> ingest
  (outbox + job queue), Socket.IO live feed (`rust/harness/socketio-check.sh`), CLI commands
  (`src/cli.rs`, not wired to a binary yet). Replay: 28/28 cases against the Rust build.
- Module ports in flight (one git worktree each, merged back by the coordinator):
  processing/worker (tasks.py, client.py, routing, dry-run, /api/cw/*), forwarding, dashboard
  (+ static, metrics, health/services), endpoints, history, users + Entra, settings + backups
  + tenantmap, migrations (ADR-006 SQL + `src/migrate.rs`).

Next (in order):
1. Merge each finished worktree branch into feat/rust-port: `git merge <branch>`, regenerate
   wiring with `sh rust/harness/wire.sh`, re-record everything with `record.sh`, replay with
   `replay-rust.sh`. Fix cross-module breakage.
2. When every endpoint is wired and replay is 100% with fallback 0: rename the front door to
   `hookwise`, give `rust/app` subcommands (serve, worker, beat, migrate, bootstrap-admin,
   clear-cw-cache, rotate-encryption-key; ADR-007), run `rust-anything app lift .`.
3. Ship (MAP wave 6): Dockerfile, compose commands/healthchecks, `rust/cutover.sh`, CHANGELOG,
   README; delete the Python app last (ADR-001).

Read first: [MAP.md](MAP.md), [DECISIONS.md](DECISIONS.md), [core/PORTING.md](core/PORTING.md).

Gotchas found so far:
- Templates are CRLF on Windows checkouts; the loader normalises newlines as Jinja does.
- Session cookies must be zlib-compressed with real zlib (flate2 `zlib` feature) to match bytes.
- Server-side session ids are random: `redis_state.py` masks them as `<sid>`.
- Recording runs all cases in one server start; state carries across cases in name order.
- The toolbox pg_dump is newer than Postgres 16: seed.py strips `SET transaction_timeout`.
- `rust/harness/test.env` holds a test-only ENCRYPTION_KEY and SECRET_KEY; never reuse them.
