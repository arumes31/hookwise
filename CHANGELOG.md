# Changelog

All notable changes to this project will be documented in this file.

## [Unreleased]

### Changed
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
  Celery queue before switching; `rust/cutover.sh` does this.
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
