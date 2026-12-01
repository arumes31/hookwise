//! `log_to_web`: live activity events. Every process publishes the event to the Redis channel
//! `hookwise:live`; the web process forwards it to the Socket.IO rooms (`live` without the
//! payload, `live:payloads` with it), as utils.log_to_web emitted through the message queue.

use redis::AsyncCommands;
use serde_json::{Value as Json, json};

pub const CHANNEL: &str = "hookwise:live";

/// `mask_secrets`: replace values under sensitive keys with "***", recursively.
pub fn mask_secrets(v: &Json) -> Json {
    const PARTS: [&str; 7] = [
        "password",
        "secret",
        "token",
        "key",
        "auth",
        "authorization",
        "bearer",
    ];
    match v {
        Json::Array(items) => Json::Array(items.iter().map(mask_secrets).collect()),
        Json::Object(m) => Json::Object(
            m.iter()
                .map(|(k, val)| {
                    let lower = k.to_lowercase();
                    let masked = if PARTS.iter().any(|p| lower.contains(p)) {
                        Json::String("***".into())
                    } else if val.is_object() || val.is_array() {
                        mask_secrets(val)
                    } else {
                        val.clone()
                    };
                    (k.clone(), masked)
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

/// `log_to_web(message, level, config_name, data, ticket_id)`; `data` is a dict or a JSON string.
pub async fn log_to_web(
    redis: &redis::aio::ConnectionManager,
    message: &str,
    level: &str,
    config_name: &str,
    data: Option<&Json>,
    ticket_id: Option<i64>,
) {
    let payload = match data {
        None => Json::Null,
        Some(Json::String(s)) => match crate::pyjson::loads(s) {
            Ok(v) => mask_secrets(&v),
            Err(_) => json!({"raw": "[Redacted] Data could not be parsed safely."}),
        },
        Some(v) if crate::pyjson::truthy(v) => mask_secrets(v),
        Some(_) => Json::Null,
    };
    let event = json!({
        "timestamp": crate::user_sessions::now_iso(),
        "message": message,
        "level": level,
        "config_name": config_name,
        "payload": payload,
        "ticket_id": ticket_id,
    });
    let mut r = redis.clone();
    if let Err(e) = r
        .publish::<_, _, ()>(
            CHANNEL,
            crate::pyjson::dumps(&event, crate::pyjson::COMPACT),
        )
        .await
    {
        tracing::debug!("live event not published: {e}");
    }
}
