# Porting a module to hookwise-core

The Python app (`hookwise/`) is the specification. Every response must be byte-identical
(ADR-008): status, headers, body, and every DB row, Redis key and queued job it leaves behind.
Read [../DECISIONS.md](../DECISIONS.md) and [../research/](../research/) first.

## Where things are

| Need | Use |
|---|---|
| The request (`request`, `session`, `g`) | `web::Ctx`: `cx.method`, `cx.path`, `cx.arg("q")`, `cx.query`, `cx.view_arg("config_id")`, `cx.form_get("x")`, `cx.form_has("x")`, `cx.form()`, `cx.json_silent()`, `cx.header("x-y")`, `cx.remote_addr`, `cx.base_url()` (`request.url_root` without the slash), `cx.request_id`, `cx.session` |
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
| Python float in JSON | `user_sessions::float_json(f)` (Python repr); `pyjson::float_repr(f)` for `str(float)` |
| `datetime.isoformat()` | `templates::isoformat(&naive, aware, 'T')` |
| `repr(str)` / `f"{x!r}"` | `pyrepr::repr_str` |
| Rows | `db::all(&cx.app.db, sqlx::query("SELECT ...").bind(x)).await?` -> `Vec<db::Rec>`; `db::one(..)`. `Rec` keeps Python types: `rec.s("name")`, `rec.i(..)`, `rec.f(..)`, `rec.b(..)`, `rec.ts(..)`, `rec.get(..)` (a `Cell`). For templates `rec.value()` or `rec.value_with(vec![("tags", v)])` (attribute access, datetimes with `.isoformat()`) |
| Template values from JSON | `minijinja::Value::from_serialize(&json)` |
| Fernet columns | `crypto::{encrypt_string, decrypt_string, ensure_encrypted}` (the model validators call `ensure_encrypted` on assignment) |
| Passwords | `crypto::{generate_password_hash, check_password_hash}` |
| Redis | `let mut r = cx.app.redis.clone();` with `redis::AsyncCommands`, the same key names and TTLs as Python |
| Celery `task.delay(...)` | `jobs::enqueue(&cx.app.redis, "hookwise.task_name", args, kwargs).await` (task names as in tasks.py); `AsyncResult(id)`: `jobs::result` |
| Rate limits | `limiter::{hit, test}` with `limiter::Limit::per(n, "minute")`, same key parts as flask-limiter |
| IP networks | `netutil::ip_in_network(addr, range)` (strict, like `ipaddress.ip_network`) |
| URL parsing | `pyurl::urlsplit` |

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

## Adding endpoints

1. Write `pub async fn view_name(cx: &mut Ctx) -> Result<Resp>` in your module under
   `src/views/<module>.rs` and answer it from the module's `dispatch` (`"main.view_name" =>`).
2. List the endpoint in `rust/harness/wired/<module>.txt`.
3. Add cases to `rust/harness/cases/<module>.py` in your number range (dashboard 100-199,
   endpoints 200-299, history 300-399, users 400-499, settings 500-549, tenantmap 550-599,
   forwarding 600-699, ingest 700-799). Cover each status branch, each permission level
   (fixture users `admin`, `operator`, `viewer`, anonymous) and the error paths. The fixture is
   built by `rust/harness/seed.py`; extend it there if a case needs data (keep it deterministic).
4. Record the original and replay the Rust build in your own compose project:

   ```sh
   docker compose -p hw-<module> -f rust/harness/compose.yml up -d pg redis --wait
   docker compose -p hw-<module> -f rust/harness/compose.yml run --rm -T toolbox \
     sh -c 'sh rust/harness/record.sh && sh rust/harness/wire.sh && sh rust/harness/replay-rust.sh'
   ```

   Done means every case passes and none of your endpoints falls back. `cargo test` and
   `cargo clippy` in `rust/core` stay clean. Unit-test non-trivial pure logic in the module.

Shared files (`web.rs`, `templates.rs`, `db.rs`, `rbac.rs`, `auth.rs`, ...): change them only to
fix a real incompatibility, keep the change small, and say so in your report.
