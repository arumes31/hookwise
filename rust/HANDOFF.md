# Handoff (2026-11-30)

State: decisions done (ADR-001..009), harness working, no Rust code ported yet. Front door scaffolded in `rust/app`
(every request proxied to the Python app). Replay: 13/13 cases, fallback rate 100%.

Next: wave 0 in [MAP.md](MAP.md): widen the cases to every route first, then the app skeleton and the foundation units.

Read first: [MAP.md](MAP.md), [DECISIONS.md](DECISIONS.md), [research/](research/). Skill: rust-anything whole-app.md.

Gotchas found so far:
- The toolbox pg_dump is newer than Postgres 16: seed.py strips `SET transaction_timeout`.
- Session `last_seen_at` refresh is time-based (60 s): seed.py back-dates sessions so record and replay agree.
- Minute-stamped Redis keys need the `minute-key` normalizer (record.sh).
