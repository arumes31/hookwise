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
Context: The Postgres schema is managed by 38 Alembic migrations (`migrations/versions`).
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
value <= 100000, compile error or limit hit -> no match). `rust/cutover.sh` runs every stored pattern on the recorded
payloads in both engines and refuses cutover if any result differs.
Consequences: Fuzzy `(?e)` patterns and other regex-only syntax block cutover until the user rewrites them.

## ADR-006: Alembic migrations converted to sqlx SQL
Status: accepted (2026-11-30). Refines ADR-002.
Context: Installs below the latest Alembic head must still upgrade after Python is removed.
Decision: Translate all Alembic revisions into plain-SQL migrations that the Rust binary applies, keeping the
`alembic_version` table updated revision by revision, so any old install upgrades in place. CI proves that a fresh
Rust-migrated schema equals the Alembic-migrated schema (`pg_dump --schema-only` diff) and that upgrading from each
recorded revision works. The runtime DDL in rbac/schema_bridge.py is ported as-is.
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
