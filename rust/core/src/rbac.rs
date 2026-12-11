//! RBAC: the permission catalog, role presets, the route table, permission resolution with the
//! epoch counter, and the central route guard (hookwise/rbac/).

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};

use serde_json::{Value as Json, json};
use sqlx::Row;

use crate::models::{User, insert_audit};
use crate::pyjson::truthy;
use crate::web::{Ctx, Resp, Result, render_page};

pub const PERMISSION_GROUPS: &[(&str, &[(&str, &str)])] = &[
    (
        "Dashboard",
        &[("dashboard:read", "Dashboard, KPIs and analytics")],
    ),
    (
        "Endpoints",
        &[
            ("endpoint:read", "List, detail drawer, export"),
            ("endpoint:write", "Create, edit, clone, import"),
            ("endpoint:archive", "Archive and restore"),
            ("endpoint:test", "Test webhook and dry run"),
        ],
    ),
    (
        "Secrets",
        &[
            ("secret:reveal", "Show bearer token and HMAC secret"),
            ("secret:rotate", "Rotate tokens"),
        ],
    ),
    (
        "History",
        &[
            ("history:read", "Delivery history, payloads, diagnosis"),
            ("history:retry", "Retry and resend"),
            ("history:delete", "Delete entries and full history"),
        ],
    ),
    (
        "Operations",
        &[
            ("tenantmap:read", "View tenant mapping"),
            ("tenantmap:write", "Maintain tenant mapping"),
            ("audit:read", "Read the audit log"),
            ("settings:read", "View system settings"),
            ("settings:write", "System settings, LLM, backups"),
            ("user:read", "View users and roles"),
            ("user:manage", "Manage users and roles"),
        ],
    ),
];

pub const ALL_PERMISSIONS: &[&str] = &[
    "dashboard:read",
    "endpoint:read",
    "endpoint:write",
    "endpoint:archive",
    "endpoint:test",
    "secret:reveal",
    "secret:rotate",
    "history:read",
    "history:retry",
    "history:delete",
    "tenantmap:read",
    "tenantmap:write",
    "audit:read",
    "settings:read",
    "settings:write",
    "user:read",
    "user:manage",
];

pub const VIEWER: &[&str] = &[
    "dashboard:read",
    "endpoint:read",
    "history:read",
    "tenantmap:read",
    "settings:read",
];
pub const OPERATOR_EXTRA: &[&str] = &[
    "endpoint:write",
    "endpoint:archive",
    "endpoint:test",
    "secret:reveal",
    "secret:rotate",
    "history:retry",
    "tenantmap:write",
    "audit:read",
];

pub type Perms = BTreeSet<String>;

fn set(items: &[&str]) -> Perms {
    items.iter().map(|s| s.to_string()).collect()
}

pub fn viewer() -> Perms {
    set(VIEWER)
}
pub fn operator() -> Perms {
    let mut p = viewer();
    p.extend(set(OPERATOR_EXTRA));
    p
}
pub fn all() -> Perms {
    set(ALL_PERMISSIONS)
}

/// ROLE_PRESETS: key, name, description, permissions.
pub fn role_presets() -> Vec<(&'static str, &'static str, &'static str, Perms)> {
    vec![
        (
            "admin",
            "Administrator",
            "Full access including secrets, settings and user management.",
            all(),
        ),
        (
            "operator",
            "Operator",
            "Runs the platform day to day, including delivery credentials; no user management.",
            operator(),
        ),
        (
            "viewer",
            "Viewer",
            "Read-only access to dashboard, endpoints and history.",
            viewer(),
        ),
    ]
}

/// `permissions_for_legacy_role`.
pub fn legacy_role(role: Option<&str>) -> Perms {
    match role.map(|r| r.trim().to_lowercase()).as_deref() {
        None | Some("") => viewer(),
        Some("admin") => all(),
        Some("user") | Some("operator") => operator(),
        Some(_) => viewer(),
    }
}

const PUBLIC: &[&str] = &[
    "main.login",
    "main.logout",
    "main.health",
    "main.readyz",
    "main.favicon_ico",
    "main.dynamic_webhook",
    "main.maintenance_mode_page",
    // Authenticates its API token itself and checks each tool's route permission.
    "main.mcp",
];

const OWN_DATA: &[&str] = &[
    "main.setup_2fa",
    "main.disable_2fa",
    "main.account_settings",
    "main.change_own_password",
    "main.revoke_own_session",
    "main.revoke_other_own_sessions",
    "main.mcp_settings",
    "main.create_api_token",
    "main.revoke_api_token",
    "main.dashboard_preferences",
    "main.saved_history_searches",
    "main.delete_saved_history_search",
    "main.activity_annotation",
    "main.submit_feedback",
];

/// ENDPUNKT_RECHTE.
pub fn route_permission(endpoint: &str) -> Option<&'static str> {
    Some(match endpoint {
        "main.index"
        | "main.dashboard_overview"
        | "main.dashboard_analytics"
        | "main.get_stats"
        | "main.get_stats_history"
        | "main.activity_stream"
        | "main.get_activity_history"
        // Deviation from Python (ADR-010): /metrics needed only a login.
        | "main.metrics" => "dashboard:read",
        "main.webhooks"
        | "main.webhook_detail"
        | "main.webhook_detail_json"
        | "main.endpoint_summary"
        | "main.export_endpoint"
        | "main.bulk_export_endpoints"
        | "main.get_cw_boards"
        | "main.get_cw_companies"
        | "main.get_cw_items"
        | "main.get_cw_priorities"
        | "main.get_cw_statuses"
        | "main.get_cw_subtypes"
        | "main.get_cw_types" => "endpoint:read",
        "main.new_endpoint"
        | "main.edit_endpoint"
        | "main.quick_update_endpoint"
        | "main.clone_endpoint"
        | "main.import_endpoint"
        | "main.bulk_update_endpoints"
        | "main.reorder_endpoints"
        | "main.toggle_pin"
        | "main.toggle_endpoint"
        | "main.bulk_pause_endpoints"
        | "main.bulk_resume_endpoints" => "endpoint:write",
        "main.archive_endpoint" | "main.restore_endpoint" | "main.bulk_archive_endpoints" => {
            "endpoint:archive"
        }
        "main.test_endpoint"
        | "main.dry_run_endpoint"
        | "main.debug_process"
        | "main.dry_run_llm"
        | "main.dry_run_llm_status" => "endpoint:test",
        "main.get_endpoint_token" => "secret:reveal",
        "main.rotate_token" => "secret:rotate",
        "main.history"
        | "main.history_advanced"
        | "main.history_diagnostics"
        | "main.history_operations" => "history:read",
        "main.retry_history_log"
        | "main.replay_webhook"
        | "main.replay_with_edits"
        | "main.replay_dead_letters" => "history:retry",
        "main.delete_log"
        | "main.delete_all_logs"
        | "main.bulk_delete_logs"
        | "main.clear_dead_letters" => "history:delete",
        "main.tenantmap" => "tenantmap:read",
        "main.add_mapping"
        | "main.edit_mapping"
        | "main.delete_mapping"
        | "main.undo_delete_mapping" => "tenantmap:write",
        "main.audit_logs" => "audit:read",
        "main.settings"
        | "main.health_services"
        | "main.health_llm"
        | "main.api_health_llm"
        | "main.llm_test_status"
        | "main.admin_maintenance" => "settings:read",
        "main.update_settings"
        | "main.clear_cache"
        | "main.generate_api_key"
        | "main.llm_test"
        | "main.backup_config"
        | "main.restore_config"
        | "main.trigger_timeout_check"
        | "main.maintenance_mode" => "settings:write",
        "main.users_list"
        | "main.roles_list"
        | "main.permission_matrix"
        | "main.identity_settings" => "user:read",
        "main.user_create"
        | "main.user_update"
        | "main.user_delete"
        | "main.user_set_password"
        | "main.user_reset_mfa"
        | "main.user_roles_set"
        | "main.user_authorization_override"
        | "main.user_reset_entra"
        | "main.role_create"
        | "main.role_update"
        | "main.role_delete"
        | "main.entra_settings_update" => "user:manage",
        _ => return None,
    })
}

/// `ist_frei`: public, own-data, or listed without a permission (Entra sign-in).
pub fn is_free(endpoint: &str) -> bool {
    PUBLIC.contains(&endpoint)
        || OWN_DATA.contains(&endpoint)
        || matches!(endpoint, "main.entra_login" | "main.entra_callback")
}

static SCHEMA_OK: AtomicBool = AtomicBool::new(false);

pub fn schema_ready() -> bool {
    SCHEMA_OK.load(Ordering::Relaxed)
}

/// Startup (`schema_bridge.bootstrap`): with Alembic at head the RBAC tables exist; seed roles.
/// While the answer is "no", it is asked again every 10 s until it turns "yes", like
/// `schema_bereit` (its 10 s cache), so tables created after start-up are picked up.
pub async fn bootstrap(db: &sqlx::PgPool) -> anyhow::Result<()> {
    let res = probe_schema(db).await;
    if !schema_ready() {
        static REPROBING: AtomicBool = AtomicBool::new(false);
        if !REPROBING.swap(true, Ordering::Relaxed) {
            let db = db.clone();
            tokio::spawn(async move {
                while !schema_ready() {
                    tokio::time::sleep(std::time::Duration::from_secs(10)).await;
                    let _ = probe_schema(&db).await;
                }
            });
        }
    }
    res
}

/// One `rbac_schema_state` probe; once readable, the answer stays "yes".
async fn probe_schema(db: &sqlx::PgPool) -> anyhow::Result<()> {
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT tablename::text FROM pg_tables WHERE schemaname = current_schema()",
    )
    .fetch_all(db)
    .await?;
    let readable = [
        "rbac_role",
        "rbac_role_permission",
        "rbac_user_role",
        "rbac_meta",
        "user",
    ]
    .iter()
    .all(|t| tables.iter().any(|x| x == t));
    if !readable {
        return Ok(());
    }
    SCHEMA_OK.store(true, Ordering::Relaxed);
    if let Err(e) = seed_builtin_roles(db).await {
        tracing::error!("RBAC-Bridge: Rollen-Seed fehlgeschlagen: {e:#}");
    }
    Ok(())
}

/// `seed_builtin_roles`: create or update the built-in roles; bump the epoch on permission change.
pub async fn seed_builtin_roles(db: &sqlx::PgPool) -> anyhow::Result<u32> {
    let mut tx = db.begin().await?;
    let mut changed = 0;
    let mut perms_changed = false;
    for (key, name, description, want) in role_presets() {
        let row = sqlx::query("SELECT id, name, description FROM rbac_role WHERE key = $1 LIMIT 1")
            .bind(key)
            .fetch_optional(&mut *tx)
            .await?;
        let role_id = match row {
            None => {
                let id = crate::models::new_id();
                sqlx::query("INSERT INTO rbac_role (id, key, name, description, is_builtin, created_at) VALUES ($1, $2, $3, $4, true, $5)")
                    .bind(&id)
                    .bind(key)
                    .bind(name)
                    .bind(description)
                    .bind(crate::models::now_naive())
                    .execute(&mut *tx)
                    .await?;
                changed += 1;
                id
            }
            Some(r) => {
                let id: String = r.get("id");
                let (n, d): (String, Option<String>) = (r.get("name"), r.get("description"));
                if n != name || d.as_deref() != Some(description) {
                    sqlx::query("UPDATE rbac_role SET name = $1, description = $2 WHERE id = $3")
                        .bind(name)
                        .bind(description)
                        .bind(&id)
                        .execute(&mut *tx)
                        .await?;
                    changed += 1;
                }
                id
            }
        };
        let have: Perms = sqlx::query_scalar::<_, String>(
            "SELECT permission FROM rbac_role_permission WHERE role_id = $1",
        )
        .bind(&role_id)
        .fetch_all(&mut *tx)
        .await?
        .into_iter()
        .collect();
        if have != want {
            sqlx::query("DELETE FROM rbac_role_permission WHERE role_id = $1")
                .bind(&role_id)
                .execute(&mut *tx)
                .await?;
            for p in &want {
                sqlx::query(
                    "INSERT INTO rbac_role_permission (role_id, permission) VALUES ($1, $2)",
                )
                .bind(&role_id)
                .bind(p)
                .execute(&mut *tx)
                .await?;
            }
            changed += 1;
            perms_changed = true;
        }
    }
    if perms_changed {
        bump_epoch_in_tx(&mut tx).await?;
    }
    if changed > 0 {
        tx.commit().await?;
    }
    Ok(changed)
}

/// `epoch_in_transaktion_erhoehen`.
pub async fn bump_epoch_in_tx(tx: &mut sqlx::PgConnection) -> sqlx::Result<()> {
    let n =
        sqlx::query("UPDATE rbac_meta SET permissions_epoch = permissions_epoch + 1 WHERE id = 1")
            .execute(&mut *tx)
            .await?
            .rows_affected();
    if n == 0 {
        sqlx::query("INSERT INTO rbac_meta (id, permissions_epoch) VALUES (1, 2)")
            .execute(&mut *tx)
            .await?;
    }
    Ok(())
}

/// `bump_epoch`: after every role or assignment change.
pub async fn bump_epoch(db: &sqlx::PgPool) -> anyhow::Result<i64> {
    if !schema_ready() {
        return Ok(0);
    }
    let mut conn = db.acquire().await?;
    bump_epoch_in_tx(&mut conn).await?;
    let v: Option<i32> = sqlx::query_scalar("SELECT permissions_epoch FROM rbac_meta WHERE id = 1")
        .fetch_optional(&mut *conn)
        .await?;
    Ok(i64::from(v.unwrap_or(1)))
}

/// `aktueller_epoch(frisch=True)`: None when the authoritative read fails.
pub async fn current_epoch(db: &sqlx::PgPool) -> Option<i64> {
    if !schema_ready() {
        return Some(0);
    }
    match sqlx::query_scalar::<_, i32>("SELECT permissions_epoch FROM rbac_meta WHERE id = 1")
        .fetch_optional(db)
        .await
    {
        Ok(v) => Some(i64::from(v.unwrap_or(1))),
        Err(e) => {
            tracing::error!("Permissions-Epoch konnte nicht autoritativ gelesen werden: {e}");
            None
        }
    }
}

/// (role, authoritative, source) — `_authoritative_role`.
pub fn authoritative_role(u: &User) -> (Option<String>, bool, &'static str) {
    if u.is_override_active {
        let r = u
            .override_role
            .clone()
            .unwrap_or_default()
            .trim()
            .to_lowercase();
        return (
            if r.is_empty() { None } else { Some(r) },
            true,
            "manual_override",
        );
    }
    let quelle = u
        .auth_source
        .clone()
        .unwrap_or_else(|| "local".into())
        .trim()
        .to_lowercase();
    let entra = u
        .entra_role
        .clone()
        .unwrap_or_default()
        .trim()
        .to_lowercase();
    if quelle == "entra" && !entra.is_empty() {
        return (Some(entra), true, "entra_app_role");
    }
    (None, false, "local")
}

/// `effective_role_key`.
pub fn effective_role_key(u: &User) -> Option<String> {
    let (role, auth, _) = authoritative_role(u);
    if auth {
        return role;
    }
    let f = u.role.clone().unwrap_or_default().trim().to_lowercase();
    if f.is_empty() { None } else { Some(f) }
}

/// `resolve_permissions`: None when the authoritative query failed.
pub async fn resolve_permissions(db: &sqlx::PgPool, u: &User) -> Option<Perms> {
    match db.acquire().await {
        Ok(mut conn) => resolve_permissions_in(&mut conn, u).await,
        Err(e) => {
            tracing::error!(
                "Rechteaufloesung fehlgeschlagen; es werden keine Rechte gewaehrt: {e}"
            );
            None
        }
    }
}

/// `resolve_permissions` inside an open transaction, so it sees the changes not yet committed.
pub async fn resolve_permissions_in(db: &mut sqlx::PgConnection, u: &User) -> Option<Perms> {
    if u.is_active == Some(false) {
        return Some(Perms::new());
    }
    let (role, auth, source) = authoritative_role(u);
    if auth && (role.is_none() || (source == "entra_app_role" && role.as_deref() == Some("none"))) {
        return Some(Perms::new());
    }
    if !schema_ready() {
        return Some(legacy_role(if auth {
            role.as_deref()
        } else {
            u.role.as_deref()
        }));
    }
    let result: sqlx::Result<Perms> = async {
        let known = all();
        if auth {
            let role_id: Option<String> =
                sqlx::query_scalar("SELECT id FROM rbac_role WHERE key = $1 LIMIT 1")
                    .bind(role.as_deref())
                    .fetch_optional(&mut *db)
                    .await?;
            let Some(role_id) = role_id else {
                tracing::error!("Autoritative Rolle {role:?} existiert nicht");
                return Ok(Perms::new());
            };
            let p: Vec<String> = sqlx::query_scalar(
                "SELECT permission FROM rbac_role_permission WHERE role_id = $1",
            )
            .bind(role_id)
            .fetch_all(&mut *db)
            .await?;
            return Ok(p.into_iter().filter(|x| known.contains(x)).collect());
        }
        let ids: Vec<String> =
            sqlx::query_scalar("SELECT role_id FROM rbac_user_role WHERE user_id = $1")
                .bind(&u.id)
                .fetch_all(&mut *db)
                .await?;
        if ids.is_empty() {
            return Ok(legacy_role(u.role.as_deref()));
        }
        let p: Vec<String> = sqlx::query_scalar(
            "SELECT permission FROM rbac_role_permission WHERE role_id = ANY($1)",
        )
        .bind(&ids)
        .fetch_all(&mut *db)
        .await?;
        Ok(p.into_iter().filter(|x| known.contains(x)).collect())
    }
    .await;
    match result {
        Ok(p) => Some(p),
        Err(e) => {
            tracing::error!(
                "Rechteaufloesung fehlgeschlagen; es werden keine Rechte gewaehrt: {e}"
            );
            None
        }
    }
}

fn clear_perm_cache(cx: &mut Ctx) {
    cx.session.pop("perms");
    cx.session.pop("perms_epoch");
    cx.session.pop("perms_uid");
}

/// `sitzung_setzen(user, epoch=...)`.
pub async fn set_session(cx: &mut Ctx, u: &User, epoch: Option<Option<i64>>) -> Perms {
    let stand = match epoch {
        Some(e) => e,
        None => current_epoch(&cx.app.db).await,
    };
    let Some(stand) = stand else {
        clear_perm_cache(cx);
        return Perms::new();
    };
    let Some(perms) = resolve_permissions(&cx.app.db, u).await else {
        clear_perm_cache(cx);
        return Perms::new();
    };
    let (role, auth, source) = authoritative_role(u);
    if auth {
        cx.session
            .set("role", Json::String(role.unwrap_or_default()));
        cx.session.set("authz_source", Json::String(source.into()));
    } else {
        cx.session
            .set("role", u.role.clone().map_or(Json::Null, Json::String));
        cx.session.set("authz_source", json!("local"));
    }
    cx.session.set(
        "perms",
        Json::Array(perms.iter().map(|p| Json::String(p.clone())).collect()),
    );
    cx.session.set("perms_epoch", json!(stand));
    cx.session.set("perms_uid", Json::String(u.id.clone()));
    perms
}

async fn request_epoch(cx: &mut Ctx) -> Option<i64> {
    if let Some(e) = cx.permissions_epoch {
        return e;
    }
    let e = current_epoch(&cx.app.db).await;
    cx.permissions_epoch = Some(e);
    e
}

/// `current_permissions()`.
pub async fn current_permissions(cx: &mut Ctx) -> Result<Perms> {
    if !cx.session.contains("user_id") {
        return Ok(Perms::new());
    }
    let Some(epoch) = request_epoch(cx).await else {
        tracing::error!("Permissions-Epoch nicht verfuegbar; es werden keine Rechte gewaehrt");
        return Ok(Perms::new());
    };
    let stand = cx.session.get("perms_epoch").cloned();
    let uid = cx.session.get("user_id").cloned();
    if let Some(stand) = stand.filter(|s| !s.is_null())
        && stand.as_i64() == Some(epoch)
        && cx.session.contains("perms")
        && cx.session.get("perms_uid").cloned() == uid
    {
        let perms = cx
            .session
            .get("perms")
            .and_then(|p| p.as_array().cloned())
            .unwrap_or_default();
        return Ok(perms
            .iter()
            .filter_map(|p| p.as_str().map(str::to_string))
            .collect());
    }
    let user_id = uid.as_ref().and_then(Json::as_str).map(str::to_string);
    let (user, failure) = match user_id.as_deref() {
        None | Some("") | Some("basic_auth") => (None, false),
        Some(id) => match User::get(&cx.app.db, id).await {
            Ok(u) => (u, false),
            Err(_) => (None, true),
        },
    };
    if let Some(u) = user {
        return Ok(set_session(cx, &u, Some(Some(epoch))).await);
    }
    if failure {
        tracing::error!(
            "Datenbank waehrend der Rechtepruefung nicht erreichbar; es werden keine Rechte gewaehrt"
        );
        return Ok(Perms::new());
    }
    let puid = cx.session.get("perms_uid").cloned();
    if puid.as_ref().is_some_and(truthy) && puid == uid {
        cx.session.clear();
        return Ok(Perms::new());
    }
    let role = cx.session.get_str("role");
    Ok(legacy_role(role.as_deref()))
}

pub async fn has_permission(cx: &mut Ctx, permission: &str) -> Result<bool> {
    if cx.app.rbac_mode() == "off" {
        return Ok(true);
    }
    Ok(current_permissions(cx).await?.contains(permission))
}

/// The audit identity `log_audit` records for this request.
pub fn audit_user(cx: &mut Ctx) -> String {
    if let Some(u) = cx.session.get("username").filter(|v| truthy(v)).cloned() {
        return match u {
            Json::String(s) => s,
            other => crate::pyjson::dumps(&other, crate::pyjson::DUMPS),
        };
    }
    if let Some((user, _)) = crate::middleware::basic_credentials(cx).filter(|(u, _)| !u.is_empty())
    {
        return user;
    }
    "System".into()
}

/// `_verweigern`.
pub async fn deny(cx: &mut Ctx, permission: &str) -> Result<Resp> {
    let who = cx.session.get_str("username").unwrap_or_else(|| "?".into());
    let user = audit_user(cx);
    let details = format!("{who} lacks {permission} for {}", cx.path);
    let _ = insert_audit(&cx.app.db, &user, "perm_denied", None, Some(&details)).await;
    if cx.path.starts_with("/api/")
        || cx.accept_best().as_deref() == Some("application/json")
        || cx.method != axum::http::Method::GET
    {
        return Ok(Resp::json(
            403,
            &json!({"status": "error", "message": "Insufficient permissions", "required": permission}),
        ));
    }
    let rid = minijinja::Value::from(cx.request_id.clone());
    render_page(
        cx,
        403,
        "403.html",
        vec![
            ("required", minijinja::Value::from(permission)),
            ("request_id", rid),
        ],
    )
    .await
}

/// `enforce_route_permission` as the before_request guard.
/// Endpoints whose Python view carries `@requires(...)`.
const REQUIRES_DECORATED: &[&str] = &[
    "main.customer_webhooks",
    "main.new_customer_webhook",
    "main.edit_customer_webhook",
    "main.reveal_customer_webhook_target",
    "main.toggle_customer_webhook",
    "main.customer_webhook_deliveries",
    "main.clear_customer_webhook_history",
    "main.test_customer_webhook",
];

pub async fn guard(cx: &mut Ctx) -> Result<Option<Resp>> {
    if cx.app.rbac_mode() == "off" {
        return Ok(None);
    }
    let Some(endpoint) = cx.endpoint else {
        return Ok(None);
    };
    if endpoint == "static" || is_free(endpoint) {
        return Ok(None);
    }
    if !cx.session.contains("user_id") {
        return Ok(None);
    }
    // Views with `@requires` (`_hw_permission`) are skipped by the guard and checked by the
    // decorator, which an automatic OPTIONS answer never calls.
    if cx.method == axum::http::Method::OPTIONS && REQUIRES_DECORATED.contains(&endpoint) {
        return Ok(None);
    }
    let Some(perm) = route_permission(endpoint) else {
        return Ok(None);
    };
    if current_permissions(cx).await?.contains(perm) {
        return Ok(None);
    }
    if cx.app.rbac_mode() == "log" {
        tracing::warn!(
            "RBAC(log): {} fehlt {perm} fuer {} -- nicht blockiert",
            cx.session.get_str("username").unwrap_or_else(|| "?".into()),
            cx.path
        );
        return Ok(None);
    }
    Ok(Some(deny(cx, perm).await?))
}

/// `routen_recht_fehlt`: the hard check for secret and replay routes, regardless of the mode.
pub async fn route_permission_missing(cx: &mut Ctx) -> Result<Option<&'static str>> {
    let Some(perm) = cx.endpoint.and_then(route_permission) else {
        return Ok(None);
    };
    Ok(if current_permissions(cx).await?.contains(perm) {
        None
    } else {
        Some(perm)
    })
}
