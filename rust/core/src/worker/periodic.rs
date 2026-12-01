//! The beat tasks: `cleanup_logs`, `verify_endpoint_health`, `check_webhook_timeouts`, and the
//! stale-monitor rules they share (services/stale_monitor.py).

use chrono::{Duration, Utc};
use redis::AsyncCommands;
use serde_json::{Map, Value as Json, json};

use super::TaskErr;
use super::orm::{self, H, Session};
use super::tasks::{add_audit, new_log};
use crate::app::App;
use crate::cw;
use crate::db::Cell;
use crate::live::log_to_web;
use crate::pyjson::{py_str, truthy};
use crate::pystr::strip;

pub const CHECK_INTERVAL_SECONDS: u64 = 300;
pub const LAST_RUN_REDIS_KEY: &str = "hookwise_timeout_check_last_run";
const PLACEHOLDER_COMPANY_IDS: [&str; 2] =
    ["connectwise_company_id_for_tickets", "your_company_id"];
const FAILED_RESULTS: [&str; 3] = ["create_failed", "repeat_failed", "error"];
const MAX_ERROR_LENGTH: usize = 1000;
const MAX_LOG_RETENTION_DAYS: i64 = 3650;
const TERMINAL_STATUSES: [&str; 3] = ["delivered", "failed", "cancelled"];

/// `effective_stale_company(customer_id_default)`.
pub fn effective_stale_company(customer: Option<&str>) -> (Option<String>, &'static str) {
    let c = strip(customer.unwrap_or("")).to_string();
    if !c.is_empty() {
        return (Some(c), "endpoint");
    }
    let e = strip(&std::env::var("CW_DEFAULT_COMPANY_ID").unwrap_or_default()).to_string();
    if !e.is_empty() {
        return (Some(e), "CW_DEFAULT_COMPANY_ID");
    }
    (None, "none")
}

/// `stale_company_problem(customer_id_default)`.
pub fn stale_company_problem(customer: Option<&str>) -> Option<String> {
    let (company, source) = effective_stale_company(customer);
    let Some(company) = company else {
        return Some("Stale endpoint alerts need a ConnectWise company: set a Default Company or configure CW_DEFAULT_COMPANY_ID.".into());
    };
    if PLACEHOLDER_COMPANY_IDS.contains(&company.to_lowercase().as_str()) {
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

/// `bounded_error(message)`.
pub fn bounded_error(m: &str) -> String {
    if m.chars().count() <= MAX_ERROR_LENGTH {
        m.to_string()
    } else {
        format!(
            "{}…",
            m.chars().take(MAX_ERROR_LENGTH - 1).collect::<String>()
        )
    }
}

fn retention_default() -> i64 {
    match crate::pyint::parse_int(
        &std::env::var("LOG_RETENTION_DAYS").unwrap_or_else(|_| "30".into()),
    ) {
        Some(v) if (1..=MAX_LOG_RETENTION_DAYS as i128).contains(&v) => v as i64,
        _ => 30,
    }
}

/// `cleanup_logs()`.
pub async fn cleanup_logs(app: &App) -> Result<(), TaskErr> {
    let mut r = app.redis.clone();
    let raw: Option<Vec<u8>> = r.get("hookwise_log_retention_days").await?;
    let mut days = match raw.filter(|v| !v.is_empty()) {
        None => retention_default(),
        Some(b) => match std::str::from_utf8(&b)
            .ok()
            .and_then(crate::pyint::parse_int)
        {
            Some(v) => v.clamp(i64::MIN as i128, i64::MAX as i128) as i64,
            None => {
                tracing::warn!(
                    "Log retention setting is not a whole number; falling back to the default."
                );
                retention_default()
            }
        },
    };
    if !(1..=MAX_LOG_RETENTION_DAYS).contains(&days) {
        let fallback = retention_default();
        tracing::error!(
            "Log retention of {days} days is out of range; using the configured default of {fallback} days instead."
        );
        days = fallback;
    }
    let cutoff = (Utc::now() - Duration::days(days)).naive_utc();
    let terminal: Vec<String> = TERMINAL_STATUSES.iter().map(|s| s.to_string()).collect();
    let mut tx = app.db.begin().await?;
    sqlx::query("DELETE FROM customer_webhook_delivery WHERE status = ANY($1) AND coalesce(completed_at, created_at) < $2").bind(&terminal).bind(cutoff).execute(&mut *tx).await?;
    sqlx::query("UPDATE customer_webhook_delivery SET payload = '{}' WHERE status = ANY($1) AND payload != '{}'").bind(&terminal).execute(&mut *tx).await?;
    let deleted = sqlx::query("DELETE FROM webhook_log WHERE created_at < $1")
        .bind(cutoff)
        .execute(&mut *tx)
        .await?
        .rows_affected();
    tx.commit().await?;
    tracing::info!("Cleaned up {deleted} log entries older than {days} days.");
    Ok(())
}

fn names(list: &Json) -> Result<Vec<Json>, TaskErr> {
    match list {
        Json::Array(a) => a
            .iter()
            .map(|it| {
                it.get("name")
                    .cloned()
                    .ok_or_else(|| TaskErr::new("KeyError", "'name'"))
            })
            .collect(),
        Json::Object(m) if m.is_empty() => Ok(vec![]),
        _ => Err(TaskErr::new(
            "TypeError",
            "string indices must be integers, not 'str'",
        )),
    }
}

/// `verify_endpoint_health()`: errors are logged and rolled back, never raised.
pub async fn verify_endpoint_health(app: &App) {
    if let Err(e) = verify_health(app).await {
        tracing::error!("Health verification task failed: {e}");
    }
}

async fn verify_health(app: &App) -> Result<(), TaskErr> {
    let client = cw::Client::new(&app.redis);
    let boards = cw::soft_ok(client.get_boards()).await?;
    if !truthy(&boards) {
        tracing::warn!("Skipping health check: Unable to fetch boards from CW.");
        return Ok(());
    }
    // {b["name"]: b["id"] for b in boards}
    let mut board_map: Vec<(Json, Json)> = Vec::new();
    for b in boards.as_array().cloned().unwrap_or_default() {
        let name = b
            .get("name")
            .cloned()
            .ok_or_else(|| TaskErr::new("KeyError", "'name'"))?;
        let id = b
            .get("id")
            .cloned()
            .ok_or_else(|| TaskErr::new("KeyError", "'id'"))?;
        match board_map.iter_mut().find(|(n, _)| *n == name) {
            Some(e) => e.1 = id,
            None => board_map.push((name, id)),
        }
    }
    let priority_names = names(&cw::soft_ok(client.get_priorities()).await?)?;
    let mut s = Session::new(&app.db);
    let ids: Vec<String> =
        sqlx::query_scalar("SELECT id FROM webhook_config WHERE webhook_config.is_enabled = true")
            .fetch_all(&app.db)
            .await?;
    let mut configs: Vec<H> = Vec::new();
    for id in &ids {
        if let Some(h) = s.get_by_id("webhook_config", id).await? {
            configs.push(h);
        }
    }
    let bid_of = |board: &str| {
        board_map
            .iter()
            .find(|(n, _)| n.as_str() == Some(board))
            .map(|(_, id)| id.clone())
    };
    let mut bids: Vec<Json> = Vec::new();
    for &c in &configs {
        if let (Some(board), true) = (
            s.str(c, "board").filter(|b| !b.is_empty()),
            s.str(c, "status").is_some_and(|v| !v.is_empty()),
        ) && let Some(bid) = bid_of(&board)
            && !bids.contains(&bid)
        {
            bids.push(bid);
        }
    }
    let mut status_cache: Vec<(Json, Vec<Json>)> = Vec::new();
    if !bids.is_empty() {
        let keys: Vec<String> = bids
            .iter()
            .map(|b| format!("hookwise_cw_statuses_{}", py_str(b)))
            .collect();
        let mut r = app.redis.clone();
        let cached: Vec<Option<String>> = match r.mget(&keys).await {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!("Redis MGET failed in health check: {e}");
                vec![None; bids.len()]
            }
        };
        for (i, bid) in bids.iter().enumerate() {
            if let Some(raw) = cached.get(i).cloned().flatten().filter(|v| !v.is_empty())
                && let Ok(statuses) = crate::pyjson::loads(&raw)
                && !matches!(statuses, Json::Number(_) | Json::Bool(_) | Json::Null)
            {
                match names(&statuses) {
                    Ok(n) => status_cache.push((bid.clone(), n)),
                    Err(e) if e.type_name == "TypeError" => {}
                    Err(e) => return Err(e),
                }
            }
            if !status_cache.iter().any(|(b, _)| b == bid) {
                let id = bid.as_i64().unwrap_or_default();
                let statuses = cw::soft_ok(client.get_board_statuses(id)).await?;
                if truthy(&statuses) {
                    status_cache.push((bid.clone(), names(&statuses)?));
                    let _: redis::RedisResult<()> = r
                        .set_ex(
                            format!("hookwise_cw_statuses_{}", py_str(bid)),
                            crate::pyjson::dumps(&statuses, crate::pyjson::DUMPS),
                            3600,
                        )
                        .await;
                } else {
                    status_cache.push((bid.clone(), vec![]));
                }
            }
        }
    }
    let mut updates = 0;
    for &c in &configs {
        let mut errors: Vec<String> = Vec::new();
        if let Some(board) = s.str(c, "board").filter(|b| !b.is_empty()) {
            match bid_of(&board) {
                None => errors.push(format!("Board '{board}' not found")),
                Some(bid) => {
                    if let Some(st) = s.str(c, "status").filter(|v| !v.is_empty()) {
                        let known = status_cache
                            .iter()
                            .find(|(b, _)| *b == bid)
                            .is_some_and(|(_, names)| names.contains(&Json::String(st.clone())));
                        if !known {
                            errors.push(format!("Status '{st}' not found"));
                        }
                    }
                }
            }
        }
        if let Some(p) = s.str(c, "priority").filter(|p| !p.is_empty())
            && !priority_names.contains(&Json::String(p.clone()))
        {
            errors.push(format!("Priority '{p}' not found"));
        }
        if s.bool(c, "timeout_alerts_enabled")
            && !s.bool(c, "is_draft")
            && let Some(problem) = stale_company_problem(s.str(c, "customer_id_default").as_deref())
        {
            errors.push(problem);
        }
        let (status, message) = if errors.is_empty() {
            ("OK".to_string(), "Configuration validated".to_string())
        } else {
            (
                "ERROR".to_string(),
                errors.join(" | ").chars().take(255).collect(),
            )
        };
        if s.str(c, "config_health_status").as_deref() != Some(&status)
            || s.str(c, "config_health_message").as_deref() != Some(&message)
        {
            s.set(c, "config_health_status", orm::s(&status));
            s.set(c, "config_health_message", orm::s(&message));
            updates += 1;
        }
    }
    if updates > 0 {
        s.commit().await?;
        tracing::info!("Health verification completed. Updated {updates} configs.");
    }
    Ok(())
}

fn set_stale_state(
    s: &mut Session,
    c: H,
    result: &str,
    error: Option<&str>,
    checked_at: chrono::DateTime<Utc>,
) {
    s.set(c, "stale_checked_at", Cell::Tstz(checked_at));
    s.set(c, "stale_check_result", orm::s(result));
    s.set(c, "stale_check_error", orm::opt_s(error));
}

fn round2(x: f64) -> Json {
    crate::user_sessions::float_json(crate::templates::py_round(x, 2))
}

/// `_record_stale_failure(...)`: history row, audit row and endpoint state; the stored error.
#[allow(clippy::too_many_arguments)]
async fn record_stale_failure(
    s: &mut Session,
    app: &App,
    c: H,
    run_id: &str,
    request_id: &str,
    alert: &str,
    action: Option<&str>,
    result: &str,
    message: &str,
    error: Option<&TaskErr>,
    hours: f64,
    checked_at: chrono::DateTime<Utc>,
) -> Result<String, TaskErr> {
    let detail = bounded_error(&match error {
        Some(e) => format!("{message}: {}", e.message),
        None => message.to_string(),
    });
    let error_type = error.map_or("StaleAlertFailed".to_string(), |e| e.type_name.clone());
    let customer = s.str(c, "customer_id_default");
    let (company, source) = effective_stale_company(customer.as_deref());
    let mut payload = Map::new();
    payload.insert("alert".into(), json!(alert));
    payload.insert("check_run_id".into(), json!(run_id));
    payload.insert("timeout_hours".into(), s.get(c, "timeout_hours").to_json());
    payload.insert("hours_stale".into(), round2(hours));
    payload.insert(
        "timeout_ticket_id".into(),
        s.get(c, "timeout_ticket_id").to_json(),
    );
    payload.insert("company".into(), json!(company));
    payload.insert("company_source".into(), json!(source));
    payload.insert("board".into(), s.get(c, "board").to_json());
    payload.insert("status".into(), s.get(c, "status").to_json());
    payload.insert("error_type".into(), json!(error_type));
    payload.insert(
        "retryable".into(),
        error
            .and_then(|e| e.retryable)
            .map_or(Json::Null, Json::Bool),
    );
    let cid = s.id(c);
    let ticket = s.get(c, "timeout_ticket_id").clone();
    new_log(
        s,
        vec![
            ("config_id", orm::s(&cid)),
            ("request_id", orm::s(request_id)),
            (
                "payload",
                orm::s(&crate::pyjson::dumps(
                    &Json::Object(payload),
                    crate::pyjson::DUMPS,
                )),
            ),
            ("status", orm::s("failed")),
            ("action", orm::opt_s(action)),
            ("ticket_id", ticket),
            ("source_ip", orm::s("system")),
            ("error_message", orm::s(&detail)),
            ("error_type", orm::s(&error_type)),
            ("correlation_id", orm::s(run_id)),
        ],
    );
    add_audit(s, "timeout_error", Some(&cid), &detail);
    set_stale_state(s, c, result, Some(&detail), checked_at);
    s.commit().await?;
    let name = s.str(c, "name").unwrap_or_default();
    tracing::error!("Stale alert for endpoint '{name}' failed ({result}): {detail}");
    log_to_web(
        &app.redis,
        &format!("Timeout alert failure: {detail}"),
        "error",
        &name,
        None,
        None,
    )
    .await;
    Ok(detail)
}

/// `check_webhook_timeouts()`: the run summary, also stored for the health checks.
pub async fn check_webhook_timeouts(app: &App) -> Json {
    let run_id = uuid::Uuid::new_v4().simple().to_string();
    let now = Utc::now();
    let mut summary = Map::new();
    summary.insert("run_id".into(), json!(run_id));
    summary.insert(
        "started_at".into(),
        json!(crate::templates::isoformat(&now.naive_utc(), true, 'T')),
    );
    for k in ["checked", "due", "created", "repeated", "failed"] {
        summary.insert(k.into(), json!(0));
    }
    summary.insert("failures".into(), json!([]));
    let client = cw::Client::new(&app.redis);
    let mut s = Session::new(&app.db);
    match timeouts_loop(app, &client, &mut s, &run_id, now, &mut summary).await {
        Ok(()) => {
            let failed = summary["failed"].as_i64().unwrap_or(0);
            summary.insert(
                "status".into(),
                json!(if failed > 0 { "partial_failed" } else { "ok" }),
            );
            match completion_message(&summary) {
                (true, m) => tracing::error!("{m}"),
                (false, m) => tracing::info!("{m}"),
            }
        }
        Err(e) => {
            summary.insert("status".into(), json!("failed"));
            summary.insert("error".into(), json!(bounded_error(&e.message)));
            tracing::error!("Webhook timeout check task failed: {e}");
            let _ = s.rollback().await;
        }
    }
    summary.insert("finished_at".into(), json!(crate::user_sessions::now_iso()));
    let v = Json::Object(summary);
    let mut r = app.redis.clone();
    if let Err(e) = r
        .set::<_, _, ()>(
            LAST_RUN_REDIS_KEY,
            crate::pyjson::dumps(&v, crate::pyjson::DUMPS),
        )
        .await
    {
        tracing::warn!("Could not store timeout check summary: {e}");
    }
    v
}

/// tasks.py's closing log line of a timeout check: (logged as error, message).
fn completion_message(summary: &Map<String, Json>) -> (bool, String) {
    let n = |k: &str| summary.get(k).and_then(Json::as_i64).unwrap_or(0);
    if n("failed") > 0 {
        let names: Vec<String> = summary
            .get("failures")
            .and_then(Json::as_array)
            .into_iter()
            .flatten()
            .map(|f| format!("'{}'", f["name"].as_str().unwrap_or_default()))
            .collect();
        let msg = format!(
            "Timeout check completed with {} failed endpoint(s): {}.",
            n("failed"),
            names.join(", ")
        );
        return (true, msg);
    }
    let updates = n("created") + n("repeated");
    if updates > 0 {
        (
            false,
            format!("Timeout check completed. Updated {updates} configuration(s)/ticket(s)."),
        )
    } else {
        (
            false,
            "Timeout check completed. No alerts written; endpoints may be stale or pending repeat."
                .into(),
        )
    }
}

fn bump(summary: &mut Map<String, Json>, k: &str) {
    let n = summary[k].as_i64().unwrap_or(0) + 1;
    summary.insert(k.into(), json!(n));
}

async fn timeouts_loop(
    app: &App,
    client: &cw::Client,
    s: &mut Session,
    run_id: &str,
    now: chrono::DateTime<Utc>,
    summary: &mut Map<String, Json>,
) -> Result<(), TaskErr> {
    let ids: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM webhook_config WHERE webhook_config.timeout_alerts_enabled = true AND webhook_config.is_enabled = true AND webhook_config.is_draft = false AND webhook_config.connectwise_delivery_enabled = true",
    )
    .fetch_all(&app.db)
    .await?;
    tracing::info!(
        "Starting timeout check for {} endpoints with alerts enabled (run {run_id}).",
        ids.len()
    );
    for id in &ids {
        bump(summary, "checked");
        // A fresh session per endpoint: SQLAlchemy reloads each expired config lazily when the
        // loop reaches it, so this reads the same values without reloading every config at each
        // commit (that was quadratic in the number of endpoints).
        *s = Session::new(&app.db);
        let Some(c) = s.get_by_id("webhook_config", id).await? else {
            return Err(TaskErr::new(
                "ObjectDeletedError",
                "Instance '<WebhookConfig>' has been deleted, or its row is otherwise not present.",
            ));
        };
        let name = s.str(c, "name").unwrap_or_default();
        let cid = s.id(c);
        let mut result = "not_due".to_string();
        let mut error_text: Option<String> = None;
        let mut hours = 0.0f64;
        let step = check_one(
            app,
            client,
            s,
            c,
            run_id,
            now,
            summary,
            &mut result,
            &mut error_text,
            &mut hours,
        )
        .await;
        if let Err(loop_e) = step {
            tracing::error!("Error processing timeout for endpoint '{name}': {loop_e}");
            s.rollback().await?;
            result = "error".into();
            match record_stale_failure(
                s,
                app,
                c,
                run_id,
                &format!("timeout-check-err-{run_id}"),
                "stale_endpoint_check",
                None,
                &result,
                "Stale check failed",
                Some(&loop_e),
                hours,
                now,
            )
            .await
            {
                Ok(d) => error_text = Some(d),
                Err(record_e) => {
                    let _ = s.rollback().await;
                    tracing::warn!("Could not store stale check failure for '{name}': {record_e}");
                }
            }
        }
        if FAILED_RESULTS.contains(&result.as_str()) {
            bump(summary, "failed");
            if let Some(Json::Array(f)) = summary.get_mut("failures") {
                f.push(
                    json!({"config_id": cid, "name": name, "result": result, "error": error_text}),
                );
            }
        }
    }
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn check_one(
    app: &App,
    client: &cw::Client,
    s: &mut Session,
    c: H,
    run_id: &str,
    now: chrono::DateTime<Utc>,
    summary: &mut Map<String, Json>,
    result: &mut String,
    error_text: &mut Option<String>,
    hours: &mut f64,
) -> Result<(), TaskErr> {
    let name = s.str(c, "name").unwrap_or_default();
    let last = if s.get(c, "last_seen_at").truthy() {
        s.get(c, "last_seen_at").utc()
    } else {
        s.get(c, "created_at").utc()
    };
    let Some(last) = last else {
        set_stale_state(s, c, "no_activity", None, now);
        s.commit().await?;
        return Ok(());
    };
    *hours = (now - last).num_microseconds().unwrap_or(0) as f64 / 3_600_000_000.0;
    let limit = s.int(c, "timeout_hours").filter(|h| *h != 0).unwrap_or(24);
    if *hours >= limit as f64 {
        bump(summary, "due");
        let first = s.get(c, "last_stale_alert_at").is_null();
        let mut repeat = false;
        if !first {
            let at = s.get(c, "last_stale_alert_at").utc().unwrap_or(now);
            if (now - at).num_microseconds().unwrap_or(0) as f64 / 3_600_000_000.0 >= limit as f64 {
                repeat = true;
            } else {
                *result = "repeat_not_due".into();
            }
        }
        if first || repeat {
            if let Some(tid) = s.int(c, "timeout_ticket_id").filter(|t| *t != 0) {
                match cw::soft(client.get_ticket(tid)).await {
                    Ok(t) => {
                        if truthy(&t) && t.get("closedFlag").is_some_and(truthy) {
                            tracing::info!(
                                "Timeout ticket #{tid} for '{name}' was manually closed. Clearing to allow a new alert."
                            );
                            s.set(c, "timeout_ticket_id", Cell::Null);
                            s.commit().await?;
                        }
                    }
                    Err(e) if e.is_not_found() => {
                        tracing::info!(
                            "Timeout ticket #{tid} for '{name}' was deleted or no longer exists. Clearing to allow a new alert."
                        );
                        s.set(c, "timeout_ticket_id", Cell::Null);
                    }
                    Err(e) if e.is_connectwise() => {
                        tracing::warn!("Transient error looking up timeout ticket: {e}")
                    }
                    Err(e) => return Err(e.into()),
                }
            }
            let timeout_hours = py_str(&s.get(c, "timeout_hours").to_json());
            if s.int(c, "timeout_ticket_id").filter(|t| *t != 0).is_none() {
                let summary_text =
                    format!("[TIMEOUT] Webhook Endpoint: {name} - No data for {timeout_hours}h");
                let last_seen = if s.get(c, "last_seen_at").truthy() {
                    orm::py_dt_str(s.get(c, "last_seen_at"))
                } else {
                    "Never".into()
                };
                let description = format!(
                    "The webhook endpoint '{name}' has not received any data for over {timeout_hours} hours.\nLast seen: {last_seen}\nEndpoint ID: {}",
                    s.id(c)
                );
                let js = |col: &str| s.str(c, col).map(Json::String);
                let payload = client.build_ticket_payload(
                    &summary_text,
                    &description,
                    s.str(c, "customer_id_default").as_deref(),
                    js("board").as_ref(),
                    js("status").as_ref(),
                    js("ticket_type").as_ref(),
                    js("subtype").as_ref(),
                    js("item").as_ref(),
                    js("priority").as_ref(),
                    None,
                    None,
                );
                let created = cw::soft(client.create_ticket(payload, &name)).await;
                let (new_ticket, create_error) = match created {
                    Ok(t) => (Some(t).filter(truthy), None),
                    Err(e) => (None, Some(TaskErr::from(e))),
                };
                if let Some(t) = new_ticket {
                    let tid_json = t
                        .get("id")
                        .cloned()
                        .ok_or_else(|| TaskErr::new("KeyError", "'id'"))?;
                    let tid_text = py_str(&tid_json);
                    s.set(
                        c,
                        "timeout_ticket_id",
                        tid_json.as_i64().map_or(Cell::Null, Cell::Int),
                    );
                    s.set(c, "last_stale_alert_at", Cell::Tstz(now));
                    *result = "alert_created".into();
                    bump(summary, "created");
                    tracing::warn!("Created timeout ticket #{tid_text} for endpoint '{name}'");
                    let cid = s.id(c);
                    add_audit(
                        s,
                        "timeout_alert",
                        Some(&cid),
                        &format!("Created timeout ticket #{tid_text}"),
                    );
                    let payload = json!({"alert": "stale_endpoint", "check_run_id": run_id, "timeout_hours": s.get(c, "timeout_hours").to_json()});
                    new_log(
                        s,
                        vec![
                            ("config_id", orm::s(&cid)),
                            ("request_id", orm::s(&format!("timeout-{run_id}"))),
                            (
                                "payload",
                                orm::s(&crate::pyjson::dumps(&payload, crate::pyjson::DUMPS)),
                            ),
                            ("status", orm::s("processed")),
                            ("action", orm::s("create")),
                            ("ticket_id", tid_json.as_i64().map_or(Cell::Null, Cell::Int)),
                            ("source_ip", orm::s("system")),
                            (
                                "error_message",
                                orm::s(&format!("Created timeout ticket #{tid_text}")),
                            ),
                            ("correlation_id", orm::s(run_id)),
                        ],
                    );
                    set_stale_state(s, c, result, None, now);
                    s.commit().await?;
                    log_to_web(&app.redis, &format!("Timeout alert: Created ticket #{tid_text} (No data for {timeout_hours}h)"), "warning", &name, None, None).await;
                } else {
                    *result = "create_failed".into();
                    *error_text = Some(
                        record_stale_failure(
                            s,
                            app,
                            c,
                            run_id,
                            &format!("timeout-err-{run_id}"),
                            "stale_endpoint",
                            Some("create"),
                            result,
                            "Could not create timeout ticket in ConnectWise",
                            create_error.as_ref(),
                            *hours,
                            now,
                        )
                        .await?,
                    );
                }
            } else {
                let tid = s.int(c, "timeout_ticket_id").unwrap_or_default();
                let note = format!(
                    "[REPEAT ALERT] Endpoint '{name}' is still stale.\nNo data received for over {:.1} hours.\nThreshold: {timeout_hours}h",
                    *hours
                );
                let (noted, note_error) =
                    match cw::soft_ok(client.add_ticket_note(tid, &note, false)).await {
                        Ok(ok) => (ok, None),
                        Err(e) => (false, Some(TaskErr::from(e))),
                    };
                if noted {
                    s.set(c, "last_stale_alert_at", Cell::Tstz(now));
                    *result = "repeat_noted".into();
                    bump(summary, "repeated");
                    tracing::info!("Added repeat alert note to ticket #{tid} for '{name}'");
                    let cid = s.id(c);
                    let mut p = Map::new();
                    p.insert("alert".into(), json!("stale_endpoint_repeat"));
                    p.insert("check_run_id".into(), json!(run_id));
                    p.insert("timeout_hours".into(), s.get(c, "timeout_hours").to_json());
                    p.insert("timeout_ticket_id".into(), json!(tid));
                    p.insert(
                        "last_stale_alert_at".into(),
                        json!(orm::py_isoformat(s.get(c, "last_stale_alert_at"))),
                    );
                    p.insert(
                        "created_at".into(),
                        json!(orm::py_isoformat(s.get(c, "created_at"))),
                    );
                    p.insert("hours_stale".into(), round2(*hours));
                    new_log(
                        s,
                        vec![
                            ("config_id", orm::s(&cid)),
                            ("request_id", orm::s(&format!("timeout-repeat-{run_id}"))),
                            (
                                "payload",
                                orm::s(&crate::pyjson::dumps(
                                    &Json::Object(p),
                                    crate::pyjson::DUMPS,
                                )),
                            ),
                            ("status", orm::s("processed")),
                            ("action", orm::s("update")),
                            ("ticket_id", Cell::Int(tid)),
                            ("source_ip", orm::s("system")),
                            (
                                "error_message",
                                orm::s(&format!("Added repeat alert note to ticket #{tid}")),
                            ),
                            ("correlation_id", orm::s(run_id)),
                        ],
                    );
                    set_stale_state(s, c, result, None, now);
                    s.commit().await?;
                    log_to_web(
                        &app.redis,
                        &format!("Timeout alert repeated: Added note to ticket #{tid}"),
                        "warning",
                        &name,
                        None,
                        None,
                    )
                    .await;
                } else {
                    *result = "repeat_failed".into();
                    let msg =
                        format!("Could not add repeat alert note to ticket #{tid} in ConnectWise");
                    *error_text = Some(
                        record_stale_failure(
                            s,
                            app,
                            c,
                            run_id,
                            &format!("timeout-err-{run_id}"),
                            "stale_endpoint_repeat_failed",
                            Some("update"),
                            result,
                            &msg,
                            note_error.as_ref(),
                            *hours,
                            now,
                        )
                        .await?,
                    );
                }
            }
        }
    }
    if result.as_str() == "not_due" || result.as_str() == "repeat_not_due" {
        set_stale_state(s, c, result, None, now);
        s.commit().await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completion_lines_match_tasks_py() {
        let summary = |v: Json| v.as_object().cloned().unwrap();
        assert_eq!(
            completion_message(&summary(
                json!({"failed": 2, "failures": [{"name": "a"}, {"name": "b"}]})
            )),
            (
                true,
                "Timeout check completed with 2 failed endpoint(s): 'a', 'b'.".into()
            )
        );
        assert_eq!(
            completion_message(&summary(json!({"failed": 0, "created": 1, "repeated": 2}))),
            (
                false,
                "Timeout check completed. Updated 3 configuration(s)/ticket(s).".into()
            )
        );
        assert_eq!(
            completion_message(&summary(json!({"failed": 0, "created": 0, "repeated": 0}))),
            (
                false,
                "Timeout check completed. No alerts written; endpoints may be stale or pending repeat."
                    .into()
            )
        );
    }
}
