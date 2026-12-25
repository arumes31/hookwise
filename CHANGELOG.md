# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

### Added
- History: a "Clear dead letter queue" button (`POST /api/history/dlq/clear`, needs `history:delete`) deletes
  every dead-lettered delivery after a confirmation and writes a `clear_dead_letters` audit entry.

### Security
- Form bodies are parsed in linear time before the CSRF check, and a multipart boundary may have at most 70
  characters; before, one unauthenticated request could keep a worker thread busy.
- `HEAD` requests run a view as `GET`, so they can no longer reach code that writes without a CSRF check.
- Forwarding checks the IPv4 address behind a NAT64 address (`64:ff9b::/96`) before it contacts a target.
- **Upgrade note:** HookWise no longer starts with the sample `SECRET_KEY` from `.env.example`, and does not create
  or reset the `admin` account with the sample `GUI_PASSWORD`. After setting a new `SECRET_KEY` everyone signs in again.
- The Compose files run the app as the PostgreSQL role `hookwise_app` (`DATABASE_APP_USER`), which can only read and
  write rows. `hookwise migrate` creates it; without the variable nothing changes.
- The Compose files turn on Redis' append-only file, so a crash no longer brings back signed-out sessions or loses
  queued jobs. An existing volume is converted at the first start.
- Changing or resetting a password also revokes the account's API tokens; an MFA or Entra reset ends its sessions.
- The code step of a sign-in must follow the password within 10 minutes.
- `GUI_TRUSTED_IPS` also covers the sign-in page and the Microsoft sign-in.
- A sign-in without a password field gets the same answer whether or not the account exists.
- Cloning an endpoint no longer copies its HMAC secret; the copy uses its own bearer token until a secret is set.
- Requests for unknown endpoint ids share one rate limit per source address, and an endpoint whose stored bearer
  token is empty refuses every request.
- Slow connections are closed: 75 seconds for the headers, 60 seconds for the body.
- Exporting the configuration and replaying a single delivery are written to the audit log. Feedback entries are cut
  to 2,000 characters, an account can save 100 history searches, and an endpoint can have 200 routing rules.
- The delivery outbox drops its copy of payload and headers once a job is queued.
- Deleting history needs `history:delete` even with `RBAC_ENFORCE=log` or `off`, and is audited.
- `/metrics` needs `dashboard:read` (every built-in role has it); before, any signed-in account could read it.
- Restoring a plaintext (unencrypted JSON) backup also needs `endpoint:write` and `secret:rotate`.
- Creating a user ignores a free-form `role` field (the legacy role follows the assigned roles), refuses unknown
  role keys with 400 and passwords shorter than 8 characters.

### Fixed
- Two alerts with the same summary that arrive at the same moment share one ticket. A second one can still appear while
  ConnectWise takes longer than 45 seconds to answer.
- A delivery whose endpoint allows more than 6 attempts now retries up to that number and then goes to the
  dead-letter queue; before it stopped after 6 and stayed in `retrying`.
- Replaying or retrying a dead-lettered or failed delivery now removes it from the dead-letter queue once the
  replay succeeds (new ticket or a note on the open ticket); before, the original stayed in the queue forever.

### Changed
- CI: `cargo-deny` (RustSec advisories, licences, banned crates and registries, policy in `deny.toml`) replaces
  `cargo-audit`, and `cargo-machete` fails the build on unused dependencies.
- **Rewritten in Rust (in-place replacement).** The Flask web app, Celery worker and beat,
  Flask-SocketIO live feed and Flask CLI are replaced by one `hookwise` binary
  (`serve`, `worker`, `beat`, `migrate`, `bootstrap-admin`, `clear-cw-cache`,
  `rotate-encryption-key`, `check-regexes`, `healthcheck`). Same image, service names,
  port 5000, environment variables, volumes, templates and static files.
  - Responses are byte-identical to the Python release on the 591 recorded cases
    (every route, permission level and error path), with the same database rows,
    Redis keys and queued work; see `rust/DECISIONS.md` and `rust/MAP.md`.
  - Existing data stays: password hashes, Fernet-encrypted columns, backups, the
    session registry and signed-in session cookies keep working.
  - Schema migrations are plain SQL embedded in the binary and keep Alembic's
    `alembic_version` bookkeeping, so a database at any earlier revision upgrades.
- **Background jobs** use a Redis job queue (`hookwise:jobs`) instead of Celery. Drain the
  Celery queue before switching; `rust/cutover.sh` does this. `hookwise migrate` and
  `hookwise worker` refuse to start while Celery's `celery` list or `unacked` hash in Redis
  still holds jobs (`HOOKWISE_IGNORE_CELERY_QUEUE=true` starts anyway; those jobs then never run).
  Replace the compose file with the new one before switching; do not just `up` the old one
  with the new image.
- **Migrations** apply all pending revisions in one transaction, as Alembic did: a failed
  upgrade leaves the database at the revision it started from.
- **Only PostgreSQL is supported.** SQLite support was dropped; `DATABASE_URL` must point to
  PostgreSQL.
- **Settings no longer read**: `RBAC_SCHEMA_BOOTSTRAP`, `RBAC_STRICT_ROUTES` and
  `SOCKETIO_ASYNC_MODE` have no effect and can be removed from `.env`.
- **`CELERY_CONCURRENCY`** (default 20) is passed to the worker by the compose files again;
  it sets the Rust worker's concurrency (`WORKER_CONCURRENCY` takes precedence).
- **Routing regexes** run on PCRE2 instead of the Python `regex` module. Patterns that need
  `regex`-only syntax (fuzzy matching) no longer compile; `hookwise check-regexes` lists them
  and the cutover script refuses to switch until they are rewritten.
- **Healthchecks**: `hookwise healthcheck web|worker|beat` replaces the Python one-liners,
  `celery inspect ping` and the beat schedule-file check (worker and beat refresh Redis
  heartbeat keys). `/health/services` reports the worker from its heartbeat.
- **`/metrics`** no longer includes the CPython runtime series (`python_gc_*`,
  `python_info`); the `hookwise_*` and `process_*` series are unchanged.
- **CI**: Rust format, clippy, tests against PostgreSQL and `cargo audit` replace ruff,
  mypy, pytest, pip-audit and the Alembic drift checks.

## [2.4.0]

### Changed
- **Dependencies**: Upgraded `python-dotenv` to `1.2.4`. 
  - *Note on default behavior*: `python-dotenv` 1.2.4 introduces changes to symlink resolution during `.env` discovery, and stops forcing `0o600` file permissions on newly written or updated `.env` files. 
  - *Impact on HookWise*: HookWise reads the `.env` file from the default path (which does not depend on symlink resolution) and does not write to `.env` programmatically. Therefore, these upstream changes do not require codebase modifications, and `load_dotenv()` will continue to function without passing `follow_symlinks=True`.
