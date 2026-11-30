//! /health and /readyz (api.py): liveness and readiness probes, never rate limited.

use redis::AsyncCommands;
use serde_json::json;

use crate::web::{Ctx, Resp, Result};

async fn db_ok(cx: &Ctx) -> bool {
    sqlx::query("SELECT 1").execute(&cx.app.db).await.is_ok()
}

async fn redis_ok(cx: &Ctx) -> bool {
    let mut r = cx.app.redis.clone();
    r.ping::<String>().await.is_ok()
}

/// `time.time()` as a Python float.
pub fn time_time() -> serde_json::Value {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs_f64();
    serde_json::Value::Number(serde_json::Number::from_string_unchecked(
        crate::pyjson::float_repr(secs),
    ))
}

pub async fn health(cx: &mut Ctx) -> Result<Resp> {
    if !db_ok(cx).await {
        tracing::error!("Database health check failed");
        return Ok(Resp::json(
            503,
            &json!({"status": "error", "message": "Database error"}),
        ));
    }
    if !redis_ok(cx).await {
        return Ok(Resp::json(
            503,
            &json!({"status": "error", "message": "Service unreachable"}),
        ));
    }
    Ok(Resp::json(
        200,
        &json!({"status": "ok", "timestamp": time_time()}),
    ))
}

pub async fn readyz(cx: &mut Ctx) -> Result<Resp> {
    if !db_ok(cx).await {
        tracing::error!("Database readiness check failed");
        return Ok(Resp::json(
            503,
            &json!({"status": "not ready", "reason": "Database error"}),
        ));
    }
    if !redis_ok(cx).await {
        tracing::error!("Redis readiness check failed");
        return Ok(Resp::json(
            503,
            &json!({"status": "not ready", "reason": "Redis error"}),
        ));
    }
    Ok(Resp::json(200, &json!({"status": "ready"})))
}
