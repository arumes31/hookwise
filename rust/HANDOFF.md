# Handoff (2026-12-01)

State: the port is complete and lifted; the Python app is still in the tree as the oracle until the final checks pass.
- `rust/app` is a pure Rust app (`app lift` passed: 591/591 recorded cases against the binary with the original hidden).
  The binary is `hookwise` (serve, worker, beat, migrate, bootstrap-admin, clear-cw-cache, rotate-encryption-key,
  check-regexes, healthcheck). All logic is in `rust/core`.
- Deployment switched (ADR-007): root `Dockerfile` builds the binary; compose runs the Rust commands and healthchecks;
  `rust/harness/stack_smoke.py` passed end to end on the real stack (web, outbox, job queue, worker, ConnectWise mock).
- CI rewritten for Rust (fmt, clippy -D warnings, tests with Postgres, cargo-audit; image pipeline runs hookwise migrate).
- README, CHANGELOG, ADR-010 written. Git tag `python-oracle` marks the last commit where Python runs.
- Other checks: worker-check.sh 15/15, migrate-check.sh (fresh + 13 revisions), socketio-check.sh.

In flight (verification agents): cutover rehearsal on Python-written data (`rust/cutover.sh`), extra environment profiles
(ProxyFix/HTTPS CSRF, Basic auth, trusted IPs, RBAC log/off, FORCE_HTTPS, rate limits) plus forwarding delivery in
worker-check, and the Playwright suite in `tests/integration` adapted to run against both stacks.

Next (in order):
1. Merge those results; fix any difference they find; re-run record + replay (needs the Python app) and the stack smoke.
2. Last commit (ADR-001): delete the Python app (hookwise/, app.py, worker.py, clear_cache.py, test_cw_connectivity.py,
   migrations/, requirements*.txt, pyproject.toml, mypy.ini, tests/ except tests/integration, Python CI bits).
   Re-recording afterwards needs `git worktree add <dir> python-oracle`.
3. Open the PR (draft), wait for CI, request CodeRabbit review (see the user's CLAUDE.md).

Gotchas:
- Recording runs all cases in one server start; state carries across cases in name order. Avoid running a record across
  00:00 UTC (fixtures and stats windows are relative to "now" and "today").
- Templates are CRLF on Windows checkouts; the loader normalises newlines as Jinja does. wire.sh strips CRs.
- Session cookies must be zlib-compressed with real zlib (flate2 `zlib` feature) to match bytes.
- Random values (session ids, replay request ids, uuid prefixes, itsdangerous timestamps) are masked by the harness.
- `rust/harness/test.env` holds a test-only ENCRYPTION_KEY and SECRET_KEY; never reuse them.
