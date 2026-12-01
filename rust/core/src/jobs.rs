//! The background job queue that replaces Celery (ADR-003): JSON jobs in the Redis list
//! `hookwise:jobs` (LPUSH; the worker BLMOVEs from the right into its processing list), delayed jobs in the sorted set
//! `hookwise:jobs:scheduled` (score = due time), results in `hookwise:job-result:<id>`.
//! Task names stay Celery's (`hookwise.process_webhook`, ...).

use redis::AsyncCommands;
use serde_json::{Map, Value as Json, json};

pub const QUEUE: &str = "hookwise:jobs";
pub const SCHEDULED: &str = "hookwise:jobs:scheduled";
const RESULT_PREFIX: &str = "hookwise:job-result:";
/// Celery's default `result_expires`: one day.
const RESULT_TTL: u64 = 86400;

pub fn job(task: &str, args: Vec<Json>, kwargs: Map<String, Json>) -> Json {
    json!({"id": uuid::Uuid::new_v4().to_string(), "task": task, "args": args, "kwargs": kwargs, "retries": 0})
}

/// `task.delay(*args, **kwargs)`: returns the job id (Celery's task id).
pub async fn enqueue(
    redis: &redis::aio::ConnectionManager,
    task: &str,
    args: Vec<Json>,
    kwargs: Map<String, Json>,
) -> redis::RedisResult<String> {
    let j = job(task, args, kwargs);
    push(redis, &j).await?;
    Ok(j["id"].as_str().unwrap_or_default().to_string())
}

pub async fn push(redis: &redis::aio::ConnectionManager, j: &Json) -> redis::RedisResult<()> {
    let mut r = redis.clone();
    r.lpush::<_, _, ()>(QUEUE, crate::pyjson::dumps(j, crate::pyjson::COMPACT))
        .await
}

/// `apply_async(countdown=...)`: due after `delay_secs`.
pub async fn schedule(
    redis: &redis::aio::ConnectionManager,
    j: &Json,
    delay_secs: f64,
) -> redis::RedisResult<()> {
    let due = now_f64() + delay_secs.max(0.0);
    let mut r = redis.clone();
    r.zadd::<_, _, _, ()>(
        SCHEDULED,
        crate::pyjson::dumps(j, crate::pyjson::COMPACT),
        due,
    )
    .await
}

pub fn now_f64() -> f64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64()
}

/// Celery `AsyncResult(id)`: (state, result). Unknown ids are PENDING, as in Celery.
pub async fn result(redis: &redis::aio::ConnectionManager, id: &str) -> (String, Json) {
    let mut r = redis.clone();
    let raw: Option<String> = r.get(format!("{RESULT_PREFIX}{id}")).await.unwrap_or(None);
    match raw.and_then(|s| serde_json::from_str::<Json>(&s).ok()) {
        Some(v) => (
            v["status"].as_str().unwrap_or("PENDING").to_string(),
            v.get("result").cloned().unwrap_or(Json::Null),
        ),
        None => ("PENDING".into(), Json::Null),
    }
}

pub async fn set_result(
    redis: &redis::aio::ConnectionManager,
    id: &str,
    state: &str,
    value: &Json,
) -> redis::RedisResult<()> {
    let mut r = redis.clone();
    r.set_ex::<_, _, ()>(
        format!("{RESULT_PREFIX}{id}"),
        crate::pyjson::dumps(
            &json!({"status": state, "result": value}),
            crate::pyjson::COMPACT,
        ),
        RESULT_TTL,
    )
    .await
}
