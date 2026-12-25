# Rust port decisions

Source of truth for the Rust rewrite of hookwise. Numbered in order, never renumbered.
Workflow: https://github.com/erkamyaman/rust-anything/blob/main/skills/rust-anything/whole-app.md

## ADR-001: Big-bang cutover
Status: accepted (2026-11-30)
Context: hookwise is a Flask app (~18k lines, 106 routes, 29 Jinja templates) plus Celery worker and beat.
The user wants an in-place replacement with no data loss and no behaviour change.
Decision: Build the whole Rust app on the `feat/rust-port` branch and swap it in once. During development,
the rust-anything front door may proxy unported routes to the Python app, but only on the branch; nothing
ships until the fallback rate is 0 and `rust-anything app lift` passes. The Python code stays in the tree
until then, and deleting it is the last commit.
Consequences: No mixed Python/Rust production deployment. The cutover is one release with `rust/cutover.sh`.

## ADR-002: Alembic owns the schema until cutover
Status: accepted (2026-11-30)
Context: The Postgres schema is managed by 37 Alembic migrations (`migrations/versions`).
Decision: Rust reads and writes the existing schema unchanged. Alembic stays the migration tool until the
Python code is removed; then migrations move to sqlx with the current Alembic head as the baseline.
The Rust app refuses to start unless `alembic_version` equals the expected head.
Consequences: No schema change is allowed as part of the port.

## ADR-003: One re-login and a drained queue at cutover
Status: accepted (2026-11-30)
Context: Flask signed session cookies and Celery messages in Redis are Python-specific formats.
Decision: Stored password hashes (and any other stored hashes, signatures and encrypted values) stay
readable by Rust. Existing browser sessions are not carried over: users log in once more after cutover.
The Celery queue is drained before the worker is replaced.
Consequences: Rust does not need to verify itsdangerous cookies or consume Celery messages.

## ADR-004: Record and replay in a local Docker copy
Status: accepted (2026-11-30)
Context: Recording runs the real Python app.
Decision: Record in a local Docker stack with a throwaway Postgres and Redis. ConnectWise, LLM, Entra,
PagerDuty and customer webhook calls go to the rust-anything HTTP sink (`--effects http`). Each case compares
the HTTP response, the database dump and the outbound requests.
Consequences: Real data and real integrations are never touched by recording.

## ADR-005: PCRE2 for user routing regexes, with a cutover check
Status: accepted (2026-11-30)
Context: Routing rules use PyPI `regex` (services/routing.py:40-55): IGNORECASE, 50 ms timeout, recursion, fuzzy matching,
variable-length lookbehind. No Rust engine supports all of it.
Decision: Use PCRE2 with a match limit standing in for the timeout. Keep the original's guards (pattern <= 1000 chars,
value <= 100000, compile error or limit hit -> no match). `rust/cutover.sh` first checks that every stored pattern compiles
under PCRE2 (`hookwise check-regexes`), then evaluates every rule on each endpoint's recent payloads with the Python
release's own code in the old image (`rust/cutover_regex_sample.py`) and repeats each evaluation with PCRE2
(`hookwise check-regexes --compare`); any difference refuses the cutover before anything is stopped.
Consequences: Fuzzy `(?e)` patterns and other regex-only syntax block cutover until the user rewrites them.

## ADR-006: Alembic migrations converted to sqlx SQL
Status: accepted (2026-11-30). Refines ADR-002.
Context: Installs below the latest Alembic head must still upgrade after Python is removed.
Decision: Translate all Alembic revisions into plain-SQL migrations that the Rust binary applies, keeping Alembic's
`alembic_version` bookkeeping, so any old install upgrades in place. Like Alembic's env.py, one upgrade applies all
pending revisions in a single transaction under the same advisory lock, so a failure leaves the database at the
revision it started from. The two data migrations that need Fernet (a6c1d9e2f4b7, c8e3f1a2b5d6) are Rust steps.
The runtime DDL in rbac/schema_bridge.py is ported as-is.
Proof: before the Python code was removed, the harness `migrate-check` (tag `python-oracle`) showed the
Rust-migrated schema and data equal Alembic's, fresh and from 13 intermediate revisions. CI now proves, against
PostgreSQL (`rust/core/src/migrate.rs` tests): a fresh database migrates to head and is accepted, older and unknown
revisions are refused, and a database at revision 21 with plaintext endpoint secrets, duplicate request ids and a
legacy OTP seed upgrades to head with the values the Python migrations produce, while a refused seed rolls the whole
upgrade back. CI no longer diffs the schema against Alembic.
Consequences: Rust owns migrations after cutover; Alembic stays the reference until then.

## ADR-007: Same deployment surface, new internals
Status: accepted (2026-11-30)
Context: Deployers use docker-compose.yml / docker-compose.ghcr.yml (image ghcr.io/arumes31/hookwise).
Decision: Keep image name, compose service names, port 5000, environment variable names and defaults, volumes and the
migrate service. Ship one binary with subcommands (serve, worker, beat, migrate, bootstrap-admin, clear-cw-cache,
rotate-encryption-key). Healthchecks for worker and beat change to the binary's own checks in the shipped compose files,
documented in CHANGELOG.
Consequences: Third-party compose files that copy the old Celery healthchecks need an edit.

## ADR-008: Byte-identical HTTP responses
Status: accepted (2026-11-30)
Context: 29 Jinja templates and JSON APIs.
Decision: Status, compared headers and body bytes must match the recording; only values that differ between two runs
of the original (timestamps, ids, tokens) are wildcarded. Templates are rendered with minijinja from the original files,
unchanged. JSON responses follow Flask `jsonify` (sorted keys, ensure_ascii). Stored JSON follows Python `json.dumps`.
Consequences: Python-compatible JSON serialization and `str()` emulation are foundation code.

## ADR-009: Flask-compatible session cookies and CSRF tokens
Status: accepted (2026-11-30). Supersedes the session part of ADR-003.
Context: `rust-anything app record --http` sends fixed requests; it cannot log in or carry a fresh CSRF token between
requests, and almost every route needs both.
Decision: Rust reads and writes Flask's signed session cookie (itsdangerous URLSafeTimedSerializer, salt `cookie-session`,
HMAC-SHA1 key derivation, TaggedJSON, optional zlib) and Flask-WTF CSRF tokens (salt `wtf-csrf-token`), with the same
SECRET_KEY. Recordings use pre-signed static cookies and CSRF tokens made with a fixed test SECRET_KEY, valid for both apps.
Consequences: Users stay logged in at cutover. The Celery-queue drain from ADR-003 still applies.

## ADR-010: How the port is proven, and the deviations that remain
Context: rust-anything's per-function gate does not apply to a Flask app, but `app lift` accepts a hand-written unit crate
(fmt, clippy, tests, no `todo!`). The Python app is the specification and is deleted last (ADR-001).
Decision: done means: every endpoint answered by `rust/core` (fallback 0), `app lift` passed (591/591 recorded cases
against the pure Rust binary with the original hidden), the worker check (21 task scenarios, Python vs Rust DB/Redis/outbound
diff), migrate-check (fresh and 13 intermediate revisions, schema and data identical to Alembic), the Socket.IO check, the
end-to-end stack smoke test, a cutover rehearsal on Python-written data, extra environment profiles, and the browser suite
against both stacks. The last Python version is kept as git tag `python-oracle` (image built from it) for re-recording.
Deviations accepted (all are either random per request or have no Rust counterpart):
- `/metrics` omits the CPython runtime series (`python_gc_*`, `python_info`); `process_*` values come from `/proc`.
- Socket.IO wire framing comes from socketioxide (handshake JSON spacing, sid format); events, rooms, authorisation and
  the refusal message (`Connection rejected by server`) match.
- The 2FA QR code PNG bytes differ (the secret is random per enrolment anyway).
- zlib-compressed session cookies match byte for byte only with the system zlib (`flate2` `zlib` feature, kept).
- Entra: like msal 1.39, the ID token from the token endpoint is decoded and its nonce checked, not signature-verified;
  msal's telemetry headers are not sent.
- PCRE2 replaces the `regex` module (ADR-005); its match limit stands in for the 50 ms timeout.
- urllib3's exact network-error texts are approximations (documented in `rust/core/src/cw.rs`). JSONPath is no longer
  one: `rust/core/src/jsonpath.rs` is a full port of jsonpath-ng 1.16 with parent pointers, so `` `parent` `` and
  `match.context.value` behave as in Python (unit test `parent_matches_jsonpath_ng_1_16`).
- Werkzeug's `Allow` header order came from a Python set (random per process); Rust sorts it.
- Worker robustness beyond Celery (final review): jobs are delivered at least once (a job interrupted by a crash or kill  runs again at the next worker start; Celery acknowledged early and lost it); a forwarding exchange is bounded at 25 s  overall; JSONPath expressions nested deeper than 256 levels or 100 parentheses resolve to nothing; a beat restart keeps  its schedule (`hookwise:beat:last-run`).
- Hardening the Python app lacked (security audit of 2026-12-24): a sign-in without a password field answers like a wrong password (Python: 500 for an existing account); the 2FA step expires after 10 minutes; `GUI_TRUSTED_IPS` covers `/login` and the Entra routes; a password change revokes API tokens; MFA and Entra resets end sessions; a clone gets no HMAC secret; unknown webhook ids share one rate limit per address; dispatched outbox rows keep no arguments.
- Hardening the Python app lacked (decided after the final review): history deletes need `history:delete` even with  `RBAC_ENFORCE=log|off` and write audit entries (`delete_log`, `delete_all_logs`, `bulk_delete_logs`); `/metrics`  needs `dashboard:read` (it needed only a login); restoring a plaintext (unauthenticated JSON) backup also needs  `endpoint:write` and `secret:rotate`; user creation ignores a free-form `role` (the legacy column follows the assigned  roles), refuses unknown role keys with 400 `unknown role` and passwords under 8 characters; a delivery retries up to  the endpoint's "Maximum attempts" (max 20) and then goes to the DLQ, where Celery's `max_retries=5` left it in  `retrying`.
- A replay or retry that ends `processed` (a new ticket, or a note on the ticket already open) resolves the
  dead-lettered or failed entries it replays, up the replay chain: they become `processed` with "Resolved by replay
  <request id>" and leave the DLQ (the old error stays in `error_chain`). Python never updated the original.
- Celery's soft task limit (`CELERY_TASK_SOFT_TIME_LIMIT`, 120 s, clamped below `CELERY_TASK_TIME_LIMIT`; LLM tasks
  `LLM_TIMEOUT` + 15) is cooperative in Rust: it surfaces as `SoftTimeLimitExceeded()` at the ConnectWise, LLM and
  forwarding calls (`worker::soft_limited`), where tasks block on the network, and the task's own error handling
  records it as Python's did. Only short database and Redis waits are not interrupted (the signal could land there).
Consequences: re-recording needs the `python-oracle` tag; CI checks the Rust code (fmt, clippy, tests, migrations
against Postgres) and the image, not replay, because recordings depend on time-relative fixtures.
