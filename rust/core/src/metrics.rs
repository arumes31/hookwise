//! Cross-process counters in Redis (metrics.py RedisMetricRegistry), same keys:
//! `hookwise:metrics:counter:<name>:<json.dumps(labels, sort_keys=True)>`.

use redis::AsyncCommands;
use serde_json::{Map, Value as Json};

pub const PREFIX: &str = "hookwise:metrics";

pub fn key(name: &str, labels: &[(&str, &str)]) -> String {
    let mut m = Map::new();
    for (k, v) in labels {
        m.insert((*k).to_string(), Json::String((*v).to_string()));
    }
    let opts = crate::pyjson::Opts {
        sort_keys: true,
        ..crate::pyjson::DUMPS
    };
    format!(
        "{PREFIX}:counter:{name}:{}",
        crate::pyjson::dumps(&Json::Object(m), opts)
    )
}

pub async fn incr_counter(
    redis: &redis::aio::ConnectionManager,
    name: &str,
    labels: &[(&str, &str)],
) {
    let mut r = redis.clone();
    if let Err(e) = r.incr::<_, _, ()>(key(name, labels), 1).await {
        tracing::error!("Failed to increment metric {name} in Redis: {e}");
    }
}

pub async fn log_webhook_received(
    redis: &redis::aio::ConnectionManager,
    status: &str,
    config_name: &str,
) {
    incr_counter(
        redis,
        "hookwise_webhooks_received_total",
        &[("status", status), ("config_name", config_name)],
    )
    .await;
}

pub async fn log_webhook_processed(
    redis: &redis::aio::ConnectionManager,
    config_id: &str,
    status: &str,
) {
    incr_counter(
        redis,
        "hookwise_webhooks_total",
        &[("config_id", config_id), ("status", status)],
    )
    .await;
}

pub async fn log_psa_task(redis: &redis::aio::ConnectionManager, task_type: &str, result: &str) {
    incr_counter(
        redis,
        "hookwise_psa_tasks_total",
        &[("type", task_type), ("result", result)],
    )
    .await;
}
