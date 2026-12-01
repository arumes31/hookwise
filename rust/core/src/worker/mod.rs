//! The worker and beat that replace Celery (tasks.py, ADR-003): the worker BRPOPs
//! `jobs::QUEUE`, promotes due jobs from `jobs::SCHEDULED`, runs each task by its Celery name
//! and keeps `hookwise:worker:heartbeat` fresh; beat enqueues the periodic tasks on the Celery
//! schedule intervals.

pub mod orm;
pub mod periodic;
pub mod tasks;

use std::sync::Arc;
use std::time::Duration;

use redis::AsyncCommands;
use serde_json::{Map, Value as Json, json};

use crate::app::App;
use crate::cw::CwError;
use crate::jobs;

pub const HEARTBEAT_KEY: &str = "hookwise:worker:heartbeat";
const HEARTBEAT_TTL: u64 = 30;
const HEARTBEAT_EVERY: Duration = Duration::from_secs(10);

/// A Python exception as the task code sees it: class name, `str(e)` and the attributes the
/// retry policy reads.
#[derive(Debug, Clone)]
pub struct TaskErr {
    pub type_name: String,
    pub message: String,
    pub retryable: Option<bool>,
    pub retry_after_seconds: Option<f64>,
}

impl TaskErr {
    pub fn new(type_name: &str, message: impl Into<String>) -> TaskErr {
        TaskErr {
            type_name: type_name.into(),
            message: message.into(),
            retryable: None,
            retry_after_seconds: None,
        }
    }
    pub fn is_connectwise(&self) -> bool {
        matches!(
            self.type_name.as_str(),
            "ConnectWiseError"
                | "TicketNotFoundError"
                | "TicketRequestError"
                | "TicketCreationRejected"
                | "TicketCreationOutcomeUnknown"
                | "ConfigurationRequestError"
        )
    }
}

impl std::fmt::Display for TaskErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<CwError> for TaskErr {
    fn from(e: CwError) -> TaskErr {
        TaskErr {
            type_name: e.type_name.into(),
            message: e.message,
            retryable: e.retryable,
            retry_after_seconds: e.retry_after_seconds,
        }
    }
}

impl From<sqlx::Error> for TaskErr {
    fn from(e: sqlx::Error) -> TaskErr {
        let name = match e.as_database_error().map(|d| d.kind()) {
            Some(
                sqlx::error::ErrorKind::UniqueViolation
                | sqlx::error::ErrorKind::ForeignKeyViolation
                | sqlx::error::ErrorKind::NotNullViolation
                | sqlx::error::ErrorKind::CheckViolation,
            ) => "IntegrityError",
            Some(_) => "DataError",
            None => "OperationalError",
        };
        TaskErr::new(name, e.to_string())
    }
}

impl From<anyhow::Error> for TaskErr {
    fn from(e: anyhow::Error) -> TaskErr {
        match e.downcast::<sqlx::Error>() {
            Ok(s) => s.into(),
            Err(e) => TaskErr::new("Exception", format!("{e:#}")),
        }
    }
}

impl From<redis::RedisError> for TaskErr {
    fn from(e: redis::RedisError) -> TaskErr {
        TaskErr::new("ConnectionError", e.to_string())
    }
}

/// How one task run ended.
pub enum Outcome {
    /// The task returned (its JSON result).
    Done(Json),
    /// `self.retry(countdown=...)`: run again after the countdown with `retries + 1`.
    Retry(f64),
    /// The task raised.
    Failed(TaskErr),
}

/// Tasks whose result the web side polls (`AsyncResult`).
const RESULT_TASKS: [&str; 2] = ["hookwise.run_llm_rca", "hookwise.run_llm_test"];

fn arg(args: &[Json], kwargs: &Map<String, Json>, i: usize, name: &str) -> Json {
    args.get(i)
        .cloned()
        .or_else(|| kwargs.get(name).cloned())
        .unwrap_or(Json::Null)
}

fn opt_str(v: Json) -> Option<String> {
    match v {
        Json::Null => None,
        Json::String(s) => Some(s),
        other => Some(crate::jsonpath::py_str(&other)),
    }
}

/// Run one task by its Celery name.
pub async fn run_task(
    app: &App,
    name: &str,
    args: &[Json],
    kwargs: &Map<String, Json>,
    retries: i64,
) -> Outcome {
    let done = |r: Result<Json, TaskErr>| match r {
        Ok(v) => Outcome::Done(v),
        Err(e) => Outcome::Failed(e),
    };
    match name {
        "hookwise.process_webhook" => {
            let config_id = opt_str(arg(args, kwargs, 0, "config_id")).unwrap_or_default();
            let data = arg(args, kwargs, 1, "data");
            let request_id = opt_str(arg(args, kwargs, 2, "request_id")).unwrap_or_default();
            let source_ip = opt_str(arg(args, kwargs, 3, "source_ip"));
            let headers = Some(arg(args, kwargs, 4, "headers")).filter(|h| !h.is_null());
            let log_id = opt_str(arg(args, kwargs, 5, "log_id"));
            tasks::process_webhook(
                app,
                &config_id,
                &data,
                &request_id,
                source_ip.as_deref(),
                headers.as_ref(),
                log_id.as_deref(),
                retries,
            )
            .await
        }
        "hookwise.run_llm_rca" => {
            let payload = arg(args, kwargs, 1, "payload");
            let template = opt_str(arg(args, kwargs, 2, "ai_prompt_template"));
            Outcome::Done(tasks::run_llm_rca(&payload, template.as_deref()).await)
        }
        "hookwise.run_llm_test" => Outcome::Done(
            tasks::run_llm_test(&opt_str(arg(args, kwargs, 0, "prompt")).unwrap_or_default()).await,
        ),
        "hookwise.dispatch_delivery_outbox" => done(
            crate::outbox::dispatch_pending(app, 100)
                .await
                .map(|(d, f)| json!({"dispatched": d, "failed": f}))
                .map_err(TaskErr::from),
        ),
        "hookwise.dispatch_customer_webhooks" => done(
            crate::forwarding::dispatch_customer_deliveries(app, 10)
                .await
                .map_err(TaskErr::from),
        ),
        "hookwise.cleanup_logs" => done(periodic::cleanup_logs(app).await.map(|_| Json::Null)),
        "hookwise.verify_endpoint_health" => {
            periodic::verify_endpoint_health(app).await;
            Outcome::Done(Json::Null)
        }
        "hookwise.check_webhook_timeouts" => {
            Outcome::Done(periodic::check_webhook_timeouts(app).await)
        }
        other => Outcome::Failed(TaskErr::new("NotRegistered", format!("'{other}'"))),
    }
}

/// Celery's task time limits (CELERY_TASK_TIME_LIMIT, LLM_TIMEOUT + 30 for the LLM tasks).
fn time_limit(name: &str) -> Duration {
    let env_int = |k: &str, d: u64| {
        std::env::var(k)
            .ok()
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .and_then(|v| v.parse::<u64>().ok())
            .map_or(d, |v| v.max(1))
    };
    if RESULT_TASKS.contains(&name) {
        Duration::from_secs(env_int("LLM_TIMEOUT", 900) + 30)
    } else {
        Duration::from_secs(env_int("CELERY_TASK_TIME_LIMIT", 300))
    }
}

/// Run one queued job: the task, its result for polled tasks, and a retry when it asks.
pub async fn execute(app: &App, job: &Json) {
    let name = job["task"].as_str().unwrap_or_default().to_string();
    let id = job["id"].as_str().unwrap_or_default().to_string();
    let args: Vec<Json> = job["args"].as_array().cloned().unwrap_or_default();
    let kwargs: Map<String, Json> = job["kwargs"].as_object().cloned().unwrap_or_default();
    let retries = job["retries"].as_i64().unwrap_or(0);
    let outcome = match tokio::time::timeout(
        time_limit(&name),
        run_task(app, &name, &args, &kwargs, retries),
    )
    .await
    {
        Ok(o) => o,
        Err(_) => Outcome::Failed(TaskErr::new(
            "TimeLimitExceeded",
            format!("TimeLimitExceeded({})", time_limit(&name).as_secs()),
        )),
    };
    match outcome {
        Outcome::Done(v) => {
            if RESULT_TASKS.contains(&name.as_str()) {
                let _ = jobs::set_result(&app.redis, &id, "SUCCESS", &v).await;
            }
        }
        Outcome::Retry(countdown) => {
            let mut next = job.clone();
            next["retries"] = json!(retries + 1);
            if let Err(e) = jobs::schedule(&app.redis, &next, countdown).await {
                tracing::error!("Task {name}[{id}] retry could not be scheduled: {e}");
            } else {
                tracing::info!("Task {name}[{id}] retry: Retry in {countdown}s");
            }
        }
        Outcome::Failed(e) => {
            tracing::error!(
                "Task {name}[{id}] raised unexpected: {}: {}",
                e.type_name,
                e.message
            );
            if RESULT_TASKS.contains(&name.as_str()) {
                let _ = jobs::set_result(
                    &app.redis,
                    &id,
                    "FAILURE",
                    &json!({"exc_type": e.type_name, "exc_message": e.message}),
                )
                .await;
            }
        }
    }
}

/// Due check, removal and push in one script, so a job is never in neither structure and only
/// one promoter moves it.
const PROMOTE_DUE: &str = "local due = redis.call('ZRANGEBYSCORE', KEYS[1], '-inf', ARGV[1])\nlocal moved = 0\nfor _, job in ipairs(due) do\n  if redis.call('ZREM', KEYS[1], job) == 1 then\n    redis.call('LPUSH', KEYS[2], job)\n    moved = moved + 1\n  end\nend\nreturn moved\n";

/// Move every due job from the scheduled set to the queue, atomically.
pub async fn promote_due(redis: &redis::aio::ConnectionManager) -> redis::RedisResult<usize> {
    let mut r = redis.clone();
    redis::Script::new(PROMOTE_DUE)
        .key(jobs::SCHEDULED)
        .key(jobs::QUEUE)
        .arg(jobs::now_f64())
        .invoke_async(&mut r)
        .await
}

async fn heartbeat(redis: redis::aio::ConnectionManager) {
    let host = std::env::var("HOSTNAME").unwrap_or_else(|_| "worker".into());
    loop {
        let value = crate::pyjson::dumps(
            &json!({"hostname": host, "pid": std::process::id(), "at": crate::user_sessions::now_iso()}),
            crate::pyjson::COMPACT,
        );
        let mut r = redis.clone();
        if let Err(e) = r
            .set_ex::<_, _, ()>(HEARTBEAT_KEY, value, HEARTBEAT_TTL)
            .await
        {
            tracing::warn!("worker heartbeat not written: {e}");
        }
        tokio::time::sleep(HEARTBEAT_EVERY).await;
    }
}

/// `celery worker`: run queued jobs until the process stops (WORKER_CONCURRENCY at a time).
pub async fn run_worker() -> anyhow::Result<()> {
    let app = App::start().await?;
    let concurrency = std::env::var("WORKER_CONCURRENCY")
        .or_else(|_| std::env::var("CELERY_CONCURRENCY"))
        .ok()
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|n| *n > 0)
        .unwrap_or_else(|| std::thread::available_parallelism().map_or(2, |n| n.get()));
    let slots = Arc::new(tokio::sync::Semaphore::new(concurrency));
    tokio::spawn(heartbeat(app.redis.clone()));
    // BRPOP blocks its connection, so it gets one of its own.
    let client = redis::Client::open(app.config.redis_url.as_str())?;
    let mut blocking = client.get_multiplexed_async_connection().await?;
    tracing::info!("worker ready ({concurrency} slots)");
    loop {
        if let Err(e) = promote_due(&app.redis).await {
            tracing::warn!("scheduled jobs not promoted: {e}");
        }
        let permit = slots.clone().acquire_owned().await?;
        let popped: redis::RedisResult<Option<(String, String)>> =
            blocking.brpop(jobs::QUEUE, 1.0).await;
        let raw = match popped {
            Ok(Some((_, raw))) => raw,
            Ok(None) => continue,
            Err(e) => {
                tracing::warn!("queue read failed: {e}");
                tokio::time::sleep(Duration::from_secs(1)).await;
                blocking = client.get_multiplexed_async_connection().await?;
                continue;
            }
        };
        let job: Json = match crate::pyjson::loads(&raw) {
            Ok(j) => j,
            Err(e) => {
                tracing::error!("dropping unreadable job: {e}");
                continue;
            }
        };
        let app = app.clone();
        tokio::spawn(async move {
            execute(&app, &job).await;
            drop(permit);
        });
    }
}

/// The beat schedule (tasks.py `beat_schedule`): task name and interval in seconds.
pub const BEAT_SCHEDULE: [(&str, f64); 5] = [
    ("hookwise.cleanup_logs", 86400.0),
    ("hookwise.verify_endpoint_health", 900.0),
    (
        "hookwise.check_webhook_timeouts",
        periodic::CHECK_INTERVAL_SECONDS as f64,
    ),
    ("hookwise.dispatch_delivery_outbox", 10.0),
    ("hookwise.dispatch_customer_webhooks", 10.0),
];

/// `celery beat`: enqueue each periodic task once per interval (first run one interval after
/// start, as a fresh Celery beat schedule does).
pub async fn run_beat() -> anyhow::Result<()> {
    let app = App::start().await?;
    // Liveness for the container healthcheck (`hookwise healthcheck beat`), as the schedule file mtime was.
    let hb = app.redis.clone();
    tokio::spawn(async move {
        loop {
            let mut r = hb.clone();
            let _ = redis::AsyncCommands::set_ex::<_, _, ()>(
                &mut r,
                "hookwise:beat:heartbeat",
                "1",
                60,
            )
            .await;
            tokio::time::sleep(Duration::from_secs(10)).await;
        }
    });
    let start = tokio::time::Instant::now();
    let mut next: Vec<tokio::time::Instant> = BEAT_SCHEDULE
        .iter()
        .map(|(_, every)| start + Duration::from_secs_f64(*every))
        .collect();
    loop {
        let (i, due) = next
            .iter()
            .enumerate()
            .min_by_key(|(_, t)| **t)
            .map(|(i, t)| (i, *t))
            .expect("schedule");
        tokio::time::sleep_until(due).await;
        let (task, every) = BEAT_SCHEDULE[i];
        match jobs::enqueue(&app.redis, task, vec![], Map::new()).await {
            Ok(id) => tracing::info!("Scheduler: Sending due task {task} ({id})"),
            Err(e) => tracing::error!("Scheduler: could not send {task}: {e}"),
        }
        next[i] = due + Duration::from_secs_f64(every);
    }
}
