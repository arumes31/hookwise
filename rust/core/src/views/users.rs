//! User, role and identity management (user_api.py) and Microsoft Entra sign-in (auth_entra.py).

use std::collections::{BTreeMap, BTreeSet};

use minijinja::Value;
use redis::AsyncCommands;
use serde_json::{Map, Value as Json, json};
use sqlx::PgConnection;

use crate::auth::audit;
use crate::models::{USER_COLUMNS, User, insert_audit, new_id, now_naive};
use crate::pyjson::truthy;
use crate::pystr::strip;
use crate::rbac;
use crate::routes::url;
use crate::templates::isoformat;
use crate::web::{Ctx, Fail, Resp, Result, render_page};
use crate::{entra, user_sessions};

pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Option<Result<Resp>> {
    let r = match endpoint {
        "main.identity_settings" => identity_settings(cx).await,
        "main.users_list" => users_list(cx).await,
        "main.user_create" => user_create(cx).await,
        "main.user_update" => user_update(cx).await,
        "main.user_delete" => user_delete(cx).await,
        "main.user_set_password" => user_set_password(cx).await,
        "main.user_reset_mfa" => user_reset_mfa(cx).await,
        "main.user_roles_set" => user_roles_set(cx).await,
        "main.user_authorization_override" => user_authorization_override(cx).await,
        "main.user_reset_entra" => user_reset_entra(cx).await,
        "main.roles_list" => roles_list(cx).await,
        "main.role_create" => role_create(cx).await,
        "main.role_update" => role_update(cx).await,
        "main.role_delete" => role_delete(cx).await,
        "main.permission_matrix" => permission_matrix(cx).await,
        "main.entra_settings_update" => entra_settings_update(cx).await,
        "main.entra_login" => return Some(entra_login(cx).await),
        "main.entra_callback" => return Some(entra_callback(cx).await),
        _ => return None,
    };
    Some(match r {
        Ok(resp) => Ok(resp),
        // InvariantProtectionUnavailable: fail closed (the dropped transaction rolls back).
        Err(Stop::Unavailable) => Ok(Resp::json(
            503,
            &json!({"status": "error", "message": "Authorization safety check is unavailable."}),
        )),
        Err(Stop::Fail(f)) => Err(f),
    })
}

/// A view ends with a response, a Flask error, or InvariantProtectionUnavailable.
enum Stop {
    Unavailable,
    Fail(Fail),
}

impl From<Fail> for Stop {
    fn from(f: Fail) -> Self {
        Stop::Fail(f)
    }
}

impl From<anyhow::Error> for Stop {
    fn from(e: anyhow::Error) -> Self {
        Stop::Fail(e.into())
    }
}

impl From<sqlx::Error> for Stop {
    fn from(e: sqlx::Error) -> Self {
        Stop::Fail(e.into())
    }
}

type R<T> = std::result::Result<T, Stop>;

macro_rules! auth_required {
    ($cx:expr) => {
        if let Some(r) = crate::auth::required($cx).await? {
            return Ok(r);
        }
    };
}

const ENTRA_AUTO_KEY: &str = "hookwise_entra_auto_provision";
const ENTRA_VIEWER_ROLE_KEY: &str = "hookwise_entra_viewer_app_role";
const ENTRA_OPERATOR_ROLE_KEY: &str = "hookwise_entra_operator_app_role";
const INVARIANT_LOCK_ID: i64 = 0x484F_4F4C;
const LAST_MANAGER: &str = "This is the last account holding user:manage.";

fn error(status: u16, message: &str) -> Resp {
    Resp::json(status, &json!({"status": "error", "message": message}))
}

fn crash(what: &str) -> Stop {
    Stop::Fail(Fail::Error(anyhow::anyhow!("{what}")))
}

fn env_or(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}

/// `request.get_json(silent=True) or {}`; a truthy non-object breaks on `.get` (500).
fn body(cx: &Ctx) -> R<Map<String, Json>> {
    match cx.json_silent() {
        None => Ok(Map::new()),
        Some(v) if !truthy(&v) => Ok(Map::new()),
        Some(Json::Object(m)) => Ok(m),
        Some(_) => Err(crash("'list' object has no attribute 'get'")),
    }
}

/// `(d.get(key) or "")` as a string; a truthy non-string breaks on `.strip()` (500).
fn text(d: &Map<String, Json>, key: &str) -> R<String> {
    match d.get(key) {
        Some(v) if truthy(v) => v
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| crash("'object' has no attribute 'strip'")),
        _ => Ok(String::new()),
    }
}

/// `d.get(key) or []` as a list of strings (anything else fails in SQLAlchemy's `in_`).
fn str_list(d: &Map<String, Json>, key: &str) -> R<Vec<String>> {
    match d.get(key) {
        Some(Json::Array(a)) if !a.is_empty() => a
            .iter()
            .map(|v| {
                v.as_str()
                    .map(str::to_string)
                    .ok_or_else(|| crash("list item is not a string"))
            })
            .collect(),
        Some(v) if truthy(v) => Err(crash("expected a list")),
        _ => Ok(Vec::new()),
    }
}

fn iso(t: Option<chrono::NaiveDateTime>) -> Json {
    t.map_or(Json::Null, |t| Json::String(isoformat(&t, false, 'T')))
}

/// `User.to_dict()`.
fn user_dict(u: &User) -> Map<String, Json> {
    let mut m = Map::new();
    m.insert("id".into(), json!(u.id));
    m.insert("username".into(), json!(u.username));
    m.insert("role".into(), json!(u.role));
    m.insert("created_at".into(), iso(u.created_at));
    m.insert("auth_source".into(), json!(u.quelle()));
    m.insert("upn".into(), json!(u.upn));
    m.insert("is_active".into(), json!(u.aktiv()));
    m.insert("mfa_enabled".into(), json!(u.is_2fa_enabled));
    m.insert(
        "entra_bound".into(),
        json!(u.entra_oid.as_deref().is_some_and(|s| !s.is_empty())),
    );
    m.insert("entra_role".into(), json!(u.entra_role));
    m.insert("entra_role_synced_at".into(), iso(u.entra_role_synced_at));
    m.insert("is_override_active".into(), json!(u.is_override_active));
    m.insert("override_role".into(), json!(u.override_role));
    m.insert("last_login_at".into(), iso(u.last_login_at));
    m
}

async fn user_or_404(db: &mut PgConnection, id: &str) -> R<User> {
    User::get(&mut *db, id)
        .await?
        .ok_or(Stop::Fail(Fail::Abort(404)))
}

async fn reload(cx: &Ctx, id: &str) -> R<User> {
    User::get(&cx.app.db, id)
        .await?
        .ok_or(Stop::Fail(Fail::Abort(404)))
}

// ---------------- settings in Redis -------------------------------------

async fn redis_get(cx: &Ctx, key: &str) -> Option<String> {
    let mut r = cx.app.redis.clone();
    r.get(key).await.ok().flatten()
}

/// `auto_provision_aktiv()`.
async fn auto_provision_active(cx: &Ctx) -> bool {
    match redis_get(cx, ENTRA_AUTO_KEY).await {
        None => strip(&env_or("ENTRA_AUTO_PROVISION", "false")).to_lowercase() == "true",
        Some(v) => strip(&v).to_lowercase() == "true",
    }
}

fn redis_text(v: Option<String>, env: &str, default: &str) -> String {
    let raw = v.unwrap_or_else(|| env_or(env, default));
    let s = strip(&raw);
    if s.is_empty() {
        default.to_string()
    } else {
        s.to_string()
    }
}

/// `entra_app_rollen()`: claim value -> role, as a dict (equal values collapse into one entry).
async fn entra_app_roles(cx: &Ctx) -> Vec<(String, String)> {
    let mut r = cx.app.redis.clone();
    let mut vals: Vec<Option<String>> = r
        .mget(&[ENTRA_VIEWER_ROLE_KEY, ENTRA_OPERATOR_ROLE_KEY])
        .await
        .unwrap_or_default();
    vals.resize(2, None);
    let (o, v) = (vals.pop().flatten(), vals.pop().flatten());
    let viewer = redis_text(v, "ENTRA_VIEWER_APP_ROLE", "Hookwise.Viewer");
    let operator = redis_text(o, "ENTRA_OPERATOR_APP_ROLE", "Hookwise.Operator");
    let mut map: Vec<(String, String)> = vec![(viewer, "viewer".into())];
    match map.iter_mut().find(|(k, _)| *k == operator) {
        Some(e) => e.1 = "operator".into(),
        None => map.push((operator, "operator".into())),
    }
    map
}

// ---------------- the user:manage invariant ------------------------------

/// `_nutzer_mit(permission)`: active users who hold it through a role.
async fn users_with(db: &mut PgConnection, permission: &str) -> R<Vec<String>> {
    let roles: Vec<String> =
        sqlx::query_scalar("SELECT role_id FROM rbac_role_permission WHERE permission = $1")
            .bind(permission)
            .fetch_all(&mut *db)
            .await?;
    if roles.is_empty() {
        return Ok(Vec::new());
    }
    let ids: Vec<String> =
        sqlx::query_scalar("SELECT user_id FROM rbac_user_role WHERE role_id = ANY($1)")
            .bind(&roles)
            .fetch_all(&mut *db)
            .await?;
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let users: Vec<User> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {USER_COLUMNS} FROM \"user\" WHERE id = ANY($1)"
    )))
    .bind(&ids)
    .fetch_all(&mut *db)
    .await?;
    let mut out = Vec::new();
    for u in users {
        if !u.aktiv() {
            continue;
        }
        let perms = rbac::resolve_permissions_in(db, &u)
            .await
            .ok_or(Stop::Unavailable)?;
        if perms.contains(permission) {
            out.push(u.id);
        }
    }
    Ok(out)
}

/// `_invariante_sperren()`.
async fn lock_invariant(db: &mut PgConnection) -> R<()> {
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(INVARIANT_LOCK_ID)
        .execute(&mut *db)
        .await
        .map(|_| ())
        .map_err(|e| {
            tracing::error!("Beratungssperre fuer die user:manage-Invariante nicht erhalten: {e}");
            Stop::Unavailable
        })
}

/// `_wuerde_aussperren`; `before` is `g.manage_halter_vorher`.
async fn would_lock_out(
    db: &mut PgConnection,
    before: &mut Option<BTreeSet<String>>,
    user_id: &str,
    new_roles: &[String],
    deactivate: bool,
) -> R<bool> {
    lock_invariant(db).await?;
    let holders: BTreeSet<String> = users_with(db, "user:manage").await?.into_iter().collect();
    *before = Some(holders.clone());
    if !holders.contains(user_id) {
        return Ok(false);
    }
    if deactivate {
        return Ok(holders.len() <= 1);
    }
    let mut keeps = false;
    if !new_roles.is_empty() {
        let perms: Vec<String> = sqlx::query_scalar(
            "SELECT permission FROM rbac_role_permission WHERE role_id = ANY($1)",
        )
        .bind(new_roles)
        .fetch_all(&mut *db)
        .await?;
        keeps = perms.iter().any(|p| p == "user:manage");
    }
    Ok(!keeps && holders.len() <= 1)
}

/// `_invariante_verletzt()`.
async fn invariant_broken(db: &mut PgConnection, before: &Option<BTreeSet<String>>) -> R<bool> {
    if before.as_ref().is_none_or(|b| b.is_empty()) {
        return Ok(false);
    }
    Ok(users_with(db, "user:manage").await?.is_empty())
}

/// `_legacy_rolle`.
fn legacy_role(keys: &[String]) -> &'static str {
    for k in ["admin", "operator", "viewer"] {
        if keys.iter().any(|x| x == k) {
            return k;
        }
    }
    if keys.is_empty() { "viewer" } else { "user" }
}

/// `_rollen_setzen`: replace a user's assignments.
async fn set_roles(
    db: &mut PgConnection,
    granted_by: &str,
    user_id: &str,
    keys: &[String],
) -> R<()> {
    if !rbac::schema_ready() {
        return Ok(());
    }
    sqlx::query("DELETE FROM rbac_user_role WHERE user_id = $1")
        .bind(user_id)
        .execute(&mut *db)
        .await?;
    if keys.is_empty() {
        return Ok(());
    }
    let ids: Vec<String> = sqlx::query_scalar("SELECT id FROM rbac_role WHERE key = ANY($1)")
        .bind(keys)
        .fetch_all(&mut *db)
        .await?;
    for id in ids {
        sqlx::query("INSERT INTO rbac_user_role (user_id, role_id, granted_by, granted_at) VALUES ($1, $2, $3, $4)")
            .bind(user_id)
            .bind(id)
            .bind(granted_by)
            .bind(now_naive())
            .execute(&mut *db)
            .await?;
    }
    Ok(())
}

fn granted_by(cx: &mut Ctx) -> String {
    match cx.session.get("username") {
        None => "system".into(),
        Some(Json::String(s)) => s.clone(),
        Some(other) => crate::pyjson::py_str(other),
    }
}

/// `revoke_all_user_sessions` after a lifecycle change, best effort.
async fn end_sessions(cx: &mut Ctx, user_id: &str) {
    if user_sessions::revoke_others(cx, user_id, "").await.is_err() {
        tracing::warn!("Sessions of account {user_id} could not be revoked");
    }
}

// ---------------- views ---------------------------------------------------

async fn identity_settings(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    let roles = entra_app_roles(cx).await;
    let pick = |want: &str| {
        roles
            .iter()
            .find(|(_, r)| r == want)
            .map(|(v, _)| v.clone())
            .unwrap_or_default()
    };
    let (viewer, operator) = (pick("viewer"), pick("operator"));
    let auto = auto_provision_active(cx).await;
    let groups: Vec<Json> = rbac::PERMISSION_GROUPS
        .iter()
        .map(|(n, p)| json!([n, p.iter().map(|(k, t)| json!([k, t])).collect::<Vec<_>>()]))
        .collect();
    Ok(render_page(
        cx,
        200,
        "identity.html",
        vec![
            ("schema_ok", Value::from(rbac::schema_ready())),
            (
                "entra_enabled",
                Value::from(strip(&env_or("ENTRA_ENABLED", "false")).to_lowercase() == "true"),
            ),
            ("entra_tenant", Value::from(env_or("ENTRA_TENANT_ID", ""))),
            ("entra_client", Value::from(env_or("ENTRA_CLIENT_ID", ""))),
            (
                "entra_redirect",
                Value::from(env_or("ENTRA_REDIRECT_URL", "")),
            ),
            (
                "entra_secret_file",
                Value::from(env_or("ENTRA_CLIENT_SECRET_FILE", "")),
            ),
            (
                "entra_scopes",
                Value::from(env_or("ENTRA_SCOPES", "openid profile email")),
            ),
            ("entra_ready", Value::from(crate::auth::entra_active())),
            ("auto_provision", Value::from(auto)),
            ("viewer_app_role", Value::from(viewer)),
            ("operator_app_role", Value::from(operator)),
            (
                "permission_groups",
                crate::templates::from_serialize(&groups),
            ),
        ],
    )
    .await?)
}

async fn users_list(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    let users: Vec<User> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT {USER_COLUMNS} FROM \"user\" ORDER BY \"user\".username"
    )))
    .fetch_all(&cx.app.db)
    .await?;
    let mut assigned: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if rbac::schema_ready() {
        let roles: BTreeMap<String, String> =
            sqlx::query_as::<_, (String, String)>("SELECT id, key FROM rbac_role")
                .fetch_all(&cx.app.db)
                .await?
                .into_iter()
                .collect();
        for (uid, rid) in
            sqlx::query_as::<_, (String, String)>("SELECT user_id, role_id FROM rbac_user_role")
                .fetch_all(&cx.app.db)
                .await?
        {
            assigned
                .entry(uid)
                .or_default()
                .push(roles.get(&rid).cloned().unwrap_or_else(|| "?".into()));
        }
    }
    let list: Vec<Json> = users
        .iter()
        .map(|u| {
            let mut d = user_dict(u);
            let mut roles = assigned.get(&u.id).cloned().unwrap_or_default();
            roles.sort();
            d.insert("roles".into(), json!(roles));
            d.insert("effective_role".into(), json!(rbac::effective_role_key(u)));
            let source = if u.is_override_active {
                "manual_override"
            } else if u.quelle() == "entra"
                && u.entra_role.as_deref().is_some_and(|r| !r.is_empty())
            {
                "entra_app_role"
            } else {
                "local"
            };
            d.insert("authorization_source".into(), json!(source));
            Json::Object(d)
        })
        .collect();
    Ok(Resp::json(
        200,
        &json!({"users": list, "schema_ok": rbac::schema_ready()}),
    ))
}

async fn user_create(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    let d = body(cx)?;
    let username = strip(&text(&d, "username")?).to_string();
    let raw_source = text(&d, "auth_source")?;
    let source = strip(if raw_source.is_empty() {
        "local"
    } else {
        &raw_source
    })
    .to_lowercase();
    if username.is_empty() {
        return Ok(error(400, "username is required"));
    }
    if source != "local" && source != "entra" {
        return Ok(error(400, "auth_source must be local or entra"));
    }
    if User::by_username(&cx.app.db, &username).await?.is_some() {
        return Ok(error(409, "username already exists"));
    }
    if source == "entra" && !crate::auth::entra_active() {
        return Ok(error(
            409,
            "Entra ID is not configured. Set up the connection before creating Entra accounts.",
        ));
    }
    let upn = strip(&text(&d, "upn")?).to_string();
    let upn = (!upn.is_empty()).then_some(upn);
    if source == "entra" && upn.is_none() {
        return Ok(error(400, "upn is required for Entra users"));
    }
    let password = match d.get("password") {
        // Deviation from Python (ADR-010): the same minimum length as setting a password later.
        Some(Json::String(s)) if !s.is_empty() && s.chars().count() < 8 => {
            return Ok(error(400, "Password needs at least 8 characters."));
        }
        Some(Json::String(s)) if !s.is_empty() => s.clone(),
        Some(v) if truthy(v) => return Err(crash("password is not a string")),
        _ => user_sessions::token_urlsafe(32),
    };
    let roles = str_list(&d, "roles")?;
    // Deviation from Python (ADR-010): the legacy role column always follows the assignments (a free-form
    // `role` could grant admin through the legacy fallback without any assignment), and unknown keys are refused.
    if rbac::schema_ready() {
        let unique: std::collections::HashSet<&String> = roles.iter().collect();
        let known: i64 = sqlx::query_scalar("SELECT count(*) FROM rbac_role WHERE key = ANY($1)")
            .bind(&roles)
            .fetch_one(&cx.app.db)
            .await?;
        if known as usize != unique.len() {
            return Ok(error(400, "unknown role"));
        }
    }
    let role = legacy_role(&roles).to_string();
    let by = granted_by(cx);
    let id = new_id();
    let mut tx = cx.app.db.begin().await?;
    sqlx::query(
        "INSERT INTO \"user\" (id, username, password_hash, is_2fa_enabled, role, created_at, auth_source, upn, is_active, is_override_active) \
         VALUES ($1, $2, $3, false, $4, $5, $6, $7, true, false)",
    )
    .bind(&id)
    .bind(&username)
    .bind(crate::crypto::hash_password(&password).await?)
    .bind(&role)
    .bind(now_naive())
    .bind(&source)
    .bind(&upn)
    .execute(&mut *tx)
    .await?;
    set_roles(&mut tx, &by, &id, &roles).await?;
    bump_epoch(&mut tx).await?;
    tx.commit().await?;
    audit(
        cx,
        "user_create",
        None,
        &format!("User {username} created ({source})"),
    )
    .await?;
    let u = reload(cx, &id).await?;
    Ok(Resp::json(
        201,
        &json!({"status": "success", "user": user_dict(&u)}),
    ))
}

async fn user_update(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    let user_id = cx.view_arg("user_id").to_string();
    let mut tx = cx.app.db.begin().await?;
    let user = user_or_404(&mut tx, &user_id).await?;
    let d = body(cx)?;
    let mut before = None;
    if let Some(v) = d.get("is_active") {
        let active = truthy(v);
        if !active && would_lock_out(&mut tx, &mut before, &user_id, &[], true).await? {
            return Ok(error(409, LAST_MANAGER));
        }
        sqlx::query("UPDATE \"user\" SET is_active = $1 WHERE id = $2")
            .bind(active)
            .bind(&user_id)
            .execute(&mut *tx)
            .await?;
    }
    if d.contains_key("username") {
        let name = strip(&text(&d, "username")?).to_string();
        if name.is_empty() {
            return Ok(error(400, "username must not be empty"));
        }
        let taken: Option<String> =
            sqlx::query_scalar("SELECT id FROM \"user\" WHERE username = $1 AND id != $2 LIMIT 1")
                .bind(&name)
                .bind(&user_id)
                .fetch_optional(&mut *tx)
                .await?;
        if taken.is_some() {
            return Ok(error(409, "username already exists"));
        }
        sqlx::query("UPDATE \"user\" SET username = $1 WHERE id = $2")
            .bind(&name)
            .bind(&user_id)
            .execute(&mut *tx)
            .await?;
    }
    if d.contains_key("upn") {
        if user.entra_oid.as_deref().is_some_and(|s| !s.is_empty()) {
            return Ok(error(
                409,
                "This account is bound to Entra; clear the binding to edit the UPN.",
            ));
        }
        let upn = strip(&text(&d, "upn")?).to_string();
        sqlx::query("UPDATE \"user\" SET upn = $1 WHERE id = $2")
            .bind((!upn.is_empty()).then_some(upn))
            .bind(&user_id)
            .execute(&mut *tx)
            .await?;
    }
    if invariant_broken(&mut tx, &before).await? {
        return Ok(error(409, LAST_MANAGER));
    }
    bump_epoch(&mut tx).await?;
    tx.commit().await?;
    let u = reload(cx, &user_id).await?;
    audit(
        cx,
        "user_update",
        None,
        &format!("User {} updated", u.username),
    )
    .await?;
    if u.is_active == Some(false) {
        end_sessions(cx, &user_id).await;
    }
    Ok(Resp::json(
        200,
        &json!({"status": "success", "user": user_dict(&u)}),
    ))
}

async fn user_delete(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    let user_id = cx.view_arg("user_id").to_string();
    let mut tx = cx.app.db.begin().await?;
    let user = user_or_404(&mut tx, &user_id).await?;
    if cx.session.get("user_id").and_then(Json::as_str) == Some(user_id.as_str()) {
        return Ok(error(409, "You cannot delete your own account."));
    }
    let mut before = None;
    if would_lock_out(&mut tx, &mut before, &user_id, &[], true).await? {
        return Ok(error(409, LAST_MANAGER));
    }
    for table in [
        "rbac_user_role",
        "user_preference",
        "saved_history_search",
        "event_annotation",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "DELETE FROM {table} WHERE user_id = $1"
        )))
        .bind(&user_id)
        .execute(&mut *tx)
        .await?;
    }
    sqlx::query("DELETE FROM \"user\" WHERE id = $1")
        .bind(&user_id)
        .execute(&mut *tx)
        .await?;
    if invariant_broken(&mut tx, &before).await? {
        return Ok(error(409, LAST_MANAGER));
    }
    bump_epoch(&mut tx).await?;
    tx.commit().await?;
    audit(
        cx,
        "user_delete",
        None,
        &format!("User {} deleted", user.username),
    )
    .await?;
    end_sessions(cx, &user_id).await;
    Ok(Resp::json(200, &json!({"status": "success"})))
}

async fn user_set_password(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    let user_id = cx.view_arg("user_id").to_string();
    let user = reload(cx, &user_id).await?;
    if user.quelle() == "entra" {
        return Ok(error(
            409,
            "Entra accounts sign in through Microsoft; there is no local password.",
        ));
    }
    let password = match body(cx)?.get("password") {
        Some(Json::String(s)) => s.clone(),
        Some(v) if truthy(v) => return Err(crash("password is not a string")),
        _ => String::new(),
    };
    if password.chars().count() < 8 {
        return Ok(error(400, "Password needs at least 8 characters."));
    }
    let hash = crate::crypto::hash_password(&password).await?;
    let mut tx = cx.app.db.begin().await?;
    sqlx::query("UPDATE \"user\" SET password_hash = $1 WHERE id = $2")
        .bind(hash)
        .bind(&user_id)
        .execute(&mut *tx)
        .await?;
    crate::api_tokens::revoke_all(&mut tx, &user_id).await?;
    tx.commit().await?;
    audit(
        cx,
        "user_password_reset",
        None,
        &format!("Password reset for {}", user.username),
    )
    .await?;
    if user_sessions::revoke_others(cx, &user_id, "")
        .await
        .is_err()
    {
        return Ok(error(
            503,
            "Password was changed, but existing sessions could not be signed out. Retry.",
        ));
    }
    Ok(Resp::json(200, &json!({"status": "success"})))
}

async fn user_reset_mfa(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    let user_id = cx.view_arg("user_id").to_string();
    let user = reload(cx, &user_id).await?;
    if user.quelle() == "entra" {
        return Ok(error(
            409,
            "Entra accounts manage multifactor authentication in Microsoft 365.",
        ));
    }
    if !user.is_2fa_enabled && user.otp_secret.as_deref().is_none_or(str::is_empty) {
        return Ok(error(409, "No MFA is set up for this account."));
    }
    sqlx::query("UPDATE \"user\" SET otp_secret = NULL, is_2fa_enabled = false WHERE id = $1")
        .bind(&user_id)
        .execute(&cx.app.db)
        .await?;
    audit(
        cx,
        "user_mfa_reset",
        None,
        &format!("MFA reset for {}", user.username),
    )
    .await?;
    end_sessions(cx, &user_id).await;
    Ok(Resp::json(200, &json!({"status": "success"})))
}

async fn user_roles_set(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    if !rbac::schema_ready() {
        return Ok(error(503, "RBAC schema not ready"));
    }
    let user_id = cx.view_arg("user_id").to_string();
    let mut tx = cx.app.db.begin().await?;
    let user = user_or_404(&mut tx, &user_id).await?;
    let wanted = str_list(&body(cx)?, "roles")?;
    let roles: Vec<String> = sqlx::query_scalar("SELECT id FROM rbac_role WHERE key = ANY($1)")
        .bind(&wanted)
        .fetch_all(&mut *tx)
        .await?;
    if roles.len() != wanted.iter().collect::<BTreeSet<_>>().len() {
        return Ok(error(400, "unknown role"));
    }
    let mut before = None;
    if would_lock_out(&mut tx, &mut before, &user_id, &roles, false).await? {
        return Ok(error(409, LAST_MANAGER));
    }
    let by = granted_by(cx);
    set_roles(&mut tx, &by, &user_id, &wanted).await?;
    sqlx::query("UPDATE \"user\" SET role = $1 WHERE id = $2")
        .bind(legacy_role(&wanted))
        .bind(&user_id)
        .execute(&mut *tx)
        .await?;
    if invariant_broken(&mut tx, &before).await? {
        return Ok(error(409, LAST_MANAGER));
    }
    bump_epoch(&mut tx).await?;
    tx.commit().await?;
    let mut sorted = wanted.clone();
    sorted.sort();
    let shown = if sorted.is_empty() {
        "none".to_string()
    } else {
        sorted.join(", ")
    };
    audit(
        cx,
        "role_grant",
        None,
        &format!("{} -> {shown}", user.username),
    )
    .await?;
    Ok(Resp::json(
        200,
        &json!({"status": "success", "roles": sorted}),
    ))
}

async fn user_authorization_override(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    if !rbac::schema_ready() {
        return Ok(error(503, "RBAC schema not ready"));
    }
    let user_id = cx.view_arg("user_id").to_string();
    let user = reload(cx, &user_id).await?;
    if user.quelle() != "entra" {
        return Ok(error(
            409,
            "Local accounts use their normal role assignment.",
        ));
    }
    let d = body(cx)?;
    let Some(Json::Bool(active)) = d.get("is_override_active") else {
        return Ok(error(400, "is_override_active must be boolean"));
    };
    let active = *active;
    let given = text(&d, "override_role")?;
    let raw = if !given.is_empty() {
        given
    } else {
        user.override_role.clone().unwrap_or_default()
    };
    let key = strip(&raw).to_lowercase();
    let allowed = ["viewer", "operator"];
    if active && !allowed.contains(&key.as_str()) {
        return Ok(error(400, "Override role must be viewer or operator."));
    }
    if !key.is_empty() && !allowed.contains(&key.as_str()) {
        return Ok(error(400, "unknown override role"));
    }
    if !key.is_empty() {
        let exists: Option<String> =
            sqlx::query_scalar("SELECT id FROM rbac_role WHERE key = $1 LIMIT 1")
                .bind(&key)
                .fetch_optional(&cx.app.db)
                .await?;
        if exists.is_none() {
            return Ok(error(409, "override role is unavailable"));
        }
    }
    let role = if active {
        Some(key.clone())
    } else {
        user.entra_role
            .clone()
            .filter(|r| !r.is_empty())
            .or(user.role.clone())
    };
    let mut tx = cx.app.db.begin().await?;
    sqlx::query(
        "UPDATE \"user\" SET is_override_active = $1, override_role = $2, role = $3 WHERE id = $4",
    )
    .bind(active)
    .bind((!key.is_empty()).then_some(&key))
    .bind(role)
    .bind(&user_id)
    .execute(&mut *tx)
    .await?;
    bump_epoch(&mut tx).await?;
    tx.commit().await?;
    let details = if active {
        format!("{}: override={key}", user.username)
    } else {
        format!(
            "{}: override=off entra_role={}",
            user.username,
            user.entra_role
                .clone()
                .filter(|r| !r.is_empty())
                .unwrap_or_else(|| "none".into())
        )
    };
    audit(cx, "authorization_override_update", None, &details).await?;
    let u = reload(cx, &user_id).await?;
    Ok(Resp::json(
        200,
        &json!({
            "status": "success",
            "is_override_active": active,
            "override_role": u.override_role,
            "effective_role": rbac::effective_role_key(&u),
        }),
    ))
}

async fn user_reset_entra(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    let user_id = cx.view_arg("user_id").to_string();
    let user = reload(cx, &user_id).await?;
    let mut tx = cx.app.db.begin().await?;
    sqlx::query("UPDATE \"user\" SET entra_tid = NULL, entra_oid = NULL, entra_role = NULL, entra_role_synced_at = NULL WHERE id = $1").bind(&user_id).execute(&mut *tx).await?;
    bump_epoch(&mut tx).await?;
    tx.commit().await?;
    audit(
        cx,
        "entra_binding_reset",
        None,
        &format!("Entra binding reset for {}", user.username),
    )
    .await?;
    end_sessions(cx, &user_id).await;
    Ok(Resp::json(200, &json!({"status": "success"})))
}

/// `RbacRole.to_dict()`.
async fn role_dict(db: &mut PgConnection, id: &str) -> R<Map<String, Json>> {
    let (key, name, description, builtin): (String, String, Option<String>, bool) =
        sqlx::query_as("SELECT key, name, description, is_builtin FROM rbac_role WHERE id = $1")
            .bind(id)
            .fetch_one(&mut *db)
            .await?;
    let mut perms: Vec<String> =
        sqlx::query_scalar("SELECT permission FROM rbac_role_permission WHERE role_id = $1")
            .bind(id)
            .fetch_all(&mut *db)
            .await?;
    perms.sort();
    let mut m = Map::new();
    m.insert("id".into(), json!(id));
    m.insert("key".into(), json!(key));
    m.insert("name".into(), json!(name));
    m.insert("description".into(), json!(description));
    m.insert("is_builtin".into(), json!(builtin));
    m.insert("permissions".into(), json!(perms));
    Ok(m)
}

async fn roles_list(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    if !rbac::schema_ready() {
        return Ok(Resp::json(200, &json!({"roles": [], "schema_ok": false})));
    }
    let mut conn = cx.app.db.acquire().await?;
    let ids: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM rbac_role ORDER BY rbac_role.is_builtin DESC, rbac_role.key",
    )
    .fetch_all(&mut *conn)
    .await?;
    let mut counts: BTreeMap<String, i64> = BTreeMap::new();
    for rid in sqlx::query_scalar::<_, String>("SELECT role_id FROM rbac_user_role")
        .fetch_all(&mut *conn)
        .await?
    {
        *counts.entry(rid).or_default() += 1;
    }
    let mut roles = Vec::new();
    for id in ids {
        let mut d = role_dict(&mut conn, &id).await?;
        d.insert(
            "user_count".into(),
            json!(counts.get(&id).copied().unwrap_or(0)),
        );
        roles.push(Json::Object(d));
    }
    Ok(Resp::json(200, &json!({"roles": roles, "schema_ok": true})))
}

/// `set(daten.get("permissions") or [])` checked against ALL_PERMISSIONS: Ok(Ok(permissions)), or
/// Ok(Err(f"unknown permissions: {sorted(unbekannt)}")) for the 400, or the 500 where Python raised
/// TypeError (not iterable, unhashable, or `sorted` over mixed types).
fn permission_set(d: &Map<String, Json>) -> R<std::result::Result<BTreeSet<String>, String>> {
    let items: Vec<Json> = match d.get("permissions").filter(|v| truthy(v)) {
        None => Vec::new(),
        Some(Json::Array(a)) => a.clone(),
        Some(Json::String(s)) => s.chars().map(|c| Json::String(c.into())).collect(),
        Some(Json::Object(m)) => m.keys().map(|k| Json::String(k.clone())).collect(),
        Some(_) => return Err(crash("permissions is not iterable")),
    };
    let (mut known, mut strs) = (BTreeSet::new(), BTreeSet::new());
    // shortcut: numbers compare as f64 (Python compares int/float exactly); fine below 2**53.
    let mut nums: Vec<(f64, String)> = Vec::new();
    let mut none = false;
    for item in items {
        let num = match item {
            Json::String(s) if rbac::ALL_PERMISSIONS.contains(&s.as_str()) => {
                known.insert(s);
                continue;
            }
            Json::String(s) => {
                strs.insert(s);
                continue;
            }
            Json::Null => {
                none = true;
                continue;
            }
            Json::Bool(b) => (f64::from(u8::from(b)), crate::pyjson::py_repr(&item)),
            Json::Number(ref n) => (
                crate::pyjson::number(n).parse().unwrap_or(f64::NAN),
                crate::pyjson::py_repr(&item),
            ),
            _ => return Err(crash("unhashable type in permissions")),
        };
        // A set keeps the first of equal members (1 == 1.0 == True); NaN never equals itself.
        if !nums.iter().any(|(x, _)| *x == num.0) {
            nums.push(num);
        }
    }
    let kinds = usize::from(!strs.is_empty()) + usize::from(!nums.is_empty()) + usize::from(none);
    if kinds > 1 {
        return Err(crash("'<' not supported between the unknown permissions"));
    }
    nums.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
    let unknown: Vec<String> = if none {
        vec!["None".into()]
    } else if !nums.is_empty() {
        nums.into_iter().map(|(_, r)| r).collect()
    } else {
        strs.iter().map(|p| crate::pyrepr::repr_str(p)).collect()
    };
    Ok(if unknown.is_empty() {
        Ok(known)
    } else {
        Err(format!("unknown permissions: [{}]", unknown.join(", ")))
    })
}

/// `bump_epoch()`, but inside the change's transaction: a failed audit insert after the commit
/// cannot leave the new permissions behind a stale epoch.
async fn bump_epoch(tx: &mut PgConnection) -> R<()> {
    if rbac::schema_ready() {
        rbac::bump_epoch_in_tx(tx).await?;
    }
    Ok(())
}

async fn role_create(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    if !rbac::schema_ready() {
        return Ok(error(503, "RBAC schema not ready"));
    }
    let d = body(cx)?;
    let key = strip(&text(&d, "key")?).to_lowercase();
    if key.is_empty() {
        return Ok(error(400, "key is required"));
    }
    let exists: Option<String> =
        sqlx::query_scalar("SELECT id FROM rbac_role WHERE key = $1 LIMIT 1")
            .bind(&key)
            .fetch_optional(&cx.app.db)
            .await?;
    if exists.is_some() {
        return Ok(error(409, "role already exists"));
    }
    let perms = match permission_set(&d)? {
        Ok(p) => p,
        Err(msg) => return Ok(error(400, &msg)),
    };
    let name = text(&d, "name")?;
    let name = strip(if name.is_empty() { &key } else { &name }).to_string();
    let description = strip(&text(&d, "description")?).to_string();
    let id = new_id();
    let mut tx = cx.app.db.begin().await?;
    sqlx::query("INSERT INTO rbac_role (id, key, name, description, is_builtin, created_at) VALUES ($1, $2, $3, $4, false, $5)")
        .bind(&id)
        .bind(&key)
        .bind(&name)
        .bind((!description.is_empty()).then_some(description))
        .bind(now_naive())
        .execute(&mut *tx)
        .await?;
    for p in &perms {
        sqlx::query("INSERT INTO rbac_role_permission (role_id, permission) VALUES ($1, $2)")
            .bind(&id)
            .bind(p)
            .execute(&mut *tx)
            .await?;
    }
    bump_epoch(&mut tx).await?;
    tx.commit().await?;
    audit(cx, "role_create", None, &format!("Role {key} created")).await?;
    let mut conn = cx.app.db.acquire().await?;
    let role = role_dict(&mut conn, &id).await?;
    Ok(Resp::json(201, &json!({"status": "success", "role": role})))
}

async fn role_update(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    let role_id = cx.view_arg("role_id").to_string();
    let mut tx = cx.app.db.begin().await?;
    let row: Option<(String, bool)> =
        sqlx::query_as("SELECT key, is_builtin FROM rbac_role WHERE id = $1")
            .bind(&role_id)
            .fetch_optional(&mut *tx)
            .await?;
    let Some((key, builtin)) = row else {
        return Err(Stop::Fail(Fail::Abort(404)));
    };
    if builtin {
        return Ok(error(409, "built-in roles are read-only"));
    }
    let d = body(cx)?;
    if d.contains_key("name") {
        let name = text(&d, "name")?;
        let name = strip(if name.is_empty() { &key } else { &name }).to_string();
        sqlx::query("UPDATE rbac_role SET name = $1 WHERE id = $2")
            .bind(name)
            .bind(&role_id)
            .execute(&mut *tx)
            .await?;
    }
    if d.contains_key("description") {
        let description = strip(&text(&d, "description")?).to_string();
        sqlx::query("UPDATE rbac_role SET description = $1 WHERE id = $2")
            .bind((!description.is_empty()).then_some(description))
            .bind(&role_id)
            .execute(&mut *tx)
            .await?;
    }
    let mut before = None;
    if d.contains_key("permissions") {
        let new = match permission_set(&d)? {
            Ok(p) => p,
            Err(msg) => return Ok(error(400, &msg)),
        };
        if !new.contains("user:manage") {
            lock_invariant(&mut tx).await?;
            let affected: BTreeSet<String> =
                sqlx::query_scalar("SELECT user_id FROM rbac_user_role WHERE role_id = $1")
                    .bind(&role_id)
                    .fetch_all(&mut *tx)
                    .await?
                    .into_iter()
                    .collect();
            let holders: BTreeSet<String> = users_with(&mut tx, "user:manage")
                .await?
                .into_iter()
                .collect();
            before = Some(holders.clone());
            if !holders.is_empty() && holders.is_subset(&affected) {
                return Ok(error(
                    409,
                    "This role holds the last user:manage assignment.",
                ));
            }
        }
        sqlx::query("DELETE FROM rbac_role_permission WHERE role_id = $1")
            .bind(&role_id)
            .execute(&mut *tx)
            .await?;
        for p in &new {
            sqlx::query("INSERT INTO rbac_role_permission (role_id, permission) VALUES ($1, $2)")
                .bind(&role_id)
                .bind(p)
                .execute(&mut *tx)
                .await?;
        }
    }
    if invariant_broken(&mut tx, &before).await? {
        return Ok(error(
            409,
            "This role change would remove the last user:manage assignment.",
        ));
    }
    bump_epoch(&mut tx).await?;
    tx.commit().await?;
    audit(cx, "role_update", None, &format!("Role {key} updated")).await?;
    let mut conn = cx.app.db.acquire().await?;
    let role = role_dict(&mut conn, &role_id).await?;
    Ok(Resp::json(200, &json!({"status": "success", "role": role})))
}

async fn role_delete(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    let role_id = cx.view_arg("role_id").to_string();
    let row: Option<(String, bool)> =
        sqlx::query_as("SELECT key, is_builtin FROM rbac_role WHERE id = $1")
            .bind(&role_id)
            .fetch_optional(&cx.app.db)
            .await?;
    let Some((key, builtin)) = row else {
        return Err(Stop::Fail(Fail::Abort(404)));
    };
    if builtin {
        return Ok(error(409, "built-in roles cannot be deleted"));
    }
    let held: i64 = sqlx::query_scalar("SELECT count(*) FROM rbac_user_role WHERE role_id = $1")
        .bind(&role_id)
        .fetch_one(&cx.app.db)
        .await?;
    if held > 0 {
        return Ok(error(409, &format!("{held} users still hold this role")));
    }
    let mut tx = cx.app.db.begin().await?;
    sqlx::query("DELETE FROM rbac_role_permission WHERE role_id = $1")
        .bind(&role_id)
        .execute(&mut *tx)
        .await?;
    sqlx::query("DELETE FROM rbac_role WHERE id = $1")
        .bind(&role_id)
        .execute(&mut *tx)
        .await?;
    bump_epoch(&mut tx).await?;
    tx.commit().await?;
    audit(cx, "role_delete", None, &format!("Role {key} deleted")).await?;
    Ok(Resp::json(200, &json!({"status": "success"})))
}

async fn permission_matrix(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    let groups: Vec<Json> = rbac::PERMISSION_GROUPS
        .iter()
        .map(|(name, perms)| json!({"name": name, "permissions": perms.iter().map(|(k, t)| json!({"key": k, "text": t})).collect::<Vec<_>>()}))
        .collect();
    Ok(Resp::json(
        200,
        &json!({"groups": groups, "schema_ok": rbac::schema_ready()}),
    ))
}

async fn entra_settings_update(cx: &mut Ctx) -> R<Resp> {
    auth_required!(cx);
    let d = body(cx)?;
    let auto = d.get("auto_provision").is_some_and(truthy);
    let viewer = strip(&text(&d, "viewer_app_role")?).to_string();
    let operator = strip(&text(&d, "operator_app_role")?).to_string();
    if viewer.is_empty() || operator.is_empty() {
        return Ok(error(400, "Both App Role values are required."));
    }
    if viewer == operator {
        return Ok(error(400, "App Role values must be different."));
    }
    let mut r = cx.app.redis.clone();
    let stored: redis::RedisResult<()> = redis::pipe()
        .atomic()
        .set(ENTRA_AUTO_KEY, if auto { "true" } else { "false" })
        .ignore()
        .set(ENTRA_VIEWER_ROLE_KEY, &viewer)
        .ignore()
        .set(ENTRA_OPERATOR_ROLE_KEY, &operator)
        .ignore()
        .query_async(&mut r)
        .await;
    if let Err(e) = stored {
        tracing::error!("Entra-Einstellungen konnten nicht gespeichert werden: {e}");
        return Ok(error(503, "settings store unavailable"));
    }
    let details = format!(
        "auto_provision={} viewer_app_role={viewer} operator_app_role={operator}",
        if auto { "on" } else { "off" }
    );
    audit(cx, "entra_settings_update", None, &details).await?;
    Ok(Resp::json(
        200,
        &json!({"status": "success", "auto_provision": auto, "viewer_app_role": viewer, "operator_app_role": operator}),
    ))
}

// ---------------- Entra sign-in ------------------------------------------

/// `_abweisen`.
async fn refuse(cx: &mut Ctx, reason: &str, upn: &str) -> Result<Resp> {
    audit(cx, "entra_login_denied", None, &format!("{upn}: {reason}")).await?;
    cx.session.flash(
        "Sign-in was refused. Contact an administrator if this is unexpected.",
        "message",
    );
    Ok(Resp::redirect(&url("main.login", &[]), 302))
}

async fn entra_login(cx: &mut Ctx) -> Result<Resp> {
    if let Some(r) = crate::auth::untrusted_ip(cx) {
        return Ok(r);
    }
    if !crate::auth::entra_active() {
        return Ok(Resp::redirect(&url("main.login", &[]), 302));
    }
    let cfg = entra::Config::from_env();
    let http = entra::client();
    let disc = entra::discovery(&http, entra::AUTHORITY_HOST, &cfg.tenant).await?;
    let endpoint = disc
        .get("authorization_endpoint")
        .and_then(Json::as_str)
        .ok_or_else(|| anyhow::anyhow!("authorization_endpoint not found"))?;
    let flow = entra::initiate(&cfg, endpoint)?;
    let target = flow["auth_uri"].as_str().unwrap_or_default().to_string();
    cx.session.set(entra::SESSION_FLOW, flow);
    Ok(Resp::redirect(&target, 302))
}

fn claim_text(claims: &Map<String, Json>, key: &str) -> String {
    claims
        .get(key)
        .filter(|v| truthy(v))
        .map(crate::pyjson::py_str)
        .unwrap_or_default()
}

async fn entra_callback(cx: &mut Ctx) -> Result<Resp> {
    if let Some(r) = crate::auth::untrusted_ip(cx) {
        return Ok(r);
    }
    if !crate::auth::entra_active() {
        return Ok(Resp::redirect(&url("main.login", &[]), 302));
    }
    let flow = cx.session.pop(entra::SESSION_FLOW);
    let Some(flow) = flow.filter(truthy) else {
        return refuse(cx, "no active flow (state reuse or expired session)", "?").await;
    };
    let cfg = entra::Config::from_env();
    let secret = entra::read_secret(&cfg.secret_file).unwrap_or_default();
    let http = entra::client();
    let outcome = async {
        let disc = entra::discovery(&http, entra::AUTHORITY_HOST, &cfg.tenant).await?;
        entra::exchange(&http, &cfg, &secret, &disc, &flow, &cx.query).await
    }
    .await;
    let claims = match outcome {
        Err(e) => {
            tracing::error!("Entra: Token-Tausch fehlgeschlagen: {e:#}");
            return refuse(cx, "token exchange failed", "?").await;
        }
        Ok(entra::Exchange::Error(text)) => return refuse(cx, &text, "?").await,
        Ok(entra::Exchange::Claims(c)) => c,
    };
    let mapping = entra_app_roles(cx).await;
    let auto = auto_provision_active(cx).await;
    sign_in(cx, &cfg, &claims, &mapping, auto).await
}

/// Everything after a validated token: tenant, oid, App Role, account lookup/binding/provisioning,
/// role sync, the session.
async fn sign_in(
    cx: &mut Ctx,
    cfg: &entra::Config,
    claims: &Map<String, Json>,
    mapping: &[(String, String)],
    auto: bool,
) -> Result<Resp> {
    let mut token_upn = claim_text(claims, "preferred_username");
    if token_upn.is_empty() {
        token_upn = claim_text(claims, "upn");
    }
    let token_upn = strip(&token_upn).to_string();
    let upn = if token_upn.is_empty() {
        "?".to_string()
    } else {
        token_upn.clone()
    };
    if claim_text(claims, "tid") != cfg.tenant {
        return refuse(cx, "foreign tenant", &upn).await;
    }
    let oid = claim_text(claims, "oid");
    if oid.is_empty() {
        return refuse(cx, "token without oid", &upn).await;
    }
    let role_key = match entra::app_role(claims, mapping) {
        Err(entra::InvalidMapping) => {
            tracing::error!("Entra: App-Role-Mapping ist ungueltig");
            return refuse(cx, "invalid App Role mapping", &upn).await;
        }
        Ok(None) => return refuse(cx, "no recognized Hookwise App Role", &upn).await,
        Ok(Some(k)) => k,
    };
    let audit_user = rbac::audit_user(cx);
    let mut tx = cx.app.db.begin().await?;
    let mut user = find_user(&mut tx, claims).await?;
    if user.is_none() && auto && !token_upn.is_empty() {
        let id = new_id();
        let now = now_naive();
        sqlx::query(
            "INSERT INTO \"user\" (id, username, password_hash, is_2fa_enabled, role, created_at, auth_source, upn, is_active, entra_role, entra_role_synced_at, is_override_active) \
             VALUES ($1, $2, $3, false, $4, $5, 'entra', $2, true, $4, $5, false)",
        )
        .bind(&id)
        .bind(&token_upn)
        .bind(crate::crypto::hash_password(&user_sessions::token_urlsafe(32)).await?)
        .bind(role_key)
        .bind(now)
        .execute(&mut *tx)
        .await?;
        insert_audit(
            &mut *tx,
            &audit_user,
            "entra_auto_provisioned",
            None,
            Some(&format!(
                "{token_upn} created from App Role with role {role_key}"
            )),
        )
        .await?;
        user = User::get(&mut *tx, &id).await?;
    }
    let Some(user) = user else {
        drop(tx);
        return refuse(cx, "no matching HookWise account", &upn).await;
    };
    if !user.aktiv() {
        drop(tx);
        return refuse(cx, "account disabled", &upn).await;
    }
    if user.entra_oid.as_deref().is_none_or(str::is_empty) {
        sqlx::query("UPDATE \"user\" SET entra_oid = $1, entra_tid = $2 WHERE id = $3")
            .bind(&oid)
            .bind(claim_text(claims, "tid"))
            .bind(&user.id)
            .execute(&mut *tx)
            .await?;
    }
    if !token_upn.is_empty() {
        sqlx::query("UPDATE \"user\" SET upn = $1 WHERE id = $2")
            .bind(&token_upn)
            .bind(&user.id)
            .execute(&mut *tx)
            .await?;
    }
    if !save_entra_role(&mut tx, &user, role_key).await? {
        drop(tx);
        return refuse(cx, "Hookwise target role unavailable", &upn).await;
    }
    sqlx::query("UPDATE \"user\" SET last_login_at = $1 WHERE id = $2")
        .bind(now_naive())
        .bind(&user.id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    let mut user = User::get(&cx.app.db, &user.id)
        .await?
        .ok_or(Fail::Abort(404))?;
    cx.session.clear();
    cx.session.set("user_id", json!(user.id));
    cx.session.set("username", json!(user.username));
    cx.session.set("auth_source", json!("entra"));
    crate::auth::finish_sign_in(cx, &mut user).await?;
    user_sessions::start(cx, &user).await;
    audit(
        cx,
        "entra_login",
        None,
        &format!("{upn} signed in via Entra ID with App Role {role_key}"),
    )
    .await?;
    Ok(Resp::redirect(&url("main.index", &[]), 302))
}

/// `_nutzer_finden`: the tid/oid binding, else once by UPN for unbound Entra accounts.
async fn find_user(
    db: &mut PgConnection,
    claims: &Map<String, Json>,
) -> sqlx::Result<Option<User>> {
    let (tid, oid) = (claim_text(claims, "tid"), claim_text(claims, "oid"));
    let mut upn = claim_text(claims, "preferred_username");
    if upn.is_empty() {
        upn = claim_text(claims, "upn");
    }
    let upn = strip(&upn).to_string();
    if !tid.is_empty() && !oid.is_empty() {
        let bound = sqlx::query_as::<_, User>(sqlx::AssertSqlSafe(format!(
            "SELECT {USER_COLUMNS} FROM \"user\" WHERE entra_tid = $1 AND entra_oid = $2 LIMIT 1"
        )))
        .bind(&tid)
        .bind(&oid)
        .fetch_optional(&mut *db)
        .await?;
        if bound.is_some() {
            return Ok(bound);
        }
    }
    if upn.is_empty() {
        return Ok(None);
    }
    for column in ["upn", "username"] {
        let found = sqlx::query_as::<_, User>(sqlx::AssertSqlSafe(format!(
            "SELECT {USER_COLUMNS} FROM \"user\" WHERE lower(\"user\".{column}) = $1 AND \"user\".auth_source = 'entra' AND \"user\".entra_oid IS NULL LIMIT 1"
        )))
        .bind(upn.to_lowercase())
        .fetch_optional(&mut *db)
        .await?;
        if found.is_some() {
            return Ok(found);
        }
    }
    Ok(None)
}

/// `_entra_rolle_speichern`: materialise the App Role and replace older Entra assignments.
async fn save_entra_role(db: &mut PgConnection, user: &User, key: &str) -> sqlx::Result<bool> {
    let before = (user.entra_role.clone(), user.role.clone());
    sqlx::query(
        "UPDATE \"user\" SET entra_role = $1, entra_role_synced_at = $2, role = $1 WHERE id = $3",
    )
    .bind(key)
    .bind(now_naive())
    .bind(&user.id)
    .execute(&mut *db)
    .await?;
    if !rbac::schema_ready() {
        return Ok(true);
    }
    let role: Option<String> =
        sqlx::query_scalar("SELECT id FROM rbac_role WHERE key = $1 LIMIT 1")
            .bind(key)
            .fetch_optional(&mut *db)
            .await?;
    let Some(role_id) = role else {
        tracing::error!("Entra: eingebaute Zielrolle {key} existiert nicht");
        return Ok(false);
    };
    let current: BTreeSet<String> =
        sqlx::query_scalar("SELECT role_id FROM rbac_user_role WHERE user_id = $1")
            .bind(&user.id)
            .fetch_all(&mut *db)
            .await?
            .into_iter()
            .collect();
    if before != (Some(key.to_string()), Some(key.to_string()))
        || current != BTreeSet::from([role_id.clone()])
    {
        rbac::bump_epoch_in_tx(db).await?;
    }
    sqlx::query("DELETE FROM rbac_user_role WHERE user_id = $1")
        .bind(&user.id)
        .execute(&mut *db)
        .await?;
    sqlx::query("INSERT INTO rbac_user_role (user_id, role_id, granted_by, granted_at) VALUES ($1, $2, 'entra-app-role', $3)")
        .bind(&user.id)
        .bind(&role_id)
        .bind(now_naive())
        .execute(&mut *db)
        .await?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers() {
        assert_eq!(legacy_role(&[]), "viewer");
        assert_eq!(legacy_role(&["x".into()]), "user");
        assert_eq!(legacy_role(&["viewer".into(), "admin".into()]), "admin");
        assert_eq!(strip(" \x1fa b\t\n"), "a b");
        let perms = |v: Json| {
            let Json::Object(d) = json!({ "permissions": v }) else {
                unreachable!()
            };
            match permission_set(&d) {
                Ok(Ok(p)) => format!("ok {p:?}"),
                Ok(Err(msg)) => msg,
                Err(_) => "500".into(),
            }
        };
        assert_eq!(
            perms(json!(["x:y", "a'b", "dashboard:read", "x:y"])),
            "unknown permissions: [\"a'b\", 'x:y']"
        );
        assert_eq!(perms(json!(["dashboard:read"])), "ok {\"dashboard:read\"}");
        assert_eq!(perms(json!(null)), "ok {}");
        assert_eq!(perms(json!(0)), "ok {}");
        // Python: set(...) of non-strings, a string (its characters) and dict keys.
        assert_eq!(
            perms(json!([3, "dashboard:read", 1.0, true, 2.5])),
            "unknown permissions: [1.0, 2.5, 3]"
        );
        assert_eq!(perms(json!([null])), "unknown permissions: [None]");
        assert_eq!(perms(json!("ba")), "unknown permissions: ['a', 'b']");
        assert_eq!(perms(json!({"q": 1})), "unknown permissions: ['q']");
        // TypeError in Python: not iterable, unhashable, sorted() over mixed types.
        assert_eq!(perms(json!(5)), "500");
        assert_eq!(perms(json!([[1]])), "500");
        assert_eq!(perms(json!(["x", 1])), "500");
        assert_eq!(perms(json!([null, 1])), "500");
        assert_eq!(redis_text(Some("  ".into()), "UNSET_FOR_TEST_X", "D"), "D");
    }

    async fn epoch(db: &mut PgConnection) -> Option<i32> {
        sqlx::query_scalar::<_, i32>("SELECT permissions_epoch FROM rbac_meta WHERE id = 1")
            .fetch_optional(db)
            .await
            .unwrap()
    }

    /// Lookup, binding, auto-provisioning and role sync against the harness Postgres (skipped without DATABASE_URL).
    #[tokio::test]
    async fn entra_account_lookup_and_role_sync() {
        let Ok(url) = std::env::var("DATABASE_URL") else {
            return eprintln!("skipped: no DATABASE_URL");
        };
        let db = sqlx::PgPool::connect(&url).await.expect("connect");
        crate::migrate::upgrade(&db).await.expect("migrate");
        rbac::bootstrap(&db).await.unwrap();
        let mut tx = db.begin().await.unwrap();
        let id = new_id();
        sqlx::query("INSERT INTO \"user\" (id, username, password_hash, is_2fa_enabled, role, auth_source, upn, is_active, is_override_active) VALUES ($1, $2, 'x', false, 'viewer', 'entra', $3, true, false)")
            .bind(&id)
            .bind(format!("unit-{id}"))
            .bind(format!("Unit-{id}@Example.test"))
            .execute(&mut *tx)
            .await
            .unwrap();
        let claims = |tid: &str, oid: &str, upn: &str| {
            json!({"tid": tid, "oid": oid, "preferred_username": upn})
                .as_object()
                .unwrap()
                .clone()
        };
        let upn = format!("unit-{id}@example.test");
        let found = find_user(&mut tx, &claims("t", "o", &upn))
            .await
            .unwrap()
            .expect("by upn, case-insensitive");
        assert_eq!(found.id, id);
        sqlx::query("UPDATE \"user\" SET entra_oid = 'o-unit', entra_tid = 't-unit' WHERE id = $1")
            .bind(&id)
            .execute(&mut *tx)
            .await
            .unwrap();
        assert!(
            find_user(&mut tx, &claims("t", "o", &upn))
                .await
                .unwrap()
                .is_none(),
            "bound accounts are not found by upn"
        );
        assert_eq!(
            find_user(&mut tx, &claims("t-unit", "o-unit", ""))
                .await
                .unwrap()
                .map(|u| u.id),
            Some(id.clone())
        );
        assert!(
            find_user(&mut tx, &claims("other", "o-unit", ""))
                .await
                .unwrap()
                .is_none(),
            "oid is tenant-scoped"
        );
        let e0 = epoch(&mut tx).await;
        let u = User::get(&mut *tx, &id).await.unwrap().unwrap();
        assert!(save_entra_role(&mut tx, &u, "operator").await.unwrap());
        let e1 = epoch(&mut tx).await;
        assert_ne!(e0, e1, "changed authority bumps the epoch");
        let u = User::get(&mut *tx, &id).await.unwrap().unwrap();
        assert_eq!(
            (u.entra_role.as_deref(), u.role.as_deref()),
            (Some("operator"), Some("operator"))
        );
        let keys: Vec<String> = sqlx::query_scalar("SELECT r.key FROM rbac_user_role a JOIN rbac_role r ON r.id = a.role_id WHERE a.user_id = $1").bind(&id).fetch_all(&mut *tx).await.unwrap();
        assert_eq!(keys, vec!["operator".to_string()]);
        assert!(save_entra_role(&mut tx, &u, "operator").await.unwrap());
        assert_eq!(
            e1,
            epoch(&mut tx).await,
            "unchanged authority keeps the epoch"
        );
        assert!(!save_entra_role(&mut tx, &u, "no-such-role").await.unwrap());
        tx.rollback().await.unwrap();
    }
}
