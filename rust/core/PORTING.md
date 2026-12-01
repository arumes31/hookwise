# Working on hookwise-core

HookWise is the Rust `hookwise` binary. The Python app it replaced is kept at git tag `python-oracle` and stays the
specification for existing behaviour: every response must be byte-identical (ADR-008): status, headers, body, and
every DB row, Redis key and queued job it leaves behind. Read [../DECISIONS.md](../DECISIONS.md) (ADR-010 lists the
known deviations) and [../research/](../research/) first.

## Where things are

| Need | Use |
|---|---|
| The request (`request`, `session`, `g`) | `web::Ctx`: `cx.method`, `cx.path`, `cx.arg("q")`, `cx.query`, `cx.view_arg("config_id")`, `cx.form_get("x")`, `cx.form_has("x")`, `cx.form()`, `cx.json_silent()`, `cx.is_json()`, `cx.header("x-y")`, `cx.remote_addr`, `cx.base_url()` (`request.url_root` without the slash), `cx.request_id`, `cx.session` |
| A response | `web::Resp`: `Resp::json(status, &json!(..))` = `jsonify` (sorted keys, compact, trailing newline), `Resp::redirect(&url, 302)` = `redirect()`, `Resp::html`, `Resp::text(status, s)` = `Response(s, status)`, `Resp::new(status, content_type, bytes)` |
| `render_template` | `web::render_page(cx, status, "x.html", vec![("name", value)]).await` (adds the context processors, csrf_token, url_for, session, request) |
| `abort(404)`, `get_or_404` | `Err(Fail::Abort(404))` (the app's error handler renders it) |
| An exception | any `?` on an error type turns into the 500 page, like an unhandled exception |
| `@auth_required` | `crate::auth_required!(cx);` as the first line of the view |
| RBAC | the central guard (`rbac::guard`) already enforces `ENDPUNKT_RECHTE` before the view. In a view: `rbac::has_permission(cx, "x:y")`, `rbac::current_permissions(cx)`, `rbac::route_permission_missing(cx)` (= `routen_recht_fehlt`), `rbac::deny(cx, perm)` (= `_verweigern`) |
| `log_audit(action, config_id, details)` | `auth::audit(cx, action, config_id, details).await?` |
| `flash(msg, cat)` | `cx.session.flash(msg, cat)` |
| `url_for(endpoint, **kw)` | `routes::url("main.x", &[("k", "v")])` (path args by name, the rest as the query, in order) |
| `json.dumps(x)` | `pyjson::dumps(&v, pyjson::DUMPS)`; `separators=(",", ":")`: `pyjson::COMPACT`; `json.loads`: `pyjson::loads` (keeps key order and number text) |
| `str()`, `repr()`, truthiness of a JSON value | `pyjson::{py_str, py_repr, truthy}` |
| `str.strip()`, `.split()`, `.isspace()`, `.splitlines()`, `.casefold()`, NFKC | `pystr::{strip, split_ws, isspace, splitlines, casefold, nfkc}` (Python's whitespace and line rules, not Rust's) |
| `int(s)`, `float(s)` | `pyint::{parse_int, parse_i64, parse_float}` |
| `repr(str)` / `f"{x!r}"` | `pyrepr::repr_str` |
| Python float in JSON | `user_sessions::float_json(f)` (Python repr); `pyjson::float_repr(f)` for `str(float)` |
| `datetime.isoformat()` | `templates::isoformat(&naive, aware, 'T')` |
| `datetime.fromisoformat` | `views::history::fromisoformat_parts` (naive value + offset), `views::history::fromisoformat` (UTC) |
| `resolve_jsonpath` | `jsonpath::{resolve, resolve_str, resolve_bounded}` (jsonpath-ng 1.16, with parent pointers) |
| Routing (`evaluate_routing`, `apply_mapping`, `apply_rules`, `routing_regex_matches`, `resolve_monitor_name`) | `routing` (the one implementation for forwarding, the worker and the views) |
| `normalize_tenant_match_value`, `_global_mapping_for_tenant`, `fnmatch.fnmatchcase` | `views::tenantmap::normalize_tenant_match_value`, `forwarding::global_mapping_for_tenant`, `processing::fnmatchcase` |
| `mask_secrets`, `is_in_maintenance` | `forwarding::{mask_secrets, is_in_maintenance}` |
| Rows | `db::all(&cx.app.db, sqlx::query("SELECT ...").bind(x)).await?` -> `Vec<db::Rec>`; `db::one(..)`. `Rec` keeps Python types: `rec.s("name")`, `rec.i(..)`, `rec.f(..)`, `rec.b(..)`, `rec.ts(..)`, `rec.get(..)` (a `Cell`). For templates `rec.value()` or `rec.value_with(vec![("tags", v)])` (attribute access, datetimes with `.isoformat()`) |
| Template values from JSON | `minijinja::Value::from_serialize(&json)` |
| Fernet columns | `crypto::{encrypt_string, decrypt_string, ensure_encrypted}` (the model validators call `ensure_encrypted` on assignment) |
| Passwords | `crypto::{generate_password_hash, check_password_hash}` |
| Redis | `let mut r = cx.app.redis.clone();` with `redis::AsyncCommands`, the same key names and TTLs as Python |
| A background job (Celery `task.delay(...)` in Python) | `jobs::enqueue(&cx.app.redis, "hookwise.task_name", args, kwargs).await` (task names as in tasks.py); `AsyncResult(id)`: `jobs::result` |
| Rate limits | `limiter::{hit, test}` with `limiter::Limit::per(n, "minute")`, same key parts as flask-limiter |
| IP networks | `netutil::ip_in_network(addr, range)` (strict, like `ipaddress.ip_network`) |
| URL parsing | `pyurl::urlsplit` |

Before writing a Python-compatibility helper, look for it here first; copies drift apart (they did once, see the
`refactor(core)` commits of 2026-12-01).

Table names are Flask-SQLAlchemy's: `user`, `webhook_config`, `webhook_log`, `audit_log`,
`delivery_outbox`, ... (columns in `../research/schema_columns.txt`; `"user"` needs quotes).

## Rules that keep it identical

- Keep Python's order of side effects: what is written to the DB, Redis and the session, and
  when it is committed. A view that commits twice in Python commits twice here.
- Naive `timestamp` columns hold UTC. A datetime assigned in the request is aware (`+00:00`)
  until SQLAlchemy reloads it after commit; when a view returns such a value before reloading,
  mirror that.
- Python truthiness, `str()` of None (`"None"`), `int()`/`float()` parsing and error messages
  must match. Keep Python-era quirks (contract-inventory.md lists known ones).
- Query ordering: copy `order_by` exactly; where Python leaves order to the database, use the
  same SQL so Postgres returns the same order.
- Never log or echo secrets the Python app did not.

## Adding or changing endpoints

1. Write `pub async fn view_name(cx: &mut Ctx) -> Result<Resp>` in `src/views/<module>.rs` and answer it from the
   module's `dispatch` (`"main.view_name" =>`).
2. Add the route to `src/route_table.rs` (Flask url_map order: endpoint, rule, methods). Every request goes through
   `port::handle`, which matches it there and calls `routes::dispatch`. Give the endpoint its permission in
   `rbac::route_permission` (`ENDPUNKT_RECHTE`) unless it is one of the public or self-service endpoints listed in
   `rbac.rs`.
3. Unit-test non-trivial pure logic in the module. `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`
   and `cargo test` stay clean in `rust/core` and `rust/app` (DB tests need `DATABASE_URL`, e.g. the harness Postgres).
4. Behaviour the Python app had: add cases to `rust/harness/cases/<module>.py` (dashboard 100-199, endpoints 200-299,
   history 300-399, users 400-499, settings 500-549, tenantmap 550-599, forwarding 600-699, ingest 700-799; each
   status branch, each permission level with the fixture users `admin`, `operator`, `viewer` and anonymous, the error
   paths; extend `rust/harness/seed.py` deterministically if a case needs data) and compare with Python as below.
   New behaviour has no oracle: cover it with unit tests and the stack suite in `tests/integration`.

## Comparing with Python

The harness records the Python app, so it runs in a worktree of the `python-oracle` tag with the current `rust/`
copied over it. From the repository root:

```sh
git worktree add ../hookwise-oracle python-oracle
git archive HEAD rust | tar -x -C ../hookwise-oracle     # committed rust/ only; copy the working tree for local edits
cd ../hookwise-oracle
docker build -t hookwise-ra -f rust/harness/toolbox.Dockerfile .
docker compose -p hw-oracle -f rust/harness/compose.yml up -d pg redis --wait
docker compose -p hw-oracle -f rust/harness/compose.yml run --rm -T toolbox \
  sh -c 'sh rust/harness/record.sh && sh rust/harness/replay-rust.sh'
docker compose -p hw-oracle -f rust/harness/compose.yml run --rm -T toolbox sh rust/harness/worker-check.sh
```

`record.sh` seeds the fixture and records the Python app into `rust/app-cases/`; `replay-rust.sh` builds `rust/app`
and replays every case against the binary. Done means every case passes (591/591 at the removal; the report's
"Fallback rate: not reported" is expected, the binary has no Python fallback) and the worker check passes (17/17). Record and replay in the same session: fixture times are relative to now and cookies
expire after 31 days. `profiles.sh`, `migrate-check.sh` and `socketio-check.sh` cover env profiles, migrations and the
live feed the same way. Copy re-recorded cases back to this branch only if the recording itself changed on purpose.
