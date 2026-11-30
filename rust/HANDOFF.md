# Handoff (2026-11-30)

State: decisions done (ADR-001..009), harness working, no Rust code ported yet.
- Original replays 13/13 (`rust-anything app replay .`).
- Front door (`rust/app`, binary still named `run-original`): 10/13 with `--build rust/app/target/debug/run-original`.
  The 3 failures are real: the app stores incoming request headers verbatim (order, Host, Connection) in
  webhook_log.headers, delivery_outbox.arguments and the queued job, and the scaffolded proxy (`src/original.rs`)
  rewrites them. Fix the proxy to forward headers byte-for-byte; the final Rust ingest must keep header order too.

Next (in order):
1. Probe `app wire` / `gate` / `lift` on a hand-written unit (GET /health). If they do not accept it, the done bar
   becomes `app replay --build` at 100% with an empty fallback log; that changes ADR-001 and needs the user's OK.
2. Probe one worker case (worker beside gunicorn with --pace + --effect-response, or one CLI case per task).
3. Probe a pinned clock (libfaketime) with a committed fixture, so cases replay from a fresh checkout and after
   Python is deleted. If it does not hold, write the limitation as an ADR and ask the user.
4. Widen cases per MAP.md wave 0, then foundation units.

Read first: [MAP.md](MAP.md), [DECISIONS.md](DECISIONS.md), [research/](research/). Skill: rust-anything whole-app.md.

Gotchas found so far:
- The toolbox pg_dump is newer than Postgres 16: seed.py strips `SET transaction_timeout`.
- Session `last_seen_at` refresh is time-based (60 s): seed.py back-dates sessions so record and replay agree.
- Minute-stamped Redis keys need the `minute-key` normalizer (record.sh).
- `rust/harness/test.env` holds a test-only ENCRYPTION_KEY and SECRET_KEY; never reuse them.
