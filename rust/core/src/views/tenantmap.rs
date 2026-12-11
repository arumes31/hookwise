//! TenantMap (tenantmap.py) and its service layer (services/tenant_mappings.py): logical mapping
//! groups over flat `global_mapping` rows, alias normalisation, and the 15-second undo of a delete.

use std::collections::HashSet;

use minijinja::Value;
use redis::AsyncCommands;
use serde_json::{Value as Json, json};

use crate::db::{self, Rec};
use crate::models::{insert_audit, new_id, now_naive};
use crate::pystr::{casefold, isspace, nfkc, splitlines, strip};
use crate::routes::url;
use crate::web::{Ctx, Resp, Result, render_page};
use crate::{pyjson, pyurl, rbac};

pub const MAX_TENANT_VALUES: usize = 50;
pub const REVISION_KEY: &str = "hookwise:tenantmap:revision";
const UNDO_PREFIX: &str = "hookwise:tenantmap:undo:";
const UNDO_TTL_SECONDS: u64 = 15;
const UNDO_TOKEN_KEY: &str = "tenantmap_undo_token";
const UNDO_EXPIRY_KEY: &str = "tenantmap_undo_expires_at";
const COLUMNS: &str =
    "id, mapping_group_id, tenant_value, company_id, description, created_at, updated_at";

pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Option<Result<Resp>> {
    Some(match endpoint {
        "main.tenantmap" => tenantmap(cx).await,
        "main.add_mapping" => add_mapping(cx).await,
        "main.edit_mapping" => edit_mapping(cx).await,
        "main.delete_mapping" => delete_mapping(cx).await,
        "main.undo_delete_mapping" => undo_delete_mapping(cx).await,
        _ => return None,
    })
}

/// The exceptions the views tell apart.
#[derive(Debug)]
enum MapErr {
    Validation(String),
    UndoUnavailable,
    Db(#[allow(dead_code)] sqlx::Error), // read through Debug in the error logs
}

impl From<sqlx::Error> for MapErr {
    fn from(e: sqlx::Error) -> Self {
        MapErr::Db(e)
    }
}

#[derive(Debug, Clone)]
struct Group {
    id: String,
    tenant_values: Vec<String>,
    company_id: String,
    description: Option<String>,
}

/// Python `urlsplit` raising ValueError: unbalanced brackets or a bracketed host that is not IPv6.
fn urlsplit_fails(url: &str) -> bool {
    let netloc = pyurl::urlsplit(url).netloc;
    let (open, close) = (netloc.contains('['), netloc.contains(']'));
    if open != close {
        return true;
    }
    if open {
        let host = netloc.split_once('[').map_or("", |(_, r)| r);
        let host = host.split_once(']').map_or(host, |(h, _)| h);
        if let Some(future) = host.strip_prefix('v') {
            // IPvFuture: v<hex>.<chars>
            let ok = future.split_once('.').is_some_and(|(h, rest)| {
                !h.is_empty()
                    && h.chars().all(|c| c.is_ascii_hexdigit())
                    && !rest.is_empty()
                    && rest
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "-._~!$&'()*+,;=:".contains(c))
            });
            return !ok;
        }
        let addr = host.split_once('%').map_or(host, |(a, _)| a);
        return addr.parse::<std::net::Ipv6Addr>().is_err();
    }
    false
}

/// `normalize_tenant_match_value`.
pub fn normalize_tenant_match_value(value: Option<&str>) -> String {
    let Some(value) = value else {
        return String::new();
    };
    let mut normalized = strip(&nfkc(value)).to_string();
    if normalized.is_empty() {
        return String::new();
    }
    if normalized.contains("://") {
        if urlsplit_fails(&normalized) {
            return casefold(&normalized);
        }
        if let Some(host) = pyurl::urlsplit(&normalized).hostname() {
            normalized = host;
        }
    } else if normalized.matches('@').count() == 1 && !normalized.chars().any(isspace) {
        let (local, domain) = normalized.rsplit_once('@').unwrap_or_default();
        if !local.is_empty() && !domain.is_empty() && !domain.contains(['/', '?', '#']) {
            normalized = domain.to_string();
        }
    }
    casefold(normalized.trim_end_matches('.'))
}

fn effective_group_id(row: &Rec) -> String {
    match row.s("mapping_group_id") {
        Some(g) if !g.is_empty() => g.to_string(),
        _ => row.id(),
    }
}

fn tenant(row: &Rec) -> String {
    row.str_or("tenant_value", "")
}

/// `group_mapping_rows`.
fn group_rows(rows: &[Rec]) -> Vec<Group> {
    let mut grouped: indexmap::IndexMap<String, Vec<&Rec>> = indexmap::IndexMap::new();
    for row in rows {
        grouped
            .entry(effective_group_id(row))
            .or_default()
            .push(row);
    }
    let mut result: Vec<Group> = grouped
        .into_iter()
        .map(|(group_id, mut members)| {
            members.sort_by_cached_key(|r| casefold(&tenant(r)));
            let canonical = members
                .iter()
                .find(|r| r.id() == group_id)
                .copied()
                .unwrap_or(members[0]);
            Group {
                tenant_values: members.iter().map(|r| tenant(r)).collect(),
                company_id: canonical.str_or("company_id", ""),
                description: canonical.s("description").map(str::to_string),
                id: group_id,
            }
        })
        .collect();
    result.sort_by_cached_key(|g| casefold(&g.tenant_values[0]));
    result
}

/// `mapping_group_rows`.
async fn mapping_group_rows(
    tx: &mut sqlx::PgConnection,
    mapping_id: &str,
) -> sqlx::Result<Vec<Rec>> {
    let selected = db::one(
        &mut *tx,
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM global_mapping WHERE id = $1"
        )))
        .bind(mapping_id),
    )
    .await?;
    let group_id = selected
        .as_ref()
        .map_or_else(|| mapping_id.to_string(), effective_group_id);
    let mut rows = db::all(
        &mut *tx,
        sqlx::query(sqlx::AssertSqlSafe(format!("SELECT {COLUMNS} FROM global_mapping WHERE global_mapping.mapping_group_id = $1 OR global_mapping.id = $2")))
            .bind(&group_id)
            .bind(&group_id),
    )
    .await?;
    rows.sort_by_cached_key(|r| casefold(&tenant(r)));
    Ok(rows)
}

/// `normalize_mapping_input`.
fn normalize_input(
    candidates: &[String],
    company_id: Option<&str>,
    description: Option<&str>,
) -> std::result::Result<(Vec<String>, String, Option<String>), MapErr> {
    let mut aliases: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    for candidate in candidates {
        let alias = normalize_tenant_match_value(Some(candidate));
        // Past the cap only the length check can still change the answer (it is raised first).
        let over_cap = aliases.len() > MAX_TENANT_VALUES;
        if alias.is_empty() || (!over_cap && seen.contains(&alias)) {
            continue;
        }
        if alias.chars().count() > 255 {
            return Err(MapErr::Validation(
                "Each tenant value must contain at most 255 characters.".into(),
            ));
        }
        if !over_cap {
            seen.insert(alias.clone());
            aliases.push(alias);
        }
    }
    if aliases.is_empty() {
        return Err(MapErr::Validation(
            "At least one tenant value is required.".into(),
        ));
    }
    if aliases.len() > MAX_TENANT_VALUES {
        return Err(MapErr::Validation(format!(
            "A mapping can contain at most {MAX_TENANT_VALUES} tenant values."
        )));
    }
    let company = strip(company_id.unwrap_or("")).to_string();
    if company.is_empty() {
        return Err(MapErr::Validation("CW Company ID is required.".into()));
    }
    if company.chars().count() > 50 {
        return Err(MapErr::Validation(
            "CW Company ID must contain at most 50 characters.".into(),
        ));
    }
    let description = Some(strip(description.unwrap_or("")).to_string()).filter(|d| !d.is_empty());
    if description
        .as_ref()
        .is_some_and(|d| d.chars().count() > 255)
    {
        return Err(MapErr::Validation(
            "Description must contain at most 255 characters.".into(),
        ));
    }
    Ok((aliases, company, description))
}

/// `_ensure_aliases_available`.
async fn ensure_aliases_available(
    tx: &mut sqlx::PgConnection,
    aliases: &[String],
    excluded_group_id: Option<&str>,
) -> std::result::Result<(), MapErr> {
    let rows = db::all(
        &mut *tx,
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM global_mapping"
        ))),
    )
    .await?;
    let aliases: HashSet<&String> = aliases.iter().collect();
    let mut external: Vec<String> = rows
        .iter()
        .filter(|r| aliases.contains(&normalize_tenant_match_value(r.s("tenant_value"))))
        .filter(|r| excluded_group_id.is_none_or(|g| effective_group_id(r) != g))
        .map(tenant)
        .collect();
    if external.is_empty() {
        return Ok(());
    }
    external.sort_by_cached_key(|v| casefold(v));
    let shown = external
        .iter()
        .take(3)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    let suffix = if external.len() <= 3 {
        String::new()
    } else {
        format!(" and {} more", external.len() - 3)
    };
    Err(MapErr::Validation(format!(
        "Tenant value already mapped: {shown}{suffix}."
    )))
}

async fn add_group_rows(tx: &mut sqlx::PgConnection, g: &Group) -> sqlx::Result<()> {
    for (index, alias) in g.tenant_values.iter().enumerate() {
        let id = if index == 0 { g.id.clone() } else { new_id() };
        sqlx::query("INSERT INTO global_mapping (id, mapping_group_id, tenant_value, company_id, description, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7)")
            .bind(id)
            .bind(&g.id)
            .bind(alias)
            .bind(&g.company_id)
            .bind(&g.description)
            .bind(now_naive())
            .bind(now_naive())
            .execute(&mut *tx)
            .await?;
    }
    Ok(())
}

/// `create_mapping_group`.
async fn create_group(
    tx: &mut sqlx::PgConnection,
    candidates: &[String],
    company_id: Option<&str>,
    description: Option<&str>,
    group_id: Option<String>,
) -> std::result::Result<Group, MapErr> {
    let (aliases, company_id, description) = normalize_input(candidates, company_id, description)?;
    ensure_aliases_available(tx, &aliases, None).await?;
    let g = Group {
        id: group_id.unwrap_or_else(new_id),
        tenant_values: aliases,
        company_id,
        description,
    };
    add_group_rows(tx, &g).await?;
    Ok(g)
}

/// `mapping_alias_summary`.
pub fn alias_summary(aliases: &[String]) -> String {
    let shown = aliases
        .iter()
        .take(3)
        .cloned()
        .collect::<Vec<_>>()
        .join(", ");
    if aliases.len() <= 3 {
        shown
    } else {
        format!("{shown} (+{} more)", aliases.len() - 3)
    }
}

/// `bump_mapping_cache_revision`: best effort.
pub async fn bump_revision(cx: &Ctx) {
    let mut r = cx.app.redis.clone();
    if let Err(e) = r.incr::<_, _, i64>(REVISION_KEY, 1).await {
        tracing::warn!("TenantMap cache revision could not be incremented: {e}");
    }
}

/// The JSON `store_mapping_undo_snapshot` writes (ensure_ascii=False, compact).
fn undo_payload(g: &Group, owner_id: &str) -> String {
    let v = json!({
        "version": 1,
        "owner_id": owner_id,
        "original_mapping_id": g.id,
        "tenant_values": g.tenant_values,
        "company_id": g.company_id,
        "description": g.description,
    });
    pyjson::dumps(
        &v,
        pyjson::Opts {
            ensure_ascii: false,
            ..pyjson::COMPACT
        },
    )
}

async fn store_undo(cx: &Ctx, g: &Group, owner_id: &str) -> std::result::Result<String, MapErr> {
    let payload = undo_payload(g, owner_id);
    let mut r = cx.app.redis.clone();
    for _ in 0..3 {
        let token = crate::user_sessions::token_urlsafe(24);
        let set: Option<String> = redis::cmd("SET")
            .arg(format!("{UNDO_PREFIX}{token}"))
            .arg(&payload)
            .arg("EX")
            .arg(UNDO_TTL_SECONDS)
            .arg("NX")
            .query_async(&mut r)
            .await
            .map_err(|_| MapErr::UndoUnavailable)?;
        if set.is_some() {
            return Ok(token);
        }
    }
    Err(MapErr::UndoUnavailable)
}

/// `load_mapping_undo_snapshot`: None for a missing, foreign or malformed snapshot.
async fn load_undo(
    cx: &Ctx,
    token: &str,
    owner_id: &str,
) -> std::result::Result<Option<Group>, MapErr> {
    if token.is_empty() || token.chars().count() > 128 {
        return Ok(None);
    }
    let mut r = cx.app.redis.clone();
    let raw: Option<Vec<u8>> = r
        .get(format!("{UNDO_PREFIX}{token}"))
        .await
        .map_err(|_| MapErr::UndoUnavailable)?;
    let Some(raw) = raw else { return Ok(None) };
    Ok(parse_undo(&raw, owner_id))
}

fn parse_undo(raw: &[u8], owner_id: &str) -> Option<Group> {
    let p = pyjson::loads(std::str::from_utf8(raw).ok()?).ok()?;
    let tenant_values = p.get("tenant_values")?.as_array()?;
    let description = p.get("description").cloned().unwrap_or(Json::Null);
    let version_is_1 = p.get("version").is_some_and(|v| {
        v.as_i64() == Some(1) || v.as_f64() == Some(1.0) || v == &Json::Bool(true)
    });
    if !version_is_1
        || p.get("owner_id").and_then(Json::as_str) != Some(owner_id)
        || !tenant_values.iter().all(Json::is_string)
        || !(description.is_null() || description.is_string())
    {
        return None;
    }
    Some(Group {
        id: p.get("original_mapping_id")?.as_str()?.to_string(),
        tenant_values: tenant_values
            .iter()
            .filter_map(|v| v.as_str().map(str::to_string))
            .collect(),
        company_id: p.get("company_id")?.as_str()?.to_string(),
        description: description.as_str().map(str::to_string),
    })
}

async fn discard_undo(cx: &Ctx, token: &str) {
    if token.is_empty() || token.chars().count() > 128 {
        return;
    }
    let mut r = cx.app.redis.clone();
    if let Err(e) = r.del::<_, ()>(format!("{UNDO_PREFIX}{token}")).await {
        tracing::warn!("TenantMap undo snapshot {token} could not be removed: {e}");
    }
}

/// `_undo_owner_id`.
fn undo_owner_id(cx: &mut Ctx) -> String {
    match cx.session.get("user_id").cloned() {
        Some(Json::Null) | None => {}
        Some(Json::String(s)) => return format!("user:{s}"),
        Some(other) => return format!("user:{}", crate::pyjson::py_str(&other)),
    }
    if let Some(u) = cx
        .session
        .get("username")
        .filter(|v| crate::pyjson::truthy(v))
        .cloned()
    {
        return format!("username:{}", crate::pyjson::py_str(&u));
    }
    match crate::middleware::basic_credentials(cx) {
        Some((user, _)) if !user.is_empty() => format!("basic:{user}"),
        _ => "unknown".into(),
    }
}

fn clear_undo_session(cx: &mut Ctx) {
    cx.session.pop(UNDO_TOKEN_KEY);
    cx.session.pop(UNDO_EXPIRY_KEY);
}

/// `_active_undo_token`.
fn active_undo_token(cx: &mut Ctx) -> Option<String> {
    let token = cx.session.get(UNDO_TOKEN_KEY).cloned();
    let expires = cx.session.get(UNDO_EXPIRY_KEY).cloned();
    let now = crate::jobs::now_f64();
    if let (Some(Json::String(t)), Some(Json::Number(n))) = (&token, &expires)
        && n.as_f64().is_some_and(|e| e > now)
    {
        return Some(t.clone());
    }
    clear_undo_session(cx);
    None
}

fn back() -> Resp {
    Resp::redirect(&url("main.tenantmap", &[]), 302)
}

fn group_value(g: &Group) -> Value {
    crate::templates::from_serialize(
        json!({"id": g.id, "tenant_values": g.tenant_values, "company_id": g.company_id, "description": g.description}),
    )
}

pub async fn tenantmap(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let rows = db::all(
        &cx.app.db,
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT {COLUMNS} FROM global_mapping ORDER BY global_mapping.tenant_value"
        ))),
    )
    .await?;
    let groups = group_rows(&rows);
    // The MCP tool list_tenant_map, a page of mapping groups at a time.
    if cx.arg("format") == Some("json") {
        const PER_PAGE: usize = 100;
        let page = cx
            .arg("page")
            .and_then(|p| p.parse::<usize>().ok())
            .unwrap_or(1)
            .max(1);
        let mappings: Vec<Json> = groups
            .iter()
            .skip((page - 1).saturating_mul(PER_PAGE))
            .take(PER_PAGE)
            .map(|g| json!({"id": g.id, "tenant_values": g.tenant_values, "company_id": g.company_id, "description": g.description}))
            .collect();
        return Ok(Resp::json(
            200,
            &json!({"mappings": mappings, "page": page, "total_groups": groups.len(), "has_next": page.saturating_mul(PER_PAGE) < groups.len()}),
        ));
    }
    let mappings: Vec<Value> = groups.iter().map(group_value).collect();
    let undo_available = active_undo_token(cx).is_some();
    render_page(
        cx,
        200,
        "tenantmap.html",
        vec![
            ("mappings", Value::from(mappings)),
            ("undo_available", Value::from(undo_available)),
        ],
    )
    .await
}

/// `request.form.get("tenant_values") or request.form.get("tenant_value")`, split into lines.
fn form_aliases(cx: &mut Ctx) -> Vec<String> {
    let raw = cx
        .form_get("tenant_values")
        .filter(|v| !v.is_empty())
        .or_else(|| cx.form_get("tenant_value"));
    raw.map(|v| splitlines(&v).into_iter().map(str::to_string).collect())
        .unwrap_or_default()
}

pub async fn add_mapping(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let aliases = form_aliases(cx);
    let company = cx.form_get("company_id");
    let description = cx.form_get("description");
    let staged: std::result::Result<Group, MapErr> = async {
        let mut tx = cx.app.db.begin().await?;
        let g = create_group(
            &mut tx,
            &aliases,
            company.as_deref(),
            description.as_deref(),
            None,
        )
        .await?;
        tx.commit().await?;
        Ok(g)
    }
    .await;
    match staged {
        Ok(g) => {
            bump_revision(cx).await;
            let details = format!(
                "Added global mapping: {} -> {}",
                alias_summary(&g.tenant_values),
                g.company_id
            );
            crate::auth::audit(cx, "create_mapping", Some(&g.id), &details).await?;
            cx.session.flash(
                &format!(
                    "Mapping with {} tenant value(s) added successfully.",
                    g.tenant_values.len()
                ),
                "message",
            );
        }
        Err(MapErr::Validation(m)) => cx.session.flash(&m, "message"),
        Err(e) => {
            tracing::error!("Failed to add TenantMap group: {e:?}");
            cx.session.flash(
                "The mapping could not be added. Check for duplicate tenant values and try again.",
                "message",
            );
        }
    }
    Ok(back())
}

pub async fn edit_mapping(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let mapping_id = cx.view_arg("mapping_id").to_string();
    let aliases = form_aliases(cx);
    let company = cx.form_get("company_id");
    let description = cx.form_get("description");
    let staged: std::result::Result<Option<Group>, MapErr> = async {
        let mut tx = cx.app.db.begin().await?;
        let current = mapping_group_rows(&mut tx, &mapping_id).await?;
        let Some(first) = current.first() else {
            return Ok(None);
        };
        let group_id = effective_group_id(first);
        let (aliases, company_id, description) =
            normalize_input(&aliases, company.as_deref(), description.as_deref())?;
        ensure_aliases_available(&mut tx, &aliases, Some(&group_id)).await?;
        for row in &current {
            sqlx::query("DELETE FROM global_mapping WHERE id = $1")
                .bind(row.id())
                .execute(&mut *tx)
                .await?;
        }
        let g = Group {
            id: group_id,
            tenant_values: aliases,
            company_id,
            description,
        };
        add_group_rows(&mut tx, &g).await?;
        tx.commit().await?;
        Ok(Some(g))
    }
    .await;
    match staged {
        Ok(None) => cx.session.flash("Global mapping not found.", "message"),
        Ok(Some(g)) => {
            bump_revision(cx).await;
            let details = format!(
                "Updated global mapping: {} -> {}",
                alias_summary(&g.tenant_values),
                g.company_id
            );
            crate::auth::audit(cx, "update_mapping", Some(&g.id), &details).await?;
            cx.session.flash(
                &format!(
                    "Mapping with {} tenant value(s) updated successfully.",
                    g.tenant_values.len()
                ),
                "message",
            );
        }
        Err(MapErr::Validation(m)) => cx.session.flash(&m, "message"),
        Err(e) => {
            tracing::error!("Failed to update TenantMap group {mapping_id}: {e:?}");
            cx.session.flash("The mapping could not be updated. Check for duplicate tenant values and try again.", "message");
        }
    }
    Ok(back())
}

pub async fn delete_mapping(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let mapping_id = cx.view_arg("mapping_id").to_string();
    let owner = undo_owner_id(cx);
    let user = rbac::audit_user(cx);
    let mut undo_token: Option<String> = None;
    let staged: std::result::Result<Option<String>, MapErr> = async {
        let mut tx = cx.app.db.begin().await?;
        let rows = mapping_group_rows(&mut tx, &mapping_id).await?;
        if rows.is_empty() {
            return Ok(None);
        }
        let g = group_rows(&rows).remove(0);
        for row in &rows {
            sqlx::query("DELETE FROM global_mapping WHERE id = $1")
                .bind(row.id())
                .execute(&mut *tx)
                .await?;
        }
        let token = store_undo(cx, &g, &owner).await?;
        undo_token = Some(token.clone());
        let details = format!(
            "Deleted global mapping for: {}",
            alias_summary(&g.tenant_values)
        );
        insert_audit(
            &mut *tx,
            &user,
            "delete_mapping",
            Some(&g.id),
            Some(&details),
        )
        .await?;
        tx.commit().await?;
        Ok(Some(token))
    }
    .await;
    match staged {
        Ok(None) => cx.session.flash("Global mapping not found.", "message"),
        Ok(Some(token)) => {
            bump_revision(cx).await;
            cx.session.set(UNDO_TOKEN_KEY, Json::String(token));
            cx.session.set(
                UNDO_EXPIRY_KEY,
                json!(crate::jobs::now_f64() + UNDO_TTL_SECONDS as f64),
            );
        }
        Err(MapErr::UndoUnavailable) => {
            tracing::warn!("TenantMap deletion stopped because undo storage is unavailable");
            cx.session.flash("The mapping was not deleted because a safe undo snapshot could not be created. Try again.", "message");
        }
        Err(e) => {
            if let Some(t) = &undo_token {
                discard_undo(cx, t).await;
            }
            tracing::error!("Failed to delete TenantMap group {mapping_id}: {e:?}");
            cx.session
                .flash("The mapping could not be deleted. Try again.", "message");
        }
    }
    Ok(back())
}

pub async fn undo_delete_mapping(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    const EXPIRED: &str = "The undo period has expired. The mapping was not restored.";
    let Some(token) = active_undo_token(cx) else {
        cx.session.flash(EXPIRED, "message");
        return Ok(back());
    };
    let owner = undo_owner_id(cx);
    let user = rbac::audit_user(cx);
    let staged: std::result::Result<Option<Group>, MapErr> = async {
        let Some(snapshot) = load_undo(cx, &token, &owner).await? else {
            return Ok(None);
        };
        let mut tx = cx.app.db.begin().await?;
        let g = create_group(
            &mut tx,
            &snapshot.tenant_values,
            Some(&snapshot.company_id),
            snapshot.description.as_deref(),
            Some(snapshot.id),
        )
        .await?;
        let details = format!(
            "Restored deleted global mapping for: {}",
            alias_summary(&g.tenant_values)
        );
        insert_audit(
            &mut *tx,
            &user,
            "restore_mapping",
            Some(&g.id),
            Some(&details),
        )
        .await?;
        tx.commit().await?;
        Ok(Some(g))
    }
    .await;
    match staged {
        Ok(None) => {
            clear_undo_session(cx);
            cx.session.flash(EXPIRED, "message");
        }
        Ok(Some(g)) => {
            bump_revision(cx).await;
            discard_undo(cx, &token).await;
            clear_undo_session(cx);
            cx.session.flash(
                &format!(
                    "Mapping with {} tenant value(s) restored.",
                    g.tenant_values.len()
                ),
                "message",
            );
        }
        Err(MapErr::Validation(m)) => cx.session.flash(
            &format!("The mapping could not be restored: {m}"),
            "message",
        ),
        Err(MapErr::UndoUnavailable) => {
            tracing::warn!("TenantMap undo failed because undo storage is unavailable");
            cx.session.flash(
                "Undo is temporarily unavailable. Try again before the undo period expires.",
                "message",
            );
        }
        Err(e) => {
            tracing::error!("Failed to restore deleted TenantMap group: {e:?}");
            cx.session.flash(
                "The mapping could not be restored. Try again before the undo period expires.",
                "message",
            );
        }
    }
    Ok(back())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalises_like_python() {
        let n = |s: &str| normalize_tenant_match_value(Some(s));
        assert_eq!(n("  Contoso.COM. "), "contoso.com");
        assert_eq!(
            n("HTTPS://User@Sub.Example.COM:8443/path?q"),
            "sub.example.com"
        );
        assert_eq!(n("alice@Mail.Example."), "mail.example");
        assert_eq!(
            n("trusted.example@evil.example/x"),
            "trusted.example@evil.example/x"
        );
        assert_eq!(n("a b@c.d"), "a b@c.d");
        assert_eq!(n("ＡＢＣ Corp"), "abc corp");
        assert_eq!(n("http://[::1"), "http://[::1");
        assert_eq!(n("http://[1.2.3.4]/"), "http://[1.2.3.4]/");
        assert_eq!(n("http://[::1]:80/"), "::1");
        assert_eq!(n("https:///nohost"), "https:///nohost");
        assert_eq!(n("Straße"), "strasse");
        assert_eq!(normalize_tenant_match_value(None), "");
    }

    #[test]
    fn normalize_input_dedups_and_caps_like_python() {
        let msg = |r: std::result::Result<(Vec<String>, String, Option<String>), MapErr>| match r {
            Err(MapErr::Validation(m)) => m,
            other => panic!("{:?}", other.map(|t| t.0)),
        };
        let ok = normalize_input(
            &["A.example".into(), "a.example".into(), "b".into()],
            Some(" C "),
            None,
        )
        .map(|t| t.0);
        assert_eq!(
            ok.ok(),
            Some(vec!["a.example".to_string(), "b".to_string()])
        );
        let mut many: Vec<String> = (0..60).map(|i| format!("t{i}")).collect();
        assert_eq!(
            msg(normalize_input(&many, Some("C"), None)),
            "A mapping can contain at most 50 tenant values."
        );
        // Python checks every alias's length before the cap.
        many.push("x".repeat(256));
        assert_eq!(
            msg(normalize_input(&many, Some("C"), None)),
            "Each tenant value must contain at most 255 characters."
        );
    }

    #[test]
    fn summary_and_undo_payload() {
        let v: Vec<String> = ["a", "b", "c", "d", "e"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(alias_summary(&v), "a, b, c (+2 more)");
        assert_eq!(alias_summary(&v[..2]), "a, b");
        let g = Group {
            id: "g1".into(),
            tenant_values: vec!["ü.example".into()],
            company_id: "C".into(),
            description: None,
        };
        let p = undo_payload(&g, "user:1");
        assert_eq!(
            p,
            r#"{"version":1,"owner_id":"user:1","original_mapping_id":"g1","tenant_values":["ü.example"],"company_id":"C","description":null}"#
        );
        let back = parse_undo(p.as_bytes(), "user:1").expect("valid");
        assert_eq!(back.tenant_values, vec!["ü.example"]);
        assert!(parse_undo(p.as_bytes(), "user:2").is_none());
    }
}
