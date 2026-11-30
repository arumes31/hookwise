//! Endpoint management (endpoints.py): create, edit, toggle, pin, token, archive, clone.
//! Import, export and the bulk routes live in `endpoints_bulk.rs`.

use chrono::{DateTime, NaiveDateTime, Utc};
use indexmap::IndexMap;
use minijinja::Value;
use serde_json::{Value as Json, json};
use sqlx::PgConnection;

use crate::crypto::{decrypt_string, encrypt_string, ensure_encrypted};
use crate::db::{self, Cell, Rec};
use crate::models::{new_id, now_naive};
use crate::routes::url;
use crate::user_sessions::token_urlsafe;
use crate::web::{Ctx, Fail, Resp, Result, render_page, werkzeug_error};
use crate::{auth, rbac};

use super::endpoints_bulk;

/// The endpoints this module answers; None for any other endpoint.
pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Option<Result<Resp>> {
    Some(match endpoint {
        "main.toggle_pin" => toggle_pin(cx).await,
        "main.reorder_endpoints" => reorder_endpoints(cx).await,
        "main.new_endpoint" => new_endpoint(cx).await,
        "main.edit_endpoint" => edit_endpoint(cx).await,
        "main.toggle_endpoint" => toggle_endpoint(cx).await,
        "main.rotate_token" => rotate_token(cx).await,
        "main.quick_update_endpoint" => quick_update_endpoint(cx).await,
        "main.archive_endpoint" => archive_endpoint(cx).await,
        "main.restore_endpoint" => restore_endpoint(cx).await,
        "main.clone_endpoint" => clone_endpoint(cx).await,
        "main.get_endpoint_token" => get_endpoint_token(cx).await,
        _ => return endpoints_bulk::dispatch(endpoint, cx).await,
    })
}

/// A column value as SQLAlchemy would bind it (typed, so NULLs keep their column type).
#[derive(Debug, Clone, PartialEq)]
pub(super) enum V {
    S(Option<String>),
    I(Option<i64>),
    B(bool),
    Ts(NaiveDateTime),
    Tz(Option<DateTime<Utc>>),
}

pub(super) type Fields = IndexMap<&'static str, V>;

impl V {
    fn same_as(&self, c: &Cell) -> bool {
        match (self, c) {
            (V::S(None) | V::I(None) | V::Tz(None), Cell::Null) => true,
            (V::S(Some(a)), Cell::Str(b)) => a == b,
            (V::I(Some(a)), Cell::Int(b)) => a == b,
            (V::B(a), Cell::Bool(b)) => a == b,
            _ => false,
        }
    }
    fn truthy(&self) -> bool {
        match self {
            V::S(s) => s.as_deref().is_some_and(|s| !s.is_empty()),
            V::I(i) => i.is_some_and(|i| i != 0),
            V::B(b) => *b,
            V::Ts(_) => true,
            V::Tz(t) => t.is_some(),
        }
    }
}

fn cell_v(c: &Cell) -> V {
    match c {
        Cell::Str(s) => V::S(Some(s.clone())),
        Cell::Int(i) => V::I(Some(*i)),
        Cell::Bool(b) => V::B(*b),
        Cell::Ts(t) => V::Ts(*t),
        Cell::Tstz(t) => V::Tz(Some(*t)),
        _ => V::S(None),
    }
}

fn bind<'q>(q: db::Query<'q>, v: &V) -> db::Query<'q> {
    match v.clone() {
        V::S(s) => q.bind(s),
        V::I(i) => q.bind(i),
        V::B(b) => q.bind(b),
        V::Ts(t) => q.bind(t),
        V::Tz(t) => q.bind(t),
    }
}

/// The Python-side column defaults of WebhookConfig, for an INSERT that names every column.
pub(super) fn defaults() -> Fields {
    let now = now_naive();
    IndexMap::from([
        ("id", V::S(Some(token_urlsafe(48)))),
        ("trigger_field", V::S(Some("heartbeat.status".into()))),
        ("open_value", V::S(Some("0".into()))),
        ("close_value", V::S(Some("1".into()))),
        ("allow_unauthenticated", V::B(false)),
        ("is_enabled", V::B(true)),
        ("is_pinned", V::B(false)),
        ("is_draft", V::B(false)),
        ("notify_window_minutes", V::I(Some(60))), // server default
        ("display_order", V::I(Some(0))),
        ("ai_rca_enabled", V::B(false)),
        ("global_routing_enabled", V::B(false)),
        ("auto_link_configuration_enabled", V::B(false)),
        ("config_health_status", V::S(Some("OK".into()))),
        ("bearer_auth_enabled", V::B(true)),
        ("rate_limit_per_minute", V::I(Some(60))),
        ("retry_enabled", V::B(true)),
        ("connectwise_delivery_enabled", V::B(true)),
        ("forwarding_enabled", V::B(true)),
        ("retry_max_attempts", V::I(Some(5))),
        ("retry_base_delay_seconds", V::I(Some(1))),
        ("retry_max_delay_seconds", V::I(Some(300))),
        ("created_at", V::Ts(now)),
        ("timeout_alerts_enabled", V::B(false)),
        ("timeout_hours", V::I(Some(24))),
    ])
}

/// Assign a column before the INSERT: the ORM leaves a None out, so the column default still applies.
pub(super) fn put(f: &mut Fields, k: &'static str, v: V) {
    if !(matches!(v, V::S(None) | V::I(None) | V::Tz(None)) && f.contains_key(k)) {
        f.insert(k, v);
    }
}

pub(super) async fn insert_config(tx: &mut PgConnection, f: &Fields) -> Result<()> {
    let cols: Vec<&str> = f.keys().copied().collect();
    let marks: Vec<String> = (1..=cols.len()).map(|i| format!("${i}")).collect();
    let sql = format!(
        "INSERT INTO webhook_config ({}) VALUES ({})",
        cols.join(", "),
        marks.join(", ")
    );
    let mut q = sqlx::query(&sql);
    for v in f.values() {
        q = bind(q, v);
    }
    q.execute(&mut *tx).await?;
    Ok(())
}

async fn update_config(tx: &mut PgConnection, id: &str, f: &Fields) -> Result<()> {
    let sets: Vec<String> = f
        .keys()
        .enumerate()
        .map(|(i, k)| format!("{k}=${}", i + 1))
        .collect();
    let sql = format!(
        "UPDATE webhook_config SET {} WHERE webhook_config.id = ${}",
        sets.join(", "),
        f.len() + 1
    );
    let mut q = sqlx::query(&sql);
    for v in f.values() {
        q = bind(q, v);
    }
    q.bind(id).execute(&mut *tx).await?;
    Ok(())
}

/// `WebhookConfig.query.get_or_404(config_id)`.
pub(super) async fn load(cx: &Ctx, id: &str) -> Result<Rec> {
    db::one(
        &cx.app.db,
        sqlx::query("SELECT * FROM webhook_config WHERE webhook_config.id = $1").bind(id),
    )
    .await?
    .ok_or(Fail::Abort(404))
}

/// The lazy `config.tags` relationship load.
pub(super) async fn tags_of(db: impl sqlx::PgExecutor<'_>, config_id: &str) -> Result<Vec<Rec>> {
    Ok(db::all(
        db,
        sqlx::query(
            "SELECT endpoint_tag.id, endpoint_tag.name, endpoint_tag.created_at FROM endpoint_tag, endpoint_tag_association \
             WHERE $1 = endpoint_tag_association.config_id AND endpoint_tag.id = endpoint_tag_association.tag_id",
        )
        .bind(config_id),
    )
    .await?)
}

/// `config.tags = [...]`: link these tags (creating unknown names), unlink the others.
pub(super) async fn save_tags(
    tx: &mut PgConnection,
    config_id: &str,
    names: &[String],
    current: &[Rec],
) -> Result<()> {
    let existing = if names.is_empty() {
        Vec::new()
    } else {
        db::all(
            &mut *tx,
            sqlx::query("SELECT * FROM endpoint_tag WHERE endpoint_tag.name = ANY($1)").bind(names),
        )
        .await?
    };
    let mut wanted = Vec::new();
    for name in names {
        match existing.iter().find(|t| t.s("name") == Some(name)) {
            Some(t) => wanted.push(t.id()),
            None => {
                let id = new_id();
                sqlx::query("INSERT INTO endpoint_tag (id, name, created_at) VALUES ($1, $2, $3)")
                    .bind(&id)
                    .bind(name)
                    .bind(now_naive())
                    .execute(&mut *tx)
                    .await?;
                wanted.push(id);
            }
        }
    }
    for t in current.iter().filter(|t| !wanted.contains(&t.id())) {
        sqlx::query("DELETE FROM endpoint_tag_association WHERE config_id = $1 AND tag_id = $2")
            .bind(config_id)
            .bind(t.id())
            .execute(&mut *tx)
            .await?;
    }
    for id in wanted
        .iter()
        .filter(|id| !current.iter().any(|t| &t.id() == *id))
    {
        sqlx::query("INSERT INTO endpoint_tag_association (config_id, tag_id) VALUES ($1, $2)")
            .bind(config_id)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    Ok(())
}

const TAG_ERROR: &str =
    "Use at most 12 tags; each tag may contain 1-32 letters, numbers, spaces, . : / or -.";

/// The name check of `_set_tags`: deduplicated names, or the form error.
fn tag_names(raw: Option<&str>) -> std::result::Result<Vec<String>, &'static str> {
    let mut names: Vec<String> = Vec::new();
    for part in raw.unwrap_or("").split(',') {
        let p = part.trim();
        if !p.is_empty() && !names.iter().any(|n| n == p) {
            names.push(p.to_string());
        }
    }
    // `^[\w .:/-]{1,32}$`; Python's \w is isalnum() or "_".
    let ok = |n: &str| {
        (1..=32).contains(&n.chars().count())
            && n.chars()
                .all(|c| c.is_alphanumeric() || " _.:/-".contains(c))
    };
    if names.len() > 12 || !names.iter().all(|n| ok(n)) {
        return Err(TAG_ERROR);
    }
    Ok(names)
}

/// Python `int(s)` for base-10 text (whitespace, sign, single underscores between digits).
fn py_int(s: &str) -> Option<i64> {
    let t = s.trim();
    let d = t.strip_prefix(['-', '+']).unwrap_or(t);
    if d.is_empty()
        || d.starts_with('_')
        || d.ends_with('_')
        || d.contains("__")
        || !d.chars().all(|c| c.is_ascii_digit() || c == '_')
    {
        return None;
    }
    let digits: String = d.chars().filter(|c| *c != '_').collect();
    let n = digits.parse::<i128>().unwrap_or(i128::MAX); // more digits than fit: saturate, the caller clamps
    let n = if t.starts_with('-') { -n } else { n };
    Some(n.clamp(i64::MIN as i128, i64::MAX as i128) as i64)
}

/// `_get_int_form_value`.
fn form_int(cx: &mut Ctx, key: &str, default: i64, min: i64, max: i64) -> i64 {
    match cx.form_get(key) {
        Some(v) if !v.trim().is_empty() => py_int(&v).map_or(default, |n| n.clamp(min, max)),
        _ => default,
    }
}

/// The columns new_endpoint and edit_endpoint assign from the form, in Python's order.
fn form_fields(cx: &mut Ctx, existing: Option<&Rec>) -> Result<Fields> {
    let mut f = Fields::new();
    let text = |cx: &mut Ctx, k: &str| V::S(cx.form_get(k));
    let or = |cx: &mut Ctx, k: &str, d: &str| {
        V::S(Some(
            cx.form_get(k)
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| d.into()),
        ))
    };
    let is_true = |cx: &mut Ctx, k: &str| V::B(cx.form_get(k).as_deref() == Some("true"));
    for k in [
        "name",
        "customer_id_default",
        "board",
        "status",
        "close_status",
        "ticket_type",
        "subtype",
        "item",
        "priority",
    ] {
        f.insert(k, text(cx, k));
    }
    f.insert("trigger_field", or(cx, "trigger_field", "heartbeat.status"));
    f.insert("open_value", or(cx, "open_value", "0"));
    f.insert("close_value", or(cx, "close_value", "1"));
    for k in [
        "ticket_prefix",
        "description_template",
        "summary_remove_strings",
        "json_mapping",
        "routing_rules",
        "maintenance_windows",
        "trusted_ips",
    ] {
        f.insert(k, text(cx, k));
    }
    let hmac = cx.form_get("hmac_secret").filter(|v| !v.is_empty());
    match (hmac, existing) {
        (Some(h), _) => {
            f.insert("hmac_secret", V::S(Some(ensure_encrypted(&h)?)));
        }
        (None, None) => {
            f.insert("hmac_secret", V::S(None));
        }
        (None, Some(_)) => {}
    }
    for k in [
        "is_draft",
        "ai_rca_enabled",
        "bearer_auth_enabled",
        "allow_unauthenticated",
        "global_routing_enabled",
        "auto_link_configuration_enabled",
    ] {
        f.insert(k, is_true(cx, k));
    }
    f.insert("ai_prompt_template", text(cx, "ai_prompt_template"));
    f.insert(
        "timeout_alerts_enabled",
        is_true(cx, "timeout_alerts_enabled"),
    );
    f.insert(
        "timeout_hours",
        V::I(Some(form_int(cx, "timeout_hours", 24, 1, 168))),
    );
    let threshold = form_int(cx, "notify_failure_threshold", 0, 0, 1000);
    f.insert(
        "notify_failure_threshold",
        V::I((threshold != 0).then_some(threshold)),
    );
    f.insert(
        "notify_window_minutes",
        V::I(Some(
            form_int(cx, "notify_window_minutes", 60, 1, 1440).max(5),
        )),
    );
    f.insert(
        "rate_limit_per_minute",
        V::I(Some(form_int(cx, "rate_limit_per_minute", 60, 1, 10000))),
    );
    f.insert(
        "retry_enabled",
        V::B(
            cx.form_get("retry_enabled")
                .unwrap_or_else(|| "true".into())
                == "true",
        ),
    );
    for k in ["connectwise_delivery_enabled", "forwarding_enabled"] {
        // edit keeps the current value when the field is missing; new defaults to "true".
        let current = existing.map_or("true", |r| if r.b(k) { "true" } else { "false" });
        f.insert(
            k,
            V::B(cx.form_get(k).unwrap_or_else(|| current.into()) == "true"),
        );
    }
    f.insert(
        "retry_max_attempts",
        V::I(Some(form_int(cx, "retry_max_attempts", 5, 0, 20))),
    );
    let base = form_int(cx, "retry_base_delay_seconds", 1, 1, 3600);
    f.insert("retry_base_delay_seconds", V::I(Some(base)));
    let max = form_int(cx, "retry_max_delay_seconds", 300, 1, 86400);
    f.insert(
        "retry_max_delay_seconds",
        V::I(Some(if existing.is_some() {
            max.max(base)
        } else {
            max
        })),
    );
    Ok(f)
}

/// A column after the form assignments: the assigned value, else the stored one.
fn now_value(f: &Fields, rec: Option<&Rec>, k: &str) -> V {
    f.get(k)
        .cloned()
        .unwrap_or_else(|| rec.map_or(V::S(None), |r| cell_v(r.get(k))))
}

/// `_authentication_error(config) or _stale_alert_error(config)`.
fn form_error(f: &Fields, rec: Option<&Rec>) -> Option<String> {
    let v = |k: &str| now_value(f, rec, k);
    if !(v("bearer_auth_enabled").truthy()
        || v("hmac_secret").truthy()
        || v("allow_unauthenticated").truthy())
    {
        return Some("Enable bearer authentication, configure HMAC, or explicitly allow an unauthenticated endpoint.".into());
    }
    if v("connectwise_delivery_enabled") == V::B(false)
        || !v("timeout_alerts_enabled").truthy()
        || v("is_draft").truthy()
    {
        return None;
    }
    let customer = match v("customer_id_default") {
        V::S(s) => s,
        _ => None,
    };
    stale_company_problem(customer.as_deref())
}

/// services/stale_monitor.stale_company_problem.
fn stale_company_problem(customer: Option<&str>) -> Option<String> {
    let endpoint_company = customer.unwrap_or("").trim().to_string();
    let env_company = std::env::var("CW_DEFAULT_COMPANY_ID")
        .unwrap_or_default()
        .trim()
        .to_string();
    let (company, source) = if !endpoint_company.is_empty() {
        (endpoint_company, "endpoint")
    } else if !env_company.is_empty() {
        (env_company, "CW_DEFAULT_COMPANY_ID")
    } else {
        return Some("Stale endpoint alerts need a ConnectWise company: set a Default Company or configure CW_DEFAULT_COMPANY_ID.".into());
    };
    if ["connectwise_company_id_for_tickets", "your_company_id"]
        .contains(&company.to_lowercase().as_str())
    {
        let place = if source == "endpoint" {
            "the Default Company"
        } else {
            "CW_DEFAULT_COMPANY_ID"
        };
        return Some(format!(
            "Stale endpoint alerts would use the example company '{company}' from {place}, which ConnectWise rejects. Set a real Default Company."
        ));
    }
    None
}

/// services/endpoint_templates.public_endpoint_templates.
fn endpoint_templates() -> Json {
    json!({
        "uptime-kuma": {"label": "Uptime Kuma", "trigger_field": "$.heartbeat.status", "open_value": "0", "close_value": "1",
                        "ticket_prefix": "Uptime:", "description_template": "{{ msg }}"},
        "zabbix": {"label": "Zabbix", "trigger_field": "$.event_value", "open_value": "1", "close_value": "0", "ticket_prefix": "Zabbix:",
                   "json_mapping": "{\"summary\":\"$.event_name\",\"description\":\"$.event_description\"}"},
        "grafana": {"label": "Grafana", "trigger_field": "$.status", "open_value": "firing", "close_value": "resolved",
                    "ticket_prefix": "Grafana:", "json_mapping": "{\"summary\":\"$.title\",\"description\":\"$.message\"}"},
        "datadog": {"label": "Datadog", "trigger_field": "$.alert_transition", "open_value": "Triggered,Warn", "close_value": "Recovered",
                    "ticket_prefix": "Datadog:", "json_mapping": "{\"summary\":\"$.title\",\"description\":\"$.body\"}"},
        "cipp": {"label": "CIPP", "trigger_field": "$.Status", "open_value": "Failed,Alert", "close_value": "Resolved,Success",
                 "ticket_prefix": "CIPP:", "description_template": "{{ cipp_results }}", "global_routing_enabled": true},
    })
}

/// render_template("form.html", ...): `config` with its lazy relationships, as the template reads it.
async fn form_page(
    cx: &mut Ctx,
    status: u16,
    config: Option<&Rec>,
    form_error: Option<String>,
) -> Result<Resp> {
    let mut extra = Vec::new();
    if let Some(rec) = config {
        let tags = tags_of(&cx.app.db, &rec.id()).await?;
        let hooks = db::all(
            &cx.app.db,
            sqlx::query("SELECT * FROM customer_webhook WHERE $1 = customer_webhook.config_id")
                .bind(rec.id()),
        )
        .await?;
        extra.push((
            "config",
            rec.value_with(vec![
                ("tags", db::values(&tags)),
                ("customer_webhooks", db::values(&hooks)),
            ]),
        ));
    }
    extra.push(("base_url", Value::from(cx.base_url())));
    if let Some(e) = form_error {
        extra.push(("form_error", Value::from(e)));
    }
    extra.push((
        "endpoint_templates",
        Value::from_serialize(endpoint_templates()),
    ));
    render_page(cx, status, "form.html", extra).await
}

fn last4(token: &str) -> String {
    let chars: Vec<char> = token.chars().collect();
    chars[chars.len().saturating_sub(4)..].iter().collect()
}

pub(super) fn name_of(rec: &Rec) -> String {
    rec.str_or("name", "None")
}

async fn new_endpoint(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    if cx.method != axum::http::Method::POST {
        return form_page(cx, 200, None, None).await;
    }
    let token = token_urlsafe(32);
    let mut f = defaults();
    f.insert("bearer_token", V::S(Some(encrypt_string(&token)?)));
    f.insert("bearer_token_last4", V::S(Some(last4(&token))));
    f.extend(form_fields(cx, None)?);
    if let Some(e) = form_error(&f, None) {
        return form_page(cx, 400, None, Some(e)).await;
    }
    let raw_tags = cx.form_get("tags");
    let names = match tag_names(raw_tags.as_deref()) {
        Ok(n) => n,
        Err(e) => return form_page(cx, 400, None, Some(e.into())).await,
    };
    let id = match f.get("id") {
        Some(V::S(Some(id))) => id.clone(),
        _ => unreachable!("defaults set the id"),
    };
    let mut tx = cx.app.db.begin().await?;
    insert_config(&mut tx, &f).await?;
    save_tags(&mut tx, &id, &names, &[]).await?;
    tx.commit().await?;
    let rec = load(cx, &id).await?;
    let name = name_of(&rec);
    auth::audit(cx, "create", Some(&id), &format!("Endpoint {name} created")).await?;
    let state = if rec.b("is_draft") {
        "saved as draft"
    } else {
        "created successfully"
    };
    cx.session
        .flash(&format!("Endpoint \"{name}\" {state}!"), "message");
    if cx.form_get("create_another").as_deref() == Some("true") {
        return Ok(Resp::redirect(
            &url("main.new_endpoint", &[("confetti", "true")]),
            302,
        ));
    }
    Ok(Resp::redirect(
        &url("main.webhooks", &[("confetti", "true")]),
        302,
    ))
}

async fn edit_endpoint(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let id = cx.view_arg("config_id").to_string();
    let rec = load(cx, &id).await?;
    if cx.method != axum::http::Method::POST {
        return form_page(cx, 200, Some(&rec), None).await;
    }
    let f = form_fields(cx, Some(&rec))?;
    // After db.session.rollback() the template sees the stored row again.
    if let Some(e) = form_error(&f, Some(&rec)) {
        return form_page(cx, 400, Some(&rec), Some(e)).await;
    }
    let raw_tags = cx.form_get("tags");
    let names = match tag_names(raw_tags.as_deref()) {
        Ok(n) => n,
        Err(e) => return form_page(cx, 400, Some(&rec), Some(e.into())).await,
    };
    let mut tx = cx.app.db.begin().await?;
    // SQLAlchemy only writes the row when an attribute changed.
    if f.iter().any(|(k, v)| !v.same_as(rec.get(k))) {
        update_config(&mut tx, &id, &f).await?;
    }
    let current = tags_of(&mut *tx, &id).await?;
    save_tags(&mut tx, &id, &names, &current).await?;
    tx.commit().await?;
    let name = name_of(&load(cx, &id).await?);
    auth::audit(cx, "update", Some(&id), &format!("Endpoint {name} updated")).await?;
    cx.session.flash(
        &format!("Endpoint \"{name}\" updated successfully!"),
        "message",
    );
    Ok(Resp::redirect(&url("main.webhooks", &[]), 302))
}

async fn toggle_pin(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let id = cx.view_arg("config_id").to_string();
    let rec = load(cx, &id).await?;
    let pinned = !rec.b("is_pinned");
    sqlx::query("UPDATE webhook_config SET is_pinned=$1 WHERE webhook_config.id = $2")
        .bind(pinned)
        .bind(&id)
        .execute(&cx.app.db)
        .await?;
    let action = if pinned { "pin" } else { "unpin" };
    auth::audit(
        cx,
        action,
        Some(&id),
        &format!("Endpoint {} {action}ned", name_of(&rec)),
    )
    .await?;
    Ok(Resp::json(
        200,
        &json!({"status": "success", "is_pinned": pinned}),
    ))
}

/// `request.json`: 415 for a non-JSON body, 400 for JSON that does not parse.
pub(super) fn request_json(cx: &Ctx) -> Result<std::result::Result<Json, Resp>> {
    if !is_json(cx) {
        return Ok(Err(werkzeug_error(
            415,
            "Unsupported Media Type",
            "Did not attempt to load JSON data because the request Content-Type was not &#39;application/json&#39;.",
        )));
    }
    let text = std::str::from_utf8(&cx.body).map_err(|_| Fail::Abort(400))?;
    crate::pyjson::loads(text)
        .map(Ok)
        .map_err(|_| Fail::Abort(400))
}

/// werkzeug `request.is_json`.
fn is_json(cx: &Ctx) -> bool {
    let ct = cx.header("content-type").unwrap_or("").to_ascii_lowercase();
    let mime = ct.split(';').next().unwrap_or("").trim().to_string();
    mime == "application/json" || (mime.starts_with("application/") && mime.ends_with("+json"))
}

/// `data.get(key)` on a parsed body; anything but an object has no `.get` (AttributeError: 500).
fn json_get(data: &Json, key: &str) -> Result<Json> {
    match data {
        Json::Object(m) => Ok(m.get(key).cloned().unwrap_or(Json::Null)),
        _ => Err(Fail::Error(anyhow::anyhow!(
            "'{}' object has no attribute 'get'",
            py_type(data)
        ))),
    }
}

fn py_type(v: &Json) -> &'static str {
    match v {
        Json::Null => "NoneType",
        Json::Bool(_) => "bool",
        Json::Number(n) if n.to_string().contains(['.', 'e', 'E']) => "float",
        Json::Number(_) => "int",
        Json::String(_) => "str",
        Json::Array(_) => "list",
        Json::Object(_) => "dict",
    }
}

async fn reorder_endpoints(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let data = match request_json(cx)? {
        Ok(d) => d,
        Err(r) => return Ok(r),
    };
    let order = match data {
        Json::Object(ref m) => m.get("order").cloned().unwrap_or(json!([])),
        _ => json_get(&data, "order")?,
    };
    if !rbac::truthy(&order) {
        return Ok(Resp::json(200, &json!({"status": "success"})));
    }
    // `len(set(order)) != len(order)`: Python hashing, so 1, 1.0 and true are one element.
    let items: Vec<Json> = match &order {
        Json::Array(a) => a.clone(),
        Json::String(s) => s.chars().map(|c| Json::String(c.into())).collect(),
        _ => return Err(Fail::Error(anyhow::anyhow!("order is not iterable"))),
    };
    let mut keys: Vec<String> = Vec::new();
    for item in &items {
        let key = match item {
            Json::Array(_) | Json::Object(_) => {
                return Err(Fail::Error(anyhow::anyhow!(
                    "unhashable type: '{}'",
                    py_type(item)
                )));
            }
            Json::Bool(b) => format!("n{}", u8::from(*b) as f64),
            Json::Number(n) => format!("n{}", n.to_string().parse::<f64>().unwrap_or(f64::NAN)),
            Json::String(s) => format!("s{s}"),
            Json::Null => "null".into(),
        };
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    if keys.len() != items.len() {
        return Ok(Resp::json(
            400,
            &json!({"status": "error", "message": "Duplicate IDs in order"}),
        ));
    }
    // in_() takes a list of str/None; a str order or other element types fail in Python too (500).
    let ids: Option<Vec<Option<String>>> = match &order {
        Json::Array(a) => a
            .iter()
            .map(|v| {
                if v.is_null() {
                    Some(None)
                } else {
                    v.as_str().map(|s| Some(s.to_string()))
                }
            })
            .collect(),
        _ => None,
    };
    let Some(ids) = ids else {
        return Err(Fail::Error(anyhow::anyhow!("order is not a list of ids")));
    };
    let found = db::all(
        &cx.app.db,
        sqlx::query("SELECT * FROM webhook_config WHERE webhook_config.id = ANY($1)").bind(&ids),
    )
    .await?;
    if found.len() != ids.len() {
        return Ok(Resp::json(
            400,
            &json!({"status": "error", "message": "One or more unknown IDs in order"}),
        ));
    }
    let order: Vec<String> = ids.into_iter().flatten().collect();
    let mut tx = cx.app.db.begin().await?;
    for (index, id) in order.iter().enumerate() {
        sqlx::query("UPDATE webhook_config SET display_order=$1 WHERE webhook_config.id = $2 AND display_order IS DISTINCT FROM $1")
            .bind(index as i64)
            .bind(id)
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    Ok(Resp::json(200, &json!({"status": "success"})))
}

async fn toggle_endpoint(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let id = cx.view_arg("config_id").to_string();
    let rec = load(cx, &id).await?;
    if !rec.get("archived_at").is_null() {
        return Ok(Resp::json(
            400,
            &json!({"status": "error", "message": "Endpoint is archived"}),
        ));
    }
    let enabled = !rec.b("is_enabled");
    sqlx::query("UPDATE webhook_config SET is_enabled=$1 WHERE webhook_config.id = $2")
        .bind(enabled)
        .bind(&id)
        .execute(&cx.app.db)
        .await?;
    let action = if enabled { "enable" } else { "disable" };
    auth::audit(
        cx,
        action,
        Some(&id),
        &format!("Endpoint {} {action}d", name_of(&rec)),
    )
    .await?;
    Ok(Resp::json(
        200,
        &json!({"status": "success", "is_enabled": enabled}),
    ))
}

/// `_operator_denied`: the hard secret:reveal / secret:rotate check.
async fn operator_denied(cx: &mut Ctx) -> Result<Option<Resp>> {
    Ok(rbac::route_permission_missing(cx).await?.map(|p| {
        Resp::json(
            403,
            &json!({"error": format!("Missing permission: {p}"), "required": p}),
        )
    }))
}

async fn rotate_token(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    if let Some(r) = operator_denied(cx).await? {
        return Ok(r);
    }
    let id = cx.view_arg("config_id").to_string();
    let rec = load(cx, &id).await?;
    let token = token_urlsafe(32);
    sqlx::query("UPDATE webhook_config SET bearer_token=$1, last_rotated_at=$2, bearer_token_last4=$3 WHERE webhook_config.id = $4")
        .bind(encrypt_string(&token)?)
        .bind(now_naive())
        .bind(last4(&token))
        .bind(&id)
        .execute(&cx.app.db)
        .await?;
    let name = name_of(&rec);
    auth::audit(
        cx,
        "rotate_token",
        Some(&id),
        &format!("Token for {name} rotated"),
    )
    .await?;
    if cx.header("x-requested-with") == Some("XMLHttpRequest") || is_json(cx) {
        let mut r = Resp::json(200, &json!({"status": "success", "token": token}));
        r.set_header("Cache-Control", "no-store");
        return Ok(r);
    }
    cx.session.flash(
        &format!("Token for \"{name}\" rotated successfully!"),
        "message",
    );
    Ok(Resp::redirect(&url("main.webhooks", &[]), 302))
}

/// The text Postgres stores when psycopg2 binds this Python value to a varchar column.
fn stored_text(v: &Json) -> Result<Option<String>> {
    Ok(match v {
        Json::Null => None,
        Json::String(s) => Some(s.clone()),
        Json::Bool(b) => Some(b.to_string()),
        Json::Number(n) => Some(crate::pyjson::number(n)),
        _ => {
            return Err(Fail::Error(anyhow::anyhow!(
                "can't adapt type '{}'",
                py_type(v)
            )));
        }
    })
}

/// Python `repr()` of a parsed JSON value.
pub(super) fn py_repr(v: &Json) -> String {
    match v {
        Json::Null => "None".into(),
        Json::Bool(true) => "True".into(),
        Json::Bool(false) => "False".into(),
        Json::Number(n) => crate::pyjson::number(n)
            .replace("Infinity", "inf")
            .replace("NaN", "nan"),
        Json::String(s) => crate::pyrepr::repr_str(s),
        Json::Array(a) => format!("[{}]", a.iter().map(py_repr).collect::<Vec<_>>().join(", ")),
        Json::Object(m) => {
            format!(
                "{{{}}}",
                m.iter()
                    .map(|(k, v)| format!("{}: {}", crate::pyrepr::repr_str(k), py_repr(v)))
                    .collect::<Vec<_>>()
                    .join(", ")
            )
        }
    }
}

async fn quick_update_endpoint(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let id = cx.view_arg("config_id").to_string();
    let rec = load(cx, &id).await?;
    let data = match request_json(cx)? {
        Ok(d) => d,
        Err(r) => return Ok(r),
    };
    let field = json_get(&data, "field")?;
    let mut value = json_get(&data, "value")?;
    let field_name = field.as_str().unwrap_or("");
    if field_name == "name" {
        let text = match &value {
            v if !rbac::truthy(v) => String::new(),
            Json::String(s) => s.trim().to_string(),
            v => {
                return Err(Fail::Error(anyhow::anyhow!(
                    "'{}' object has no attribute 'strip'",
                    py_type(v)
                )));
            }
        };
        if text.is_empty() || text.chars().count() > 100 {
            return Ok(Resp::json(
                400,
                &json!({"status": "error", "message": "Invalid name"}),
            ));
        }
        value = Json::String(text);
    }
    if !["name", "board", "priority", "close_status", "status"].contains(&field_name)
        || !field.is_string()
    {
        return Ok(Resp::json(
            400,
            &json!({"status": "error", "message": "Invalid field"}),
        ));
    }
    let old = match rec.get(field_name) {
        Cell::Str(s) => crate::pyrepr::repr_str(s),
        _ => "None".into(),
    };
    let new_text = stored_text(&value)?;
    // SQLAlchemy skips the UPDATE when the new value equals the loaded one.
    if !(value.is_string() || value.is_null())
        || !V::S(new_text.clone()).same_as(rec.get(field_name))
    {
        sqlx::query(&format!(
            "UPDATE webhook_config SET {field_name}=$1 WHERE webhook_config.id = $2"
        ))
        .bind(new_text)
        .bind(&id)
        .execute(&cx.app.db)
        .await?;
    }
    let name = name_of(&load(cx, &id).await?);
    let details = format!(
        "Endpoint {name}: {field_name} changed from {old} to {}",
        py_repr(&value)
    );
    auth::audit(cx, "quick_update", Some(&id), &details).await?;
    Ok(Resp::json(200, &json!({"status": "success"})))
}

async fn archive_endpoint(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let id = cx.view_arg("config_id").to_string();
    let rec = load(cx, &id).await?;
    sqlx::query(
        "UPDATE webhook_config SET is_enabled=false, archived_at=$1 WHERE webhook_config.id = $2",
    )
    .bind(Utc::now())
    .bind(&id)
    .execute(&cx.app.db)
    .await?;
    let name = name_of(&rec);
    auth::audit(
        cx,
        "archive",
        Some(&id),
        &format!("Endpoint {name} archived"),
    )
    .await?;
    cx.session.flash(
        &format!("Endpoint \"{name}\" archived. You can restore it anytime."),
        "message",
    );
    Ok(Resp::redirect(&url("main.webhooks", &[]), 302))
}

async fn restore_endpoint(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let id = cx.view_arg("config_id").to_string();
    let rec = load(cx, &id).await?;
    if !rec.get("archived_at").is_null() {
        sqlx::query("UPDATE webhook_config SET archived_at=NULL WHERE webhook_config.id = $1")
            .bind(&id)
            .execute(&cx.app.db)
            .await?;
    }
    let name = name_of(&rec);
    auth::audit(
        cx,
        "restore",
        Some(&id),
        &format!("Endpoint {name} restored from archive"),
    )
    .await?;
    cx.session.flash(
        &format!("Endpoint \"{name}\" restored (paused)."),
        "message",
    );
    Ok(Resp::redirect(&url("main.webhooks", &[]), 302))
}

async fn clone_endpoint(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let id = cx.view_arg("config_id").to_string();
    let rec = load(cx, &id).await?;
    let mut f = defaults();
    f.insert("name", V::S(Some(format!("{} (Copy)", name_of(&rec)))));
    for k in [
        "customer_id_default",
        "board",
        "status",
        "close_status",
        "ticket_type",
        "subtype",
        "item",
        "priority",
        "trigger_field",
        "open_value",
        "close_value",
        "ticket_prefix",
        "description_template",
        "summary_remove_strings",
        "json_mapping",
        "routing_rules",
        "maintenance_windows",
        "trusted_ips",
        "hmac_secret",
        "ai_rca_enabled",
        "bearer_auth_enabled",
        "allow_unauthenticated",
        "global_routing_enabled",
        "ai_prompt_template",
        "timeout_alerts_enabled",
        "timeout_hours",
        "rate_limit_per_minute",
        "retry_enabled",
        "connectwise_delivery_enabled",
        "forwarding_enabled",
        "retry_max_attempts",
        "retry_base_delay_seconds",
        "retry_max_delay_seconds",
    ] {
        put(&mut f, k, cell_v(rec.get(k)));
    }
    if let Some(V::S(Some(h))) = f.get("hmac_secret").cloned()
        && !h.is_empty()
    {
        f.insert("hmac_secret", V::S(Some(ensure_encrypted(&h)?)));
    }
    f.insert("auto_link_configuration_enabled", V::B(false));
    let token = token_urlsafe(32);
    f.insert("bearer_token", V::S(Some(encrypt_string(&token)?)));
    f.insert("bearer_token_last4", V::S(Some(last4(&token))));
    let new_id = match f.get("id") {
        Some(V::S(Some(id))) => id.clone(),
        _ => unreachable!("defaults set the id"),
    };
    let tags = tags_of(&cx.app.db, &id).await?;
    let mut tx = cx.app.db.begin().await?;
    insert_config(&mut tx, &f).await?;
    for t in &tags {
        sqlx::query("INSERT INTO endpoint_tag_association (config_id, tag_id) VALUES ($1, $2)")
            .bind(&new_id)
            .bind(t.id())
            .execute(&mut *tx)
            .await?;
    }
    tx.commit().await?;
    let name = name_of(&rec);
    auth::audit(
        cx,
        "clone",
        Some(&new_id),
        &format!("Endpoint {name} (Copy) cloned from {id}"),
    )
    .await?;
    cx.session.flash(
        &format!("Endpoint \"{name}\" cloned successfully!"),
        "message",
    );
    Ok(Resp::redirect(&url("main.webhooks", &[]), 302))
}

async fn get_endpoint_token(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    if let Some(r) = operator_denied(cx).await? {
        return Ok(r);
    }
    let id = cx.view_arg("config_id").to_string();
    let rec = load(cx, &id).await?;
    let token = decrypt_string(rec.s("bearer_token").unwrap_or(""))?;
    if !rec.b("bearer_token_last4") {
        sqlx::query("UPDATE webhook_config SET bearer_token_last4=$1 WHERE webhook_config.id = $2")
            .bind(last4(&token))
            .bind(&id)
            .execute(&cx.app.db)
            .await?;
    }
    let mut r = Resp::json(200, &json!({"token": token}));
    r.set_header("Cache-Control", "no-store");
    Ok(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_int_parsing() {
        assert_eq!(py_int(" 12 "), Some(12));
        assert_eq!(py_int("+5"), Some(5));
        assert_eq!(py_int("-3"), Some(-3));
        assert_eq!(py_int("1_000"), Some(1000));
        assert_eq!(py_int("1__0"), None);
        assert_eq!(py_int("_1"), None);
        assert_eq!(py_int("1.5"), None);
        assert_eq!(py_int("abc"), None);
        assert_eq!(
            py_int("99999999999999999999999999999999999999999"),
            Some(i64::MAX)
        );
    }

    #[test]
    fn tag_rules() {
        assert_eq!(
            tag_names(Some(" prod, db ,prod,, ")).unwrap(),
            vec!["prod", "db"]
        );
        assert_eq!(tag_names(None).unwrap(), Vec::<String>::new());
        assert!(tag_names(Some("bad!tag")).is_err());
        assert!(tag_names(Some(&"x".repeat(33))).is_err());
        assert!(
            tag_names(Some(
                &(0..13)
                    .map(|i| format!("t{i}"))
                    .collect::<Vec<_>>()
                    .join(",")
            ))
            .is_err()
        );
        assert!(tag_names(Some("Ünï/co.de:1 x_y-z")).is_ok());
    }

    #[test]
    fn stale_company() {
        assert_eq!(stale_company_problem(Some(" ACME ")), None);
        assert!(
            stale_company_problem(Some("Your_Company_Id"))
                .unwrap()
                .contains("'Your_Company_Id' from the Default Company")
        );
    }

    #[test]
    fn python_reprs() {
        let v: Json = serde_json::from_str(r#"{"a": [1, 1.0, null, true, "it's"]}"#).unwrap();
        assert_eq!(py_repr(&v), r#"{'a': [1, 1.0, None, True, "it's"]}"#);
    }
}
