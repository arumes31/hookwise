//! Forwarding connector management (customer_webhooks.py) and explicit dry-runs and test sends
//! (forwarding_test.py). The service logic lives in `crate::forwarding`.

use std::collections::BTreeMap;

use minijinja::Value;
use serde_json::{Map, Value as Json, json};

use crate::db::{self, Rec};
use crate::forwarding::{self as fw, FwError, Hook};
use crate::models::insert_audit;
use crate::pystr::strip;
use crate::routes::url;
use crate::web::{Ctx, Fail, Resp, Result, render_page, werkzeug_error};
use crate::{pyjson, rbac};

const MAX_TEST_PAYLOAD_BYTES: usize = 256 * 1024;

/// The endpoints this module answers; None for any other endpoint.
pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Option<Result<Resp>> {
    Some(match endpoint {
        "main.customer_webhooks" => customer_webhooks(cx).await,
        "main.new_customer_webhook" => new_customer_webhook(cx).await,
        "main.edit_customer_webhook" => edit_customer_webhook(cx).await,
        "main.reveal_customer_webhook_target" => reveal_customer_webhook_target(cx).await,
        "main.toggle_customer_webhook" => toggle_customer_webhook(cx).await,
        "main.customer_webhook_deliveries" => customer_webhook_deliveries(cx).await,
        "main.clear_customer_webhook_history" => clear_customer_webhook_history(cx).await,
        "main.test_customer_webhook" => test_customer_webhook(cx).await,
        _ => return None,
    })
}

/// `@requires(permission)`: off passes, log warns and passes, on denies.
async fn requires(cx: &mut Ctx, permission: &str) -> Result<Option<Resp>> {
    let mode = cx.app.rbac_mode().to_string();
    if mode == "off" || rbac::current_permissions(cx).await?.contains(permission) {
        return Ok(None);
    }
    if mode == "log" {
        tracing::warn!(
            "RBAC(log): {} fehlt {permission} fuer {} -- nicht blockiert",
            cx.session.get_str("username").unwrap_or_else(|| "?".into()),
            cx.path
        );
        return Ok(None);
    }
    Ok(Some(rbac::deny(cx, permission).await?))
}

macro_rules! guard {
    ($cx:expr, $perm:expr) => {
        crate::auth_required!($cx);
        if let Some(r) = requires($cx, $perm).await? {
            return Ok(r);
        }
    };
}

fn forbidden() -> Resp {
    werkzeug_error(
        403,
        "Forbidden",
        "You don't have the permission to access the requested resource. It is either read-protected or not readable by the server.",
    )
}

fn insufficient(permission: &str) -> Resp {
    Resp::json(
        403,
        &json!({"message": "Insufficient permissions", "required": permission}),
    )
}

async fn get_or_404(cx: &Ctx, id: &str) -> Result<Rec> {
    fw::load_hook(&cx.app.db, id, false)
        .await?
        .ok_or(Fail::Abort(404))
}

/// The connector for templates, with `hook.config` like the relationship.
async fn hook_value(cx: &Ctx, rec: &Rec) -> Result<Value> {
    let config = fw::load_config(&cx.app.db, rec.s("config_id").unwrap_or("")).await?;
    Ok(rec.value_with(vec![(
        "config",
        config.map_or(Value::from(()), |c| c.value()),
    )]))
}

fn fw_err(e: FwError) -> Fail {
    match e {
        FwError::Value(m) => Fail::Error(anyhow::anyhow!("ValueError: {m}")),
        FwError::Other(e) => Fail::Error(e),
    }
}

fn audit_user(cx: &mut Ctx) -> String {
    rbac::audit_user(cx)
}

// ---------------------------------------------------------------------------------------------
// customer_webhooks.py
// ---------------------------------------------------------------------------------------------

pub async fn customer_webhooks(cx: &mut Ctx) -> Result<Resp> {
    guard!(cx, "endpoint:read");
    let hooks = db::all(
        &cx.app.db,
        sqlx::query("SELECT * FROM customer_webhook ORDER BY created_at DESC"),
    )
    .await?;
    let mut hosts = BTreeMap::new();
    let mut values = Vec::new();
    for rec in &hooks {
        let shown = match fw::destination_urls(&Hook::from_rec(rec)) {
            Ok(urls) => {
                let parts: Option<Vec<String>> = urls
                    .iter()
                    .map(|u| {
                        fw::checked_urlsplit(u)
                            .ok()
                            .map(|s| s.hostname().unwrap_or_default())
                    })
                    .collect();
                parts.map_or_else(|| "Ziel nicht lesbar".to_string(), |p| p.join(", "))
            }
            Err(FwError::Value(_)) => "Ziel nicht lesbar".to_string(),
            Err(FwError::Other(e)) => return Err(Fail::Error(e)),
        };
        hosts.insert(rec.id(), shown);
        values.push(hook_value(cx, rec).await?);
    }
    render_page(
        cx,
        200,
        "customer_webhooks.html",
        vec![
            ("hooks", Value::from(values)),
            ("hosts", crate::templates::from_serialize(&hosts)),
        ],
    )
    .await
}

/// `_render_form(hook, values, error)`.
async fn render_form(
    cx: &mut Ctx,
    status: u16,
    hook: Option<&Rec>,
    values: Option<Map<String, Json>>,
    error: Option<String>,
) -> Result<Resp> {
    let configs = db::all(
        &cx.app.db,
        sqlx::query("SELECT * FROM webhook_config WHERE archived_at IS NULL ORDER BY name"),
    )
    .await?;
    let companies: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT DISTINCT company_id, description FROM global_mapping")
            .fetch_all(&cx.app.db)
            .await?;
    let targets = match hook {
        Some(h) => fw::destination_urls(&Hook::from_rec(h)).map_err(fw_err)?,
        None => Vec::new(),
    };
    let target_hosts: Vec<Option<String>> = targets.iter().map(|u| fw::hostname(u)).collect();
    let hook_v = match hook {
        Some(h) => hook_value(cx, h).await?,
        None => Value::from(()),
    };
    let companies_v: Vec<Value> = companies
        .into_iter()
        .map(|(c, d)| Value::from(vec![Value::from(c), Value::from(d)]))
        .collect();
    render_page(
        cx,
        status,
        "customer_webhook_form.html",
        vec![
            ("hook", hook_v),
            (
                "values",
                values.map_or(Value::from(()), |v| crate::templates::from_serialize(&v)),
            ),
            ("configs", db::values(&configs)),
            ("companies", Value::from(companies_v)),
            ("error", Value::from(error)),
            (
                "target_hosts",
                crate::templates::from_serialize(&target_hosts),
            ),
        ],
    )
    .await
}

/// `_save(hook, creating)`.
async fn save(cx: &mut Ctx, rec: Option<Rec>) -> Result<Resp> {
    let creating = rec.is_none();
    let mut tx = cx.app.db.begin().await?;
    // `.with_for_update()`: edits of one connector are serialized.
    let mut hook = match &rec {
        Some(r) => Hook::from_rec(
            &fw::load_hook(&mut *tx, &r.id(), true)
                .await?
                .ok_or(Fail::Abort(404))?,
        ),
        None => Hook::default(),
    };
    let form: Vec<(String, String)> = cx.form().to_vec();
    let get = |k: &str| form.iter().find(|(n, _)| n == k).map(|(_, v)| v.clone());
    let has = |k: &str| form.iter().any(|(n, _)| n == k);
    let severity_submitted = [
        "severity_filter_present",
        "severity_path",
        "minimum_severity",
    ]
    .iter()
    .any(|f| has(f));
    let status_submitted = ["status_filter_present", "status_path"]
        .iter()
        .any(|f| has(f));
    let result: std::result::Result<(), FwError> = async {
        let name = strip(&get("name").unwrap_or_default()).to_string();
        let comment = strip(&get("comment").unwrap_or_default()).to_string();
        let company_id = strip(&get("company_id").unwrap_or_default()).to_string();
        let config = fw::load_config(&mut *tx, &get("config_id").unwrap_or_default()).await?;
        let path = strip(&get("score_path").unwrap_or_default()).to_string();
        let payload_format = strip(&get("payload_format").unwrap_or_else(|| hook.payload_format.clone().filter(|f| !f.is_empty()).unwrap_or_else(|| "hookwise".into()))).to_string();
        let threshold = if path.is_empty() { Some(0.0) } else { get("minimum_score").and_then(|s| fw::numeric_score(&Json::String(s))) };
        let previous = if creating { Vec::new() } else { fw::destination_urls(&hook)? };
        let submitted = form_list_from(&form, "target_url");
        let slots = form_list_from(&form, "target_slot");
        let mut urls: Vec<String> = Vec::new();
        if !slots.is_empty() {
            let named: Vec<&String> = slots.iter().filter(|s| *s != "new").collect();
            let unique: std::collections::HashSet<&&String> = named.iter().collect();
            if slots.len() != submitted.len() || unique.len() != named.len() {
                return Err(FwError::Value("Ungültige Zielauswahl.".into()));
            }
            for (slot, value) in slots.iter().zip(&submitted) {
                let index = if slot == "new" {
                    None
                } else {
                    let decimal = !slot.is_empty() && slot.chars().all(char::is_numeric);
                    match decimal.then(|| crate::pyint::parse_int(slot)).flatten() {
                        Some(i) if i >= 0 && i < previous.len() as i128 => Some(i as usize),
                        _ => return Err(FwError::Value("Ungültige Zielauswahl.".into())),
                    }
                };
                let value = strip(value).to_string();
                urls.push(if !value.is_empty() { value } else { index.map_or(String::new(), |i| previous[i].clone()) });
            }
        } else {
            urls = submitted.iter().map(|v| strip(v).to_string()).filter(|v| !v.is_empty()).collect();
            if urls.is_empty() {
                urls = previous.clone();
            }
        }
        fw::validate_target_urls(&urls.iter().cloned().map(Some).collect::<Vec<_>>())?;
        if name.is_empty() || name.chars().count() > 100 || company_id.is_empty() || company_id.chars().count() > 50 {
            return Err(FwError::Value("Name (max. 100 Zeichen) und CW Company ID (max. 50 Zeichen) sind erforderlich.".into()));
        }
        if comment.chars().count() > 2000 {
            return Err(FwError::Value("Der Kommentar darf höchstens 2000 Zeichen enthalten.".into()));
        }
        let Some(config) = config.filter(|c| !c.b("archived_at")) else {
            return Err(FwError::Value("Bitte einen gültigen Quell-Endpoint auswählen.".into()));
        };
        let Some(threshold) = threshold else {
            return Err(FwError::Value("Der Mindestscore muss eine endliche Zahl ab 0 sein.".into()));
        };
        if !path.is_empty() {
            fw::validate_score_path(&path)?;
        }
        if !creating && (hook.company() != company_id || hook.config() != config.id()) {
            return Err(FwError::Value("Kunde und Quelle sind fest zugeordnet. Dafür bitte einen neuen Webhook anlegen.".into()));
        }
        for field in ["bearer_token", "signing_secret"] {
            let v = strip(&get(field).unwrap_or_default()).to_string();
            if v.chars().count() > 2048 || v.contains(['\r', '\n']) {
                return Err(FwError::Value("Zugangsdaten dürfen höchstens 2048 Zeichen und keine Zeilenumbrüche enthalten.".into()));
            }
        }
        hook.name = Some(name);
        hook.company_id = Some(company_id);
        hook.config_id = Some(config.id());
        hook.comment = Some(comment).filter(|c| !c.is_empty());
        hook.score_path = Some(path);
        hook.minimum_score = Some(threshold);
        if severity_submitted {
            let minimum = get("minimum_severity").unwrap_or_else(|| hook.minimum_severity.clone().filter(|m| !m.is_empty()).unwrap_or_else(|| "high".into()));
            fw::set_severity_filter(&mut tx, &mut hook, strip(&get("severity_path").unwrap_or_default()), strip(&minimum)).await?;
        }
        if status_submitted {
            fw::set_status_filter(&mut tx, &mut hook, strip(&get("status_path").unwrap_or_default())).await?;
        }
        hook.is_enabled = Some(get("is_enabled").as_deref() == Some("on"));
        let mut credentials = Vec::new();
        for field in ["bearer_token", "signing_secret"] {
            let v = strip(&get(field).unwrap_or_default()).to_string();
            if !v.is_empty() {
                credentials.push((field, Some(v)));
            } else if get(&format!("clear_{field}")).as_deref() == Some("on") {
                credentials.push((field, None));
            }
        }
        fw::set_destination(&mut tx, &mut hook, &urls, credentials, false).await?;
        let routing_key = get("pagerduty_routing_key").map(|k| strip(&k).to_string()).filter(|k| !k.is_empty());
        fw::set_payload_format(&mut tx, &mut hook, &payload_format, routing_key.as_deref(), get("clear_pagerduty_routing_key").as_deref() == Some("on")).await?;
        fw::save_hook(&mut tx, &mut hook).await?;
        Ok(())
    }
    .await;
    match result {
        Ok(()) => {
            let action = if creating {
                "customer_webhook_create"
            } else {
                "customer_webhook_update"
            };
            let details = format!(
                "Customer webhook {}; company {}",
                hook.id_str(),
                hook.company()
            );
            let user = audit_user(cx);
            insert_audit(&mut *tx, &user, action, Some(hook.config()), Some(&details)).await?;
            tx.commit().await?;
            cx.session
                .flash("Forwarding connector gespeichert.", "success");
            Ok(Resp::redirect(&url("main.customer_webhooks", &[]), 302))
        }
        Err(FwError::Other(e)) => Err(Fail::Error(e)),
        Err(FwError::Value(message)) => {
            tx.rollback().await?;
            // Never reflect credentials or the target URL back into the form.
            let mut safe = Map::new();
            for key in [
                "name",
                "comment",
                "company_id",
                "config_id",
                "score_path",
                "minimum_score",
                "is_enabled",
            ] {
                safe.insert(key.into(), json!(get(key).unwrap_or_default()));
            }
            // After the rollback the edited connector shows its stored state again.
            let fresh = match &rec {
                Some(r) => fw::load_hook(&cx.app.db, &r.id(), false).await?,
                None => None,
            };
            let stored = fresh.as_ref().map(Hook::from_rec).unwrap_or_default();
            safe.insert(
                "payload_format".into(),
                json!(get("payload_format").unwrap_or_else(|| {
                    stored
                        .payload_format
                        .clone()
                        .filter(|f| !f.is_empty())
                        .unwrap_or_else(|| "hookwise".into())
                })),
            );
            if severity_submitted {
                safe.insert(
                    "severity_path".into(),
                    json!(get("severity_path").unwrap_or_default()),
                );
                let fallback = if creating {
                    hook.minimum_severity.clone()
                } else {
                    stored.minimum_severity.clone()
                };
                safe.insert(
                    "minimum_severity".into(),
                    json!(get("minimum_severity").unwrap_or_else(|| {
                        fallback
                            .filter(|m| !m.is_empty())
                            .unwrap_or_else(|| "high".into())
                    })),
                );
            }
            if status_submitted {
                safe.insert(
                    "status_path".into(),
                    json!(get("status_path").unwrap_or_default()),
                );
            }
            render_form(cx, 400, fresh.as_ref(), Some(safe), Some(message)).await
        }
    }
}

fn form_list_from(form: &[(String, String)], name: &str) -> Vec<String> {
    form.iter()
        .filter(|(k, _)| k == name)
        .map(|(_, v)| v.clone())
        .collect()
}

pub async fn new_customer_webhook(cx: &mut Ctx) -> Result<Resp> {
    guard!(cx, "endpoint:write");
    if cx.method == axum::http::Method::POST {
        return save(cx, None).await;
    }
    render_form(cx, 200, None, None, None).await
}

pub async fn edit_customer_webhook(cx: &mut Ctx) -> Result<Resp> {
    guard!(cx, "endpoint:write");
    let id = cx.view_arg("webhook_id").to_string();
    let rec = get_or_404(cx, &id).await?;
    if cx.method == axum::http::Method::POST {
        return save(cx, Some(rec)).await;
    }
    render_form(cx, 200, Some(&rec), None, None).await
}

pub async fn reveal_customer_webhook_target(cx: &mut Ctx) -> Result<Resp> {
    guard!(cx, "secret:reveal");
    // URLs may contain customer API keys: enforced even during a permissive RBAC rollout.
    let permissions = rbac::current_permissions(cx).await?;
    for permission in ["endpoint:write", "secret:reveal"] {
        if !permissions.contains(permission) {
            return Ok(insufficient(permission));
        }
    }
    let id = cx.view_arg("webhook_id").to_string();
    let rec = get_or_404(cx, &id).await?;
    let targets = fw::destination_urls(&Hook::from_rec(&rec)).map_err(fw_err)?;
    let index: usize = cx.view_arg("target_index").parse().unwrap_or(usize::MAX);
    if index >= targets.len() {
        return Ok(Resp::json(404, &json!({"message": "Ziel nicht gefunden."})));
    }
    let details = format!("Customer webhook {id}; target {}", index + 1);
    crate::auth::audit(
        cx,
        "customer_webhook_target_reveal",
        rec.s("config_id"),
        &details,
    )
    .await?;
    let mut r = Resp::json(200, &json!({"url": targets[index]}));
    r.set_header("Cache-Control", "no-store");
    r.set_header("Pragma", "no-cache");
    Ok(r)
}

pub async fn toggle_customer_webhook(cx: &mut Ctx) -> Result<Resp> {
    guard!(cx, "endpoint:write");
    let id = cx.view_arg("webhook_id").to_string();
    let rec = get_or_404(cx, &id).await?;
    let enabled = !rec.b("is_enabled");
    let mut tx = cx.app.db.begin().await?;
    sqlx::query("UPDATE customer_webhook SET is_enabled = $1 WHERE id = $2")
        .bind(enabled)
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    let details = format!(
        "Customer webhook {id}; enabled={}",
        if enabled { "True" } else { "False" }
    );
    let user = audit_user(cx);
    insert_audit(
        &mut *tx,
        &user,
        "customer_webhook_toggle",
        rec.s("config_id"),
        Some(&details),
    )
    .await?;
    tx.commit().await?;
    Ok(Resp::redirect(&url("main.customer_webhooks", &[]), 302))
}

pub async fn customer_webhook_deliveries(cx: &mut Ctx) -> Result<Resp> {
    guard!(cx, "history:read");
    let id = cx.view_arg("webhook_id").to_string();
    let rec = get_or_404(cx, &id).await?;
    // request.args.get("page", 1, type=int)
    let page = cx
        .arg("page")
        .and_then(crate::pyint::parse_int)
        .map_or(1, |p| p.clamp(i64::MIN as i128, i64::MAX as i128) as i64)
        .max(1);
    let per_page = 50i64;
    let total: i64 =
        sqlx::query_scalar("SELECT count(*) FROM customer_webhook_delivery WHERE webhook_id = $1")
            .bind(&id)
            .fetch_one(&cx.app.db)
            .await?;
    let items = db::all(
        &cx.app.db,
        sqlx::query("SELECT * FROM customer_webhook_delivery WHERE webhook_id = $1 ORDER BY created_at DESC LIMIT $2 OFFSET $3").bind(&id).bind(per_page).bind((page - 1).saturating_mul(per_page)),
    )
    .await?;
    let pages = if total == 0 {
        0
    } else {
        (total + per_page - 1) / per_page
    };
    let map: BTreeMap<&str, Value> = BTreeMap::from([
        ("items", db::values(&items)),
        ("page", Value::from(page)),
        ("total", Value::from(total)),
        ("has_prev", Value::from(page > 1)),
        ("prev_num", Value::from((page > 1).then(|| page - 1))),
        ("has_next", Value::from(page < pages)),
        ("next_num", Value::from((page < pages).then(|| page + 1))),
    ]);
    let hook = hook_value(cx, &rec).await?;
    render_page(
        cx,
        200,
        "customer_webhook_deliveries.html",
        vec![("hook", hook), ("deliveries", Value::from(map))],
    )
    .await
}

pub async fn clear_customer_webhook_history(cx: &mut Ctx) -> Result<Resp> {
    guard!(cx, "history:delete");
    let id = cx.view_arg("webhook_id").to_string();
    let rec = get_or_404(cx, &id).await?;
    let mut tx = cx.app.db.begin().await?;
    let count = sqlx::query("DELETE FROM customer_webhook_delivery WHERE webhook_id = $1 AND status IN ('delivered', 'failed', 'cancelled')").bind(&id).execute(&mut *tx).await?.rows_affected();
    let user = audit_user(cx);
    insert_audit(
        &mut *tx,
        &user,
        "forwarding_history_clear",
        rec.s("config_id"),
        Some(&format!("Cleared {count} forwarding deliveries")),
    )
    .await?;
    tx.commit().await?;
    cx.session.flash(
        "Forwarding history cleared. Pending deliveries were kept.",
        "success",
    );
    Ok(Resp::redirect(
        &url("main.customer_webhook_deliveries", &[("webhook_id", &id)]),
        302,
    ))
}

// ---------------------------------------------------------------------------------------------
// forwarding_test.py
// ---------------------------------------------------------------------------------------------

/// `_sample_payload(hook)`.
async fn sample_payload(cx: &Ctx, hook: &Hook) -> Result<Json> {
    let tenant_value: Option<String> = sqlx::query_scalar("SELECT tenant_value FROM global_mapping WHERE company_id = $1 ORDER BY tenant_value LIMIT 1")
        .bind(hook.company())
        .fetch_optional(&cx.app.db)
        .await?;
    let tenant = tenant_value
        .filter(|t| !t.contains(['*', '?']))
        .unwrap_or_else(|| "customer.example".into());
    let mut incident = Map::new();
    incident.insert("IncidentID".into(), json!("hookwise-test"));
    incident.insert("IncidentName".into(), json!("Hookwise Testalarm"));
    incident.insert("Severity".into(), json!("informational"));
    incident.insert("Tenant".into(), json!(tenant));
    if !hook.status_path().is_empty() {
        incident.insert("Status".into(), json!("Active"));
    }
    Ok(
        json!({"Tenant": tenant, "TaskInfo": {"Command": "Get-CIPPAlertDefenderIncidents", "Tenant": "AllTenants"}, "Results": [incident]}),
    )
}

/// `json.loads(raw, parse_constant=reject)`: NaN/Infinity are refused like invalid JSON.
fn load_json(raw: &str) -> Option<Json> {
    pyjson::loads_without_constants(raw).ok()
}

enum History {
    None(String),
    Loaded(Json, String),
}

/// `_load_history(hook)`; Err(Abort) for 403/404.
async fn load_history(cx: &mut Ctx, hook: &Hook) -> Result<std::result::Result<History, Resp>> {
    let log_id = cx
        .arg("log_id")
        .filter(|l| !l.is_empty())
        .map(str::to_string);
    if log_id.is_none() && cx.arg("latest") != Some("1") {
        return Ok(Ok(History::None(String::new())));
    }
    if !rbac::current_permissions(cx)
        .await?
        .contains("history:read")
    {
        return Ok(Err(forbidden()));
    }
    let base = "SELECT request_id, payload FROM webhook_log WHERE config_id = $1 AND (error_type IS NULL OR error_type != 'request_rejected')";
    let log = match &log_id {
        Some(id) => {
            let row = db::one(
                &cx.app.db,
                sqlx::query(sqlx::AssertSqlSafe(format!("{base} AND id = $2 LIMIT 1")))
                    .bind(hook.config())
                    .bind(id),
            )
            .await?;
            Some(row.ok_or(Fail::Abort(404))?)
        }
        None => {
            db::one(
                &cx.app.db,
                sqlx::query(sqlx::AssertSqlSafe(format!(
                    "{base} ORDER BY created_at DESC LIMIT 1"
                )))
                .bind(hook.config()),
            )
            .await?
        }
    };
    let Some(log) = log else {
        return Ok(Ok(History::None(
            "Für diesen Quell-Endpoint gibt es noch keine gespeicherte Meldung.".into(),
        )));
    };
    let payload = log.s("payload").unwrap_or("");
    let data = if payload.len() > MAX_TEST_PAYLOAD_BYTES {
        None
    } else {
        load_json(payload).filter(Json::is_object)
    };
    Ok(Ok(match data {
        Some(d) => History::Loaded(
            fw::sanitized_alert(&d),
            format!(
                "Meldung {} aus dem Quell-Endpoint geladen.",
                log.s("request_id").unwrap_or("None")
            ),
        ),
        None => {
            History::None("Diese gespeicherte Meldung eignet sich nicht als Test-Payload.".into())
        }
    }))
}

fn token_hex(n: usize) -> String {
    let mut b = vec![0u8; n];
    rand::RngExt::fill(&mut rand::rng(), &mut b[..]);
    hex::encode(b)
}

/// `dict(list(d.items())[-9:])`.
fn last_nine(v: Option<&Json>) -> Map<String, Json> {
    let m = v.and_then(Json::as_object).cloned().unwrap_or_default();
    let skip = m.len().saturating_sub(9);
    m.into_iter().skip(skip).collect()
}

struct TestState {
    evaluation: Option<fw::Evaluation>,
    previews: Vec<String>,
    targets: Vec<Option<String>>,
    duplicates: i64,
    payload_text: String,
}

/// The POST body of `test_customer_webhook`: Ok(Some(redirect)) after a send.
async fn test_post(
    cx: &mut Ctx,
    hook: &mut Hook,
    token_record: &Map<String, Json>,
    test_token: &str,
    st: &mut TestState,
) -> std::result::Result<Option<Resp>, FwError> {
    let raw = cx.form_get("payload").unwrap_or_default();
    if raw.len() > MAX_TEST_PAYLOAD_BYTES {
        return Err(FwError::Value(
            "Die Test-Payload darf höchstens 256 KiB groß sein.".into(),
        ));
    }
    let Some(payload) = load_json(&raw) else {
        return Err(FwError::Value("Bitte gültiges JSON einfügen.".into()));
    };
    if !payload.is_object() {
        return Err(FwError::Value(
            "Die Test-Payload muss ein JSON-Objekt sein.".into(),
        ));
    }
    st.payload_text = pyjson::dumps(&fw::sanitized_alert(&payload), fw::PRETTY);
    let mut tx = cx.app.db.begin().await?;
    let evaluation = fw::evaluate_customer_webhook(&mut tx, hook, &payload).await?;
    st.targets = evaluation.targets.iter().map(|u| fw::hostname(u)).collect();
    st.evaluation = Some(evaluation.clone());
    if evaluation.matches.len() * evaluation.targets.len() > 100 {
        return Err(FwError::Value(
            "Maximal 100 Zustellungen pro Test. Bitte die Payload verkleinern.".into(),
        ));
    }
    let config_name = fw::load_config(&mut *tx, hook.config())
        .await?
        .map_or(Json::Null, |c| c.get("name").to_json());
    for (score, alert) in &evaluation.matches {
        let preview = fw::preview_delivery_payload(
            hook,
            &fw::build_alert_payload(hook, &config_name, Some("dry-run"), *score, alert, true),
        )?;
        st.previews.push(pyjson::dumps(&preview, fw::PRETTY));
        let key = fw::alert_key(hook.company(), alert);
        for index in 0..evaluation.targets.len() {
            let n: i64 = sqlx::query_scalar("SELECT count(*) FROM customer_webhook_delivery WHERE webhook_id = $1 AND event_key = $2")
                .bind(hook.id_str())
                .bind(fw::target_key(&key, index))
                .fetch_one(&mut *tx)
                .await?;
            st.duplicates += n;
        }
    }
    let action = cx.form_get("action").unwrap_or_else(|| "preview".into());
    if action != "preview" && action != "send" {
        return Err(FwError::Value("Ungültige Testaktion.".into()));
    }
    if action != "send" {
        return Ok(None);
    }
    if cx.form_get("confirm_send").as_deref() != Some("on") {
        return Err(FwError::Value(
            "Bitte den tatsächlichen Versand an die gespeicherten Ziele bestätigen.".into(),
        ));
    }
    let submitted = cx.form_get("test_token").unwrap_or_default();
    if test_token.is_empty()
        || !crate::crypto::constant_eq(submitted.as_bytes(), test_token.as_bytes())
    {
        return Err(FwError::Value(
            "Das Testformular ist abgelaufen. Seite neu laden und erneut prüfen.".into(),
        ));
    }
    let check = |hook: &Hook| -> std::result::Result<(), FwError> {
        if token_record
            .get("status_path")
            .cloned()
            .unwrap_or(json!(""))
            != json!(hook.status_path())
        {
            return Err(FwError::Value(
                "Der Status-Filter wurde geändert. Seite neu laden und erneut prüfen.".into(),
            ));
        }
        if token_record
            .get("generation")
            .cloned()
            .unwrap_or(Json::Null)
            != json!(hook.destination_generation)
        {
            return Err(FwError::Value(
                "Die Zustellziele wurden geändert. Seite neu laden und die Ziele erneut prüfen."
                    .into(),
            ));
        }
        Ok(())
    };
    check(hook)?;
    if !evaluation.eligible {
        return Err(FwError::Value(evaluation.message.clone()));
    }
    // Serialize with target edits; never send to URLs supplied by the test form.
    let locked = fw::load_hook(&mut *tx, hook.id_str(), true)
        .await?
        .ok_or_else(|| anyhow::anyhow!("No row was found when one was required"))?;
    *hook = Hook::from_rec(&locked);
    check(hook)?;
    let evaluation = fw::evaluate_customer_webhook(&mut tx, hook, &payload).await?;
    st.evaluation = Some(evaluation.clone());
    if !evaluation.eligible {
        return Err(FwError::Value(evaluation.message.clone()));
    }
    if evaluation.matches.len() * evaluation.targets.len() > 100 {
        return Err(FwError::Value(
            "Maximal 100 Zustellungen pro Test. Bitte die Payload verkleinern.".into(),
        ));
    }
    let mut count = 0;
    for (alert_index, (score, alert)) in evaluation.matches.iter().enumerate() {
        let body = pyjson::dumps(
            &fw::build_alert_payload(
                hook,
                &config_name,
                Some(&format!("test-{test_token}")),
                *score,
                alert,
                true,
            ),
            fw::WIRE,
        );
        for index in 0..evaluation.targets.len() {
            let key = format!("test:{test_token}:{index}:{alert_index}");
            if fw::insert_delivery(
                &mut tx,
                hook.id_str(),
                None,
                &key,
                index,
                hook.destination_generation.unwrap_or(1),
                &body,
            )
            .await?
            {
                count += 1;
            }
        }
    }
    let user = audit_user(cx);
    insert_audit(
        &mut *tx,
        &user,
        "forwarding_test",
        Some(hook.config()),
        Some(&format!(
            "Connector {}; {count} test deliveries queued",
            hook.id_str()
        )),
    )
    .await?;
    tx.commit().await?;
    let mut batches = last_nine(cx.session.get("forwarding_test_batches"));
    let mut own: Vec<Json> = batches
        .get(hook.id_str())
        .and_then(Json::as_array)
        .cloned()
        .unwrap_or_default();
    own = own.split_off(own.len().saturating_sub(4));
    own.push(json!(test_token));
    batches.insert(hook.id_str().to_string(), Json::Array(own));
    cx.session
        .set("forwarding_test_batches", Json::Object(batches));
    cx.session.flash(
        &format!("{count} Testzustellungen vorgemerkt. Worker und Beat übernehmen den Versand."),
        "success",
    );
    Ok(Some(Resp::redirect(
        &url(
            "main.test_customer_webhook",
            &[("webhook_id", hook.id_str()), ("batch", test_token)],
        ),
        302,
    )))
}

pub async fn test_customer_webhook(cx: &mut Ctx) -> Result<Resp> {
    guard!(cx, "endpoint:test");
    // A test can trigger an external customer's alarm: enforced in every RBAC mode.
    if !rbac::current_permissions(cx)
        .await?
        .contains("endpoint:test")
    {
        return Ok(insufficient("endpoint:test"));
    }
    let id = cx.view_arg("webhook_id").to_string();
    let rec = get_or_404(cx, &id).await?;
    let mut hook = Hook::from_rec(&rec);
    let mut error: Option<String> = None;
    let mut source_note = "Synthetisches CIPP-Beispiel ohne numerischen Score. Eigene Payload einfügen oder letzte Meldung laden.".to_string();
    if !hook.status_path().is_empty() {
        source_note.push_str(
            " Status: Active wurde nur für dieses Beispiel ergänzt. Die aktuelle Standard-CIPP-Meldung enthält \
             keinen Status; CIPP muss ihn vor der produktiven Nutzung dieses Filters explizit mitsenden.",
        );
    }
    let mut payload = sample_payload(cx, &hook).await?;
    let is_get = cx.method == axum::http::Method::GET;
    if is_get {
        match load_history(cx, &hook).await? {
            Err(resp) => return Ok(resp),
            Ok(History::Loaded(data, note)) => {
                payload = data;
                source_note = note;
            }
            Ok(History::None(note)) => {
                if !note.is_empty() {
                    source_note = format!("{note} {source_note}");
                }
            }
        }
    }
    let mut st = TestState {
        evaluation: None,
        previews: vec![],
        targets: vec![],
        duplicates: 0,
        payload_text: pyjson::dumps(&payload, fw::PRETTY),
    };
    let mut tokens = cx
        .session
        .get("forwarding_test_tokens")
        .and_then(Json::as_object)
        .cloned()
        .unwrap_or_default();
    if is_get {
        // Keep only a bounded set of test forms in the signed session.
        tokens = last_nine(Some(&Json::Object(tokens)));
        tokens.insert(id.clone(), json!({"value": token_hex(16), "generation": hook.destination_generation, "status_path": hook.status_path()}));
        cx.session
            .set("forwarding_test_tokens", Json::Object(tokens.clone()));
    }
    // String records from a pre-upgrade session must not authorize a send.
    let token_record = tokens
        .get(&id)
        .and_then(Json::as_object)
        .cloned()
        .unwrap_or_default();
    let test_token = token_record
        .get("value")
        .and_then(Json::as_str)
        .unwrap_or("")
        .to_string();
    let mut status = 200;
    if !is_get {
        source_note =
            "Prüfung der eingefügten Payload gegen die gespeicherte Konfiguration.".into();
        match test_post(cx, &mut hook, &token_record, &test_token, &mut st).await {
            Ok(Some(redirect)) => return Ok(redirect),
            Ok(None) => {}
            Err(FwError::Value(m)) => {
                error = Some(m);
                status = 400;
            }
            Err(FwError::Other(e)) => return Err(Fail::Error(e)),
        }
    }
    let batch = cx.arg("batch").unwrap_or("").to_string();
    let mut test_deliveries = Vec::new();
    if batch.len() == 32
        && batch
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        let own = cx
            .session
            .get("forwarding_test_batches")
            .and_then(|b| b.get(&id))
            .and_then(Json::as_array)
            .cloned()
            .unwrap_or_default();
        if !own.contains(&json!(batch))
            && !rbac::current_permissions(cx)
                .await?
                .contains("history:read")
        {
            return Ok(forbidden());
        }
        test_deliveries = db::all(
            &cx.app.db,
            sqlx::query("SELECT * FROM customer_webhook_delivery WHERE webhook_id = $1 AND event_key LIKE $2 ORDER BY target_index").bind(&id).bind(format!("test:{batch}:%")),
        )
        .await?;
    }
    let hook_v = hook_value(cx, &rec).await?;
    render_page(
        cx,
        status,
        "customer_webhook_test.html",
        vec![
            ("hook", hook_v),
            ("payload_text", Value::from(st.payload_text)),
            ("source_note", Value::from(source_note)),
            (
                "evaluation",
                st.evaluation
                    .as_ref()
                    .map_or(Value::from(()), fw::Evaluation::value),
            ),
            ("previews", Value::from(st.previews)),
            ("targets", crate::templates::from_serialize(&st.targets)),
            ("duplicates", Value::from(st.duplicates)),
            ("error", Value::from(error)),
            ("test_token", Value::from(test_token)),
            ("test_deliveries", db::values(&test_deliveries)),
            ("batch", Value::from(batch)),
        ],
    )
    .await
}
