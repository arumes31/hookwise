//! History troubleshooting, saved-search, replay and operations APIs (history_ops.py).

use chrono::{Duration, Utc};
use redis::AsyncCommands;
use serde_json::{Map, Value as Json, json};

use super::history::{
    LOG_SELECT, arg_int, endpoint_accepts_replay, filter_logs, get_log, log_to_dict,
    missing_permission, stage_replay, token_hex4,
};
use crate::db::{self, Rec};
use crate::live::mask_secrets;
use crate::models::{new_id, now_naive};
use crate::web::{Ctx, Fail, Resp, Result};
use crate::{pyjson, pyrepr, rbac};

const FILTER_KEYS: [&str; 14] = [
    "date_from",
    "date_to",
    "endpoint_id",
    "status",
    "search",
    "ticket",
    "request_id",
    "error_type",
    "http_status",
    "min_processing",
    "max_processing",
    "min_retry",
    "max_retry",
    "dlq_only",
];
const MAX_REPLAY_BYTES: usize = 256 * 1024;
const INACTIVE_REPLAY_MESSAGE: &str =
    "The endpoint is paused or archived; resume it before replaying.";

pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Option<Result<Resp>> {
    Some(match endpoint {
        "main.history_advanced" => history_advanced(cx).await,
        "main.saved_history_searches" => saved_history_searches(cx).await,
        "main.delete_saved_history_search" => delete_saved_history_search(cx).await,
        "main.history_diagnostics" => history_diagnostics(cx).await,
        "main.retry_history_log" => retry_history_log(cx).await,
        "main.replay_with_edits" => replay_with_edits(cx).await,
        "main.replay_dead_letters" => replay_dead_letters(cx).await,
        "main.history_operations" => history_operations(cx).await,
        _ => return None,
    })
}

fn err(status: u16, message: &str) -> Resp {
    Resp::json(status, &json!({"error": message}))
}

/// `request.get_json(silent=True) or {}`; a truthy non-object body breaks the `.get` after it.
fn json_body(cx: &Ctx) -> Result<Map<String, Json>> {
    match cx.json_silent().filter(rbac::truthy) {
        None => Ok(Map::new()),
        Some(Json::Object(m)) => Ok(m),
        Some(_) => Err(Fail::Error(anyhow::anyhow!(
            "AttributeError: JSON body has no attribute 'get'"
        ))),
    }
}

/// Python `str()` of a JSON value.
fn py_str(v: &Json) -> String {
    match v {
        Json::String(s) => s.clone(),
        other => py_repr(other),
    }
}

fn py_repr(v: &Json) -> String {
    match v {
        Json::Null => "None".into(),
        Json::Bool(b) => if *b { "True" } else { "False" }.into(),
        Json::Number(n) => pyjson::number(n),
        Json::String(s) => pyrepr::repr_str(s),
        Json::Array(items) => format!(
            "[{}]",
            items.iter().map(py_repr).collect::<Vec<_>>().join(", ")
        ),
        Json::Object(m) => format!(
            "{{{}}}",
            m.iter()
                .map(|(k, v)| format!("{}: {}", pyrepr::repr_str(k), py_repr(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// `str.strip()`: Python's whitespace also covers the \x1c-\x1f separators.
fn py_strip(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
}

fn user_id(cx: &mut Ctx) -> String {
    match cx.session.get("user_id") {
        Some(Json::String(s)) => s.clone(),
        Some(other) => py_str(other),
        None => String::new(),
    }
}

/// GET /api/history/advanced.
async fn history_advanced(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let page = arg_int(cx, "page", 1).clamp(1, 10_000);
    let per_page = arg_int(cx, "per_page", 25).clamp(1, 100);
    let Ok(filter) = filter_logs(cx) else {
        return Ok(err(400, "Invalid history filters."));
    };
    let include_total = cx.arg("include_total").unwrap_or("true").to_lowercase() != "false";
    let where_sql = filter.where_sql();
    let total: Option<i64> = if include_total {
        let row = filter
            .bind(sqlx::query(&format!(
                "SELECT count(*) FROM webhook_log{where_sql}"
            )))
            .fetch_one(&cx.app.db)
            .await?;
        Some(sqlx::Row::get(&row, 0))
    } else {
        None
    };
    let sql = format!(
        "{LOG_SELECT}{where_sql} ORDER BY created_at DESC LIMIT {} OFFSET {}",
        per_page + 1,
        (page - 1) * per_page
    );
    let rows = db::all(&cx.app.db, filter.bind(sqlx::query(&sql))).await?;
    let pages = total.map(|t| (t + per_page - 1) / per_page);
    let items: Vec<Json> = rows
        .iter()
        .take(per_page as usize)
        .map(|r| Json::Object(log_to_dict(r)))
        .collect();
    let metadata = json!({
        "page": page,
        "per_page": per_page,
        "has_previous": page > 1,
        "has_next": rows.len() as i64 > per_page,
        "total": total,
        "pages": pages,
    });
    Ok(Resp::json(
        200,
        &json!({"items": items, "total": total, "page": page, "pages": pages, "pagination": metadata}),
    ))
}

/// GET, POST /api/history/saved-searches (own searches only).
async fn saved_history_searches(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let uid = user_id(cx);
    if cx.method == axum::http::Method::GET {
        let rows = db::all(&cx.app.db, sqlx::query("SELECT id, name, filters FROM saved_history_search WHERE user_id = $1 ORDER BY updated_at DESC").bind(&uid)).await?;
        let mut out = Vec::new();
        for r in &rows {
            out.push(json!({"id": r.s("id"), "name": r.s("name"), "filters": pyjson::loads(r.s("filters").unwrap_or(""))?}));
        }
        return Ok(Resp::json(200, &Json::Array(out)));
    }
    let body = json_body(cx)?;
    let name = py_strip(&py_str(body.get("name").unwrap_or(&json!("")))).to_string();
    let filters = body.get("filters").cloned().unwrap_or_else(|| json!({}));
    let name_len = name.chars().count();
    let keys_ok = filters
        .as_object()
        .is_some_and(|m| m.keys().all(|k| FILTER_KEYS.contains(&k.as_str())));
    if !(1..=100).contains(&name_len) || !keys_ok {
        return Ok(err(400, "Provide a name and supported filter values."));
    }
    let values = filters
        .as_object()
        .map(|m| m.values().collect::<Vec<_>>())
        .unwrap_or_default();
    if values.iter().any(|v| {
        !(v.is_string() || v.is_number() || v.is_boolean()) || py_str(v).chars().count() > 200
    }) {
        return Ok(err(400, "Invalid filter values."));
    }
    let id = new_id();
    sqlx::query("INSERT INTO saved_history_search (id, user_id, name, filters, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6)")
        .bind(&id)
        .bind(&uid)
        .bind(&name)
        .bind(pyjson::dumps(&filters, pyjson::DUMPS))
        .bind(now_naive())
        .bind(now_naive())
        .execute(&cx.app.db)
        .await?;
    Ok(Resp::json(
        201,
        &json!({"id": id, "name": name, "filters": filters}),
    ))
}

/// DELETE /api/history/saved-searches/<id>.
async fn delete_saved_history_search(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let uid = user_id(cx);
    let done = sqlx::query("DELETE FROM saved_history_search WHERE id = $1 AND user_id = $2")
        .bind(cx.view_arg("search_id"))
        .bind(&uid)
        .execute(&cx.app.db)
        .await?;
    if done.rows_affected() == 0 {
        return Err(Fail::Abort(404));
    }
    Ok(Resp::json(200, &json!({"status": "deleted"})))
}

/// `_timeline`.
fn timeline(log: &Rec) -> Vec<Json> {
    let received = if log.get("received_at").truthy() {
        "received_at"
    } else {
        "created_at"
    };
    [
        ("received", received),
        ("queued", "queued_at"),
        ("processing started", "processing_started_at"),
        ("ConnectWise started", "connectwise_started_at"),
        ("ConnectWise responded", "connectwise_responded_at"),
        ("completed", "completed_at"),
        ("retry exhausted", "retry_exhausted_at"),
    ]
    .into_iter()
    .filter(|(_, col)| log.get(col).truthy())
    .map(|(name, col)| json!({"event": name, "at": log.get(col).to_json()}))
    .collect()
}

/// `_error_chain`.
fn error_chain(log: &Rec) -> Json {
    let raw = log
        .s("error_chain")
        .filter(|s| !s.is_empty())
        .unwrap_or("[]");
    match pyjson::loads(raw) {
        Ok(v @ Json::Array(_)) => mask_secrets(&v),
        _ => json!([]),
    }
}

/// GET /api/history/<id>/diagnostics: metadata without payload or headers.
async fn history_diagnostics(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let log = get_log(cx, cx.view_arg("log_id")).await?;
    let mut metadata = log_to_dict(&log);
    metadata.shift_remove("payload");
    metadata.shift_remove("headers");
    let attempts = db::all(
        &cx.app.db,
        sqlx::query("SELECT * FROM webhook_retry_attempt WHERE log_id = $1").bind(log.id()),
    )
    .await?;
    let retry_attempts: Vec<Json> = attempts
        .iter()
        .map(|a| {
            let mut m = Map::new();
            for k in [
                "id",
                "log_id",
                "attempt_number",
                "scheduled_at",
                "started_at",
                "completed_at",
                "retry_interval_seconds",
                "status",
                "error_message",
            ] {
                m.insert(k.into(), a.get(k).to_json());
            }
            mask_secrets(&Json::Object(m))
        })
        .collect();
    Ok(Resp::json(
        200,
        &json!({
            "log": metadata,
            "timeline": timeline(&log),
            "error_chain": error_chain(&log),
            "retry_attempts": retry_attempts,
            "notice": "Payload and request headers are intentionally excluded from downloadable diagnostics.",
        }),
    ))
}

enum ReplayError {
    Inactive,
    TooLarge,
    Other(anyhow::Error),
}

impl<E: Into<anyhow::Error>> From<E> for ReplayError {
    fn from(e: E) -> Self {
        ReplayError::Other(e.into())
    }
}

/// `_queue_replay`: {"request_id", "log_id"} of the queued copy.
async fn queue_replay(
    cx: &mut Ctx,
    log: &Rec,
    payload: &Json,
    suffix: &str,
) -> std::result::Result<Map<String, Json>, ReplayError> {
    if !endpoint_accepts_replay(cx, log.s("config_id").unwrap_or(""))
        .await
        .map_err(|e| ReplayError::Other(anyhow::anyhow!("{e:?}")))?
    {
        return Err(ReplayError::Inactive);
    }
    if pyjson::dumps(payload, pyjson::COMPACT).len() > MAX_REPLAY_BYTES {
        return Err(ReplayError::TooLarge);
    }
    let original = log.str_or("request_id", "");
    let ms = Utc::now().timestamp_millis();
    let rid16: String = original.chars().take(16).collect();
    let request_id: String = format!("replay_{ms}_{}_{rid16}_{suffix}", token_hex4())
        .chars()
        .take(100)
        .collect();
    let correlation: String = log
        .s("correlation_id")
        .filter(|s| !s.is_empty())
        .unwrap_or(&original)
        .chars()
        .take(100)
        .collect();
    let (log_id, dispatched) = stage_replay(cx, log, &request_id, &correlation, payload).await?;
    if !dispatched {
        return Err(ReplayError::Other(anyhow::anyhow!(
            "Task broker unavailable; replay retained in durable outbox"
        )));
    }
    crate::auth::audit(
        cx,
        "history_replay",
        log.s("config_id"),
        &format!("Queued replay for log {}", log.id()),
    )
    .await
    .map_err(|e| ReplayError::Other(anyhow::anyhow!("{e:?}")))?;
    let mut m = Map::new();
    m.insert("request_id".into(), json!(request_id));
    m.insert("log_id".into(), json!(log_id));
    Ok(m)
}

/// The answers retry and edited replay share for `_queue_replay`.
async fn queued_response(
    cx: &mut Ctx,
    log: &Rec,
    payload: &Json,
    suffix: &str,
    failure: &str,
) -> Resp {
    match queue_replay(cx, log, payload, suffix).await {
        Ok(mut m) => {
            m.insert("status".into(), json!("queued"));
            Resp::json(202, &Json::Object(m))
        }
        Err(ReplayError::Inactive) => err(409, INACTIVE_REPLAY_MESSAGE),
        Err(ReplayError::TooLarge) => err(400, "Replay payload exceeds 256 KiB."),
        Err(ReplayError::Other(e)) => {
            tracing::error!("{suffix} replay failed: {e:?}");
            err(503, failure)
        }
    }
}

/// POST /api/history/<id>/retry.
async fn retry_history_log(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    if let Some(r) = missing_permission(cx).await? {
        return Ok(r);
    }
    let log = get_log(cx, cx.view_arg("log_id")).await?;
    if !["failed", "dlq", "retrying"].contains(&log.s("status").unwrap_or("")) {
        return Ok(err(
            409,
            "Only failed or dead-lettered logs can be retried.",
        ));
    }
    let pending: Option<i32> = sqlx::query_scalar("SELECT 1 FROM webhook_log WHERE replay_of_log_id = $1 AND status IN ('queued', 'retrying') LIMIT 1")
        .bind(log.id())
        .fetch_optional(&cx.app.db)
        .await?;
    if pending.is_some() {
        return Ok(err(409, "A replay is already queued for this log."));
    }
    let Ok(payload) = pyjson::loads(log.s("payload").unwrap_or("")) else {
        return Ok(err(409, "Stored payload is not valid JSON."));
    };
    Ok(queued_response(cx, &log, &payload, "retry", "Unable to queue retry.").await)
}

/// POST /api/history/<id>/replay-edits.
async fn replay_with_edits(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    if let Some(r) = missing_permission(cx).await? {
        return Ok(r);
    }
    let log = get_log(cx, cx.view_arg("log_id")).await?;
    let body = json_body(cx)?;
    let payload = body.get("payload").cloned().unwrap_or(Json::Null);
    if !(payload.is_object() || payload.is_array()) {
        return Ok(err(400, "payload must be a JSON object or array."));
    }
    Ok(queued_response(cx, &log, &payload, "edited", "Unable to queue replay.").await)
}

/// POST /api/history/dlq/replay.
async fn replay_dead_letters(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    if let Some(r) = missing_permission(cx).await? {
        return Ok(r);
    }
    let body = json_body(cx)?;
    let ids: Option<Vec<String>> = match body.get("ids").cloned().unwrap_or_else(|| json!([])) {
        Json::Array(items) if (1..=50).contains(&items.len()) => items
            .into_iter()
            .map(|i| i.as_str().map(str::to_string))
            .collect(),
        _ => None,
    };
    let Some(ids) = ids else {
        return Ok(err(400, "Provide between 1 and 50 dead-letter IDs."));
    };
    let logs = db::all(
        &cx.app.db,
        sqlx::query(&format!(
            "{LOG_SELECT} WHERE id = ANY($1) AND status = 'dlq'"
        ))
        .bind(&ids),
    )
    .await?;
    let found: std::collections::BTreeSet<String> = logs.iter().map(Rec::id).collect();
    let missing: std::collections::BTreeSet<&String> =
        ids.iter().filter(|i| !found.contains(*i)).collect();
    let mut errors: Vec<Json> = missing.into_iter().map(|i| json!(i)).collect();
    let mut queued = Vec::new();
    for log in &logs {
        let Ok(payload) = pyjson::loads(log.s("payload").unwrap_or("")) else {
            errors.push(json!(log.id()));
            continue;
        };
        match queue_replay(cx, log, &payload, "dlq").await {
            Ok(m) => queued.push(Json::Object(m)),
            Err(ReplayError::Inactive | ReplayError::TooLarge) => errors.push(json!(log.id())),
            Err(ReplayError::Other(e)) => return Err(Fail::Error(e)),
        }
    }
    let status = if queued.is_empty() { 409 } else { 202 };
    Ok(Resp::json(
        status,
        &json!({"queued": queued, "errors": errors}),
    ))
}

/// GET /api/history/operations.
async fn history_operations(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let now = Utc::now();
    let retry_exhausted: i64 = sqlx::query_scalar("SELECT count(*) FROM webhook_log WHERE retry_exhausted_at IS NOT NULL AND retry_exhausted_at >= $1")
        .bind(now - Duration::days(7))
        .fetch_one(&cx.app.db)
        .await?;
    let dlq: i64 = sqlx::query_scalar("SELECT count(*) FROM webhook_log WHERE status = 'dlq'")
        .fetch_one(&cx.app.db)
        .await?;
    let configs = db::all(&cx.app.db, sqlx::query("SELECT id, name, rate_limit_per_minute FROM webhook_config WHERE is_draft IS false ORDER BY name")).await?;
    // Python reads epoch-minute buckets here although ingest writes %Y%m%d%H%M ones; kept as is.
    let bucket = now.timestamp().div_euclid(60);
    let mut r = cx.app.redis.clone();
    let mut endpoint_limits = Vec::new();
    for c in &configs {
        let raw: redis::RedisResult<Option<String>> = r
            .get(format!("hookwise:rate-limit:{}:{bucket}", c.id()))
            .await;
        let current = match raw {
            Ok(Some(s)) if !s.is_empty() => crate::pyint::parse_int(&s).unwrap_or(0) as i64,
            _ => 0,
        };
        let limit = c
            .i("rate_limit_per_minute")
            .filter(|l| *l != 0)
            .unwrap_or(60);
        let utilization = crate::templates::py_round(current as f64 / limit as f64 * 100.0, 1);
        endpoint_limits.push(json!({
            "id": c.id(),
            "name": c.s("name"),
            "rate_limit_per_minute": limit,
            "current_minute": current,
            "utilization_percent": crate::user_sessions::float_json(utilization),
        }));
    }
    let keys: Vec<String> = ["limit", "remaining", "reset"]
        .iter()
        .map(|n| format!("hookwise:cw:quota:{n}"))
        .collect();
    let values: redis::RedisResult<Vec<Option<String>>> = r.mget(&keys).await;
    let quota = match values {
        Ok(v) if v.iter().any(Option::is_some) => {
            json!({"limit": v[0], "remaining": v[1], "reset": v[2]})
        }
        _ => Json::Null,
    };
    Ok(Resp::json(
        200,
        &json!({
            "retry_exhausted_last_7d": retry_exhausted,
            "dead_letter_queue": dlq,
            "endpoint_rate_limits": endpoint_limits,
            "quota_available": !quota.is_null(),
            "connectwise_quota": quota,
        }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_str_of_json() {
        assert_eq!(py_str(&json!(42)), "42");
        assert_eq!(py_str(&json!(true)), "True");
        assert_eq!(py_str(&json!(null)), "None");
        assert_eq!(py_str(&json!(["a", {"b": 1.0}])), "['a', {'b': 1.0}]");
        assert_eq!(py_strip("\u{1f} x \n"), "x");
    }
}
