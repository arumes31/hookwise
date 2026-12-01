//! Webhook ingestion: POST /w/<config_id> (webhook.py), with its rate limits, Bearer/HMAC/IP
//! checks, sampled rejection logging and the transactional outbox.

use chrono::Utc;
use hmac::{Hmac, Mac};
use redis::AsyncCommands;
use serde_json::{Map, Value as Json, json};
use sha2::{Digest, Sha256};

use crate::db::{self, Rec};
use crate::forwarding::mask_secrets;
use crate::limiter::{self, Limit};
use crate::models::{new_id, now_naive};
use crate::web::{Ctx, Resp, Result};
use crate::{metrics, pyjson};

const REJECTION_PREVIEW_CHARS: usize = 512;
const HMAC_MAX_SKEW_SECONDS: i64 = 300;
const HMAC_NONCE_TTL_SECONDS: u64 = 2 * HMAC_MAX_SKEW_SECONDS as u64 + 60;

pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Option<Result<Resp>> {
    match endpoint {
        "main.dynamic_webhook" => Some(dynamic_webhook(cx).await),
        _ => None,
    }
}

/// Python `str.title()` for header names.
pub fn title_case(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_cased = false;
    for c in s.chars() {
        if c.is_alphabetic() {
            if prev_cased {
                out.extend(c.to_lowercase());
            } else {
                out.extend(c.to_uppercase());
            }
            prev_cased = true;
        } else {
            out.push(c);
            prev_cased = false;
        }
    }
    out
}

/// `dict(request.headers)` as werkzeug derives it from gunicorn's WSGI environ: names
/// title-cased, first-seen order, repeated headers joined with "," (Content-Type and
/// Content-Length: last one wins), names with underscores dropped by gunicorn.
pub fn request_headers(cx: &Ctx) -> Map<String, Json> {
    let mut out: Map<String, Json> = Map::new();
    for name in cx.headers.keys() {
        let lower = name.as_str();
        if lower.contains('_') {
            continue;
        }
        let values: Vec<String> = cx
            .headers
            .get_all(name)
            .iter()
            .map(|v| String::from_utf8_lossy(v.as_bytes()).into_owned())
            .collect();
        let value = if lower == "content-type" || lower == "content-length" {
            let Some(v) = values.last().cloned() else {
                continue;
            };
            if v.is_empty() {
                continue;
            }
            v
        } else {
            values.join(",")
        };
        out.insert(title_case(lower), Json::String(value));
    }
    out
}

/// `limits.parse` for the forms the app's settings use: "N per unit", "N/unit", "N per M units".
pub fn parse_limit(s: &str) -> Option<Limit> {
    let s = s.trim().to_lowercase();
    let (amount, rest) = if let Some((a, r)) = s.split_once(" per ") {
        (a.trim(), r.trim())
    } else {
        s.split_once('/').map(|(a, r)| (a.trim(), r.trim()))?
    };
    let amount: u64 = amount.parse().ok()?;
    let (multiples, unit) = match rest.split_once(' ') {
        Some((m, u)) => (m.parse().ok()?, u.trim()),
        None => (1, rest),
    };
    let unit = unit.trim_end_matches('s');
    let granularity: &'static str = match unit {
        "second" => "second",
        "minute" => "minute",
        "hour" => "hour",
        "day" => "day",
        "month" => "month",
        "year" => "year",
        _ => return None,
    };
    Some(Limit {
        amount,
        multiples,
        granularity,
    })
}

fn rejection_limit() -> Limit {
    let raw = std::env::var("WEBHOOK_REJECTION_LIMIT").unwrap_or_default();
    let raw = if raw.trim().is_empty() {
        "30 per minute".to_string()
    } else {
        raw.trim().to_string()
    };
    parse_limit(&raw).unwrap_or(Limit::per(30, "minute"))
}

/// The decorated limits flask-limiter applies before the view; deducted after it by status.
pub async fn check_limits(cx: &mut Ctx) -> Result<bool> {
    let config_id = cx.view_arg("config_id").to_string();
    let configured: Option<i32> = if config_id.is_empty() {
        None
    } else {
        sqlx::query_scalar("SELECT rate_limit_per_minute FROM webhook_config WHERE id = $1")
            .bind(&config_id)
            .fetch_optional(&cx.app.db)
            .await?
    };
    let per_minute = i64::from(configured.unwrap_or(60)).clamp(1, 10000) as u64;
    let endpoint_key = if config_id.is_empty() {
        "unknown-endpoint".to_string()
    } else {
        config_id
    };
    let rejection = (
        rejection_limit(),
        vec![
            cx.remote_addr.clone(),
            "main.dynamic_webhook:webhook-rejections".to_string(),
        ],
        true,
    );
    let budget = (
        Limit::per(per_minute, "minute"),
        vec![endpoint_key, "main.dynamic_webhook".to_string()],
        false,
    );
    let mut ok = true;
    for (limit, parts, _) in [&rejection, &budget] {
        let p: Vec<&str> = parts.iter().map(String::as_str).collect();
        ok &= limiter::test(cx, *limit, &p).await;
    }
    cx.deductions = vec![rejection, budget];
    Ok(ok)
}

/// flask-limiter's conditional deductions, after the response exists.
pub async fn deduct(cx: &Ctx, status: u16) {
    let rejected = matches!(status, 401 | 403);
    for (limit, parts, on_rejection) in &cx.deductions {
        if *on_rejection == rejected {
            let p: Vec<&str> = parts.iter().map(String::as_str).collect();
            limiter::hit(cx, *limit, &p).await;
        }
    }
}

fn err(status: u16, message: &str) -> Resp {
    Resp::json(status, &json!({"status": "error", "message": message}))
}

async fn record_rate_limit_usage(cx: &Ctx, config_id: &str) {
    let bucket = Utc::now().format("%Y%m%d%H%M").to_string();
    let key = format!("hookwise:rate-limit:{config_id}:{bucket}");
    let mut r = cx.app.redis.clone();
    if let Ok(1) = r.incr::<_, _, i64>(&key, 1).await {
        let _ = r.expire::<_, ()>(&key, 120).await;
    }
}

fn correlation_id(cx: &Ctx, request_id: &str) -> String {
    cx.header("x-correlation-id")
        .unwrap_or(request_id)
        .chars()
        .take(100)
        .collect()
}

fn rejected_body_summary(cx: &Ctx) -> String {
    let mut summary = Map::new();
    summary.insert(
        "rejected_body_sha256".into(),
        json!(hex::encode(Sha256::digest(&cx.body))),
    );
    summary.insert("rejected_body_bytes".into(), json!(cx.body.len()));
    if let Some(data) = cx.json_silent() {
        let preview = pyjson::dumps(&mask_secrets(&data), pyjson::DUMPS);
        let chars: Vec<char> = preview.chars().collect();
        summary.insert(
            "preview".into(),
            json!(
                chars
                    .iter()
                    .take(REJECTION_PREVIEW_CHARS)
                    .collect::<String>()
            ),
        );
        summary.insert(
            "preview_truncated".into(),
            json!(chars.len() > REJECTION_PREVIEW_CHARS),
        );
    }
    pyjson::dumps(&Json::Object(summary), pyjson::DUMPS)
}

fn stored_headers(cx: &Ctx) -> Map<String, Json> {
    let mut h = request_headers(cx);
    h.shift_remove("Authorization");
    h.shift_remove("Cookie");
    h
}

async fn log_rejection(cx: &Ctx, config_id: &str, request_id: &str, error: &str) {
    if !limiter::hit(
        cx,
        Limit::per(10, "minute"),
        &["webhook-rejection-log", config_id],
    )
    .await
    {
        return;
    }
    let headers = pyjson::dumps(
        &mask_secrets(&Json::Object(stored_headers(cx))),
        pyjson::DUMPS,
    );
    let now = now_naive();
    let res = sqlx::query(
        "INSERT INTO webhook_log (id, config_id, request_id, payload, headers, source_ip, status, error_message, processing_time, \
         correlation_id, received_at, queued_at, completed_at, error_type, retry_count, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, 'failed', $7, 0.0, $8, $9, $9, $9, 'request_rejected', 0, $9)",
    )
    .bind(new_id())
    .bind(config_id)
    .bind(request_id)
    .bind(rejected_body_summary(cx))
    .bind(headers)
    .bind(&cx.remote_addr)
    .bind(error)
    .bind(correlation_id(cx, request_id))
    .bind(now)
    .execute(&cx.app.db)
    .await;
    if let Err(e) = res {
        tracing::error!("Failed to log webhook rejection: {e}");
    }
}

/// `_validate_request_auth`: (ok, message, status).
async fn validate_auth(cx: &Ctx, config: &Rec) -> (bool, String, u16) {
    let fail = |m: &str, s: u16| (false, m.to_string(), s);
    if config.b("bearer_auth_enabled") {
        let Some(header) = cx
            .header("authorization")
            .filter(|h| h.starts_with("Bearer "))
        else {
            return fail("Missing Bearer Token", 401);
        };
        // Python: auth_header.split(" ")[1]
        let token = header.split(' ').nth(1).unwrap_or("");
        let expected = match crate::crypto::decrypt_string(config.s("bearer_token").unwrap_or("")) {
            Ok(t) => t,
            Err(_) => return fail("Endpoint authentication secret unavailable", 503),
        };
        if !crate::crypto::constant_eq(token.as_bytes(), expected.as_bytes()) {
            return fail("Invalid Bearer Token", 401);
        }
    }
    if let Some(secret_enc) = config.s("hmac_secret").filter(|s| !s.is_empty()) {
        let (Some(signature), Some(timestamp), Some(nonce)) = (
            cx.header("x-hookwise-signature").filter(|s| !s.is_empty()),
            cx.header("x-hookwise-timestamp").filter(|s| !s.is_empty()),
            cx.header("x-hookwise-nonce").filter(|s| !s.is_empty()),
        ) else {
            return fail("Missing HMAC signature, timestamp, or nonce", 401);
        };
        let Some(signed_at) = crate::pyint::parse_int(timestamp) else {
            return fail("Invalid HMAC timestamp", 401);
        };
        if (Utc::now().timestamp() as i128 - signed_at).abs() > i128::from(HMAC_MAX_SKEW_SECONDS) {
            return fail("Expired HMAC timestamp", 401);
        }
        let stripped: String = nonce.replace(['-', '_'], "");
        let n = nonce.chars().count();
        if !(16..=128).contains(&n)
            || stripped.is_empty()
            || !stripped.chars().all(char::is_alphanumeric)
        {
            return fail("Invalid HMAC nonce", 401);
        }
        let secret = match crate::crypto::decrypt_string(secret_enc) {
            Ok(s) => s,
            Err(_) => return fail("Endpoint authentication secret unavailable", 503),
        };
        let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).expect("any key length");
        mac.update(timestamp.as_bytes());
        mac.update(b".");
        mac.update(nonce.as_bytes());
        mac.update(b".");
        mac.update(&cx.body);
        let computed = hex::encode(mac.finalize().into_bytes());
        if !crate::crypto::constant_eq(computed.as_bytes(), signature.as_bytes()) {
            return fail("Invalid HMAC Signature", 401);
        }
        let key = format!("hookwise:hmac-nonce:{}:{nonce}", config.id());
        let mut r = cx.app.redis.clone();
        let set: redis::RedisResult<Option<String>> = redis::cmd("SET")
            .arg(&key)
            .arg("1")
            .arg("NX")
            .arg("EX")
            .arg(HMAC_NONCE_TTL_SECONDS)
            .query_async(&mut r)
            .await;
        match set {
            Ok(Some(_)) => {}
            Ok(None) => return fail("Replayed HMAC request", 409),
            Err(_) => return fail("HMAC replay protection unavailable", 503),
        }
    }
    if !config.b("bearer_auth_enabled")
        && !config.s("hmac_secret").is_some_and(|s| !s.is_empty())
        && !config.b("allow_unauthenticated")
    {
        return fail("Endpoint has no approved authentication mode", 403);
    }
    (true, String::new(), 200)
}

fn validate_ip(cx: &Ctx, config: &Rec) -> (bool, String, u16) {
    let Some(trusted) = config.s("trusted_ips").filter(|s| !s.is_empty()) else {
        return (true, String::new(), 200);
    };
    let ip = cx.remote_addr.parse::<std::net::IpAddr>().ok();
    let ok = ip.is_some_and(|a| {
        trusted
            .split(',')
            .map(str::trim)
            .any(|range| crate::netutil::ip_in_network(a, range).unwrap_or(false))
    });
    if ok {
        (true, String::new(), 200)
    } else {
        (false, format!("IP {} not allowed", cx.remote_addr), 403)
    }
}

/// werkzeug `request.is_json`.
fn is_json(cx: &Ctx) -> bool {
    let ct = cx.header("content-type").unwrap_or("").to_ascii_lowercase();
    let mime = ct.split(';').next().unwrap_or("").trim().to_string();
    mime == "application/json" || (mime.starts_with("application/") && mime.ends_with("+json"))
}

pub async fn dynamic_webhook(cx: &mut Ctx) -> Result<Resp> {
    let request_id = cx.request_id.clone().unwrap_or_default();
    let config_id = cx.view_arg("config_id").to_string();
    let Some(config) = db::one(
        &cx.app.db,
        sqlx::query("SELECT * FROM webhook_config WHERE id = $1").bind(&config_id),
    )
    .await?
    else {
        return Ok(err(404, "Endpoint not found"));
    };
    let name = config.str_or("name", "");
    if !config.b("is_enabled") {
        metrics::log_webhook_received(&cx.app.redis, "disabled", &name).await;
        log_rejection(cx, &config_id, &request_id, "Endpoint is disabled").await;
        return Ok(err(403, "Endpoint is disabled"));
    }
    record_rate_limit_usage(cx, &config_id).await;
    let (ok, message, status) = validate_auth(cx, &config).await;
    if !ok {
        if status == 401 {
            metrics::log_webhook_received(&cx.app.redis, "unauthorized", &name).await;
        }
        log_rejection(cx, &config_id, &request_id, &message).await;
        return Ok(err(status, &message));
    }
    let (ok, message, status) = validate_ip(cx, &config);
    if !ok {
        metrics::log_webhook_received(&cx.app.redis, "forbidden", &name).await;
        log_rejection(cx, &config_id, &request_id, &message).await;
        return Ok(err(status, &message));
    }
    if !is_json(cx) {
        return Ok(err(415, "Content-Type must be application/json"));
    }
    let Some(data) = cx.json_silent() else {
        metrics::log_webhook_received(&cx.app.redis, "bad_request", &name).await;
        log_rejection(
            cx,
            &config_id,
            &request_id,
            "Malformed or missing JSON payload",
        )
        .await;
        return Ok(Resp::json(
            400,
            &json!({"status": "error", "message": "Malformed JSON payload", "request_id": request_id}),
        ));
    };
    if !data.is_object() {
        return Ok(Resp::json(
            400,
            &json!({"status": "error", "message": "JSON payload must be an object", "request_id": request_id}),
        ));
    }
    let headers = Json::Object(stored_headers(cx));
    let log_id = new_id();
    let now = now_naive();
    let mut tx = cx.app.db.begin().await?;
    sqlx::query(
        "INSERT INTO webhook_log (id, config_id, request_id, correlation_id, payload, headers, source_ip, status, received_at, queued_at, retry_count, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'pending_enqueue', $8, $8, 0, $9)",
    )
    .bind(&log_id)
    .bind(&config_id)
    .bind(&request_id)
    .bind(correlation_id(cx, &request_id))
    .bind(pyjson::dumps(&data, pyjson::DUMPS))
    .bind(pyjson::dumps(&mask_secrets(&headers), pyjson::DUMPS))
    .bind(&cx.remote_addr)
    .bind(now)
    .bind(now_naive())
    .execute(&mut *tx)
    .await?;
    let staged = crate::outbox::stage_delivery(
        &mut tx,
        &log_id,
        &config_id,
        &request_id,
        &data,
        Some(&cx.remote_addr),
        Some(&headers),
    )
    .await?;
    tx.commit().await?;
    if let Some(outbox_id) = staged.outbox_id
        && !crate::outbox::dispatch_outbox(&cx.app, &outbox_id).await?
    {
        return Ok(Resp::json(
            503,
            &json!({"status": "enqueue_failed", "message": "Task broker unavailable; delivery retained for retry", "request_id": request_id}),
        ));
    }
    metrics::log_webhook_received(&cx.app.redis, "queued", &name).await;
    crate::live::log_to_web(
        &cx.app.redis,
        &format!("Webhook received and queued (ID: {request_id})"),
        "info",
        &name,
        Some(&data),
        None,
    )
    .await;
    Ok(Resp::json(
        202,
        &json!({"status": "queued", "message": "Webhook received", "request_id": request_id}),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_and_limits() {
        assert_eq!(title_case("x-csrftoken"), "X-Csrftoken");
        assert_eq!(title_case("x-b3-traceid"), "X-B3-Traceid");
        assert_eq!(title_case("content-type"), "Content-Type");
        let l = parse_limit("30 per minute").unwrap();
        assert_eq!((l.amount, l.multiples, l.granularity), (30, 1, "minute"));
        let l = parse_limit("100/hour").unwrap();
        assert_eq!((l.amount, l.granularity), (100, "hour"));
        let l = parse_limit("5 per 2 minutes").unwrap();
        assert_eq!((l.amount, l.multiples, l.granularity), (5, 2, "minute"));
    }
}
