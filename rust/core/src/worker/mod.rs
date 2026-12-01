//! The worker and beat that replace Celery (tasks.py, ADR-003): the worker BLMOVEs from
//! `jobs::QUEUE` into its processing list, promotes due jobs from `jobs::SCHEDULED`, runs each task by its Celery name
//! and keeps `hookwise:worker:heartbeat` fresh; beat enqueues the periodic tasks on the Celery
//! schedule intervals.

pub mod orm;
pub mod periodic;
pub mod tasks;

use std::sync::{Arc, LazyLock};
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
            Err(e) => match e.downcast::<CwError>() {
                Ok(c) => c.into(),
                Err(e) => TaskErr::new("Exception", format!("{e:#}")),
            },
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
        other => Some(crate::pyjson::py_str(&other)),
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

/// tasks.py's defensive env parsing: digits only, at least 1, else the default.
fn env_secs(key: &str, default: u64) -> u64 {
    std::env::var(key)
        .ok()
        .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
        .and_then(|v| v.parse::<u64>().ok())
        .map_or(default, |v| v.max(1))
}

/// tasks.py keeps the soft limit strictly below the hard one (warning, not an error).
fn clamp_soft(soft: u64, hard: u64) -> u64 {
    if soft >= hard {
        tracing::warn!(
            "CELERY_TASK_SOFT_TIME_LIMIT ({soft}) must be less than CELERY_TASK_TIME_LIMIT ({hard}); clamping the soft limit below the hard limit."
        );
        return hard - 1;
    }
    soft
}

/// The general (soft, hard) limits, read once as tasks.py reads them at import.
static LIMITS: LazyLock<(u64, u64)> = LazyLock::new(|| {
    let hard = env_secs("CELERY_TASK_TIME_LIMIT", 300);
    (
        clamp_soft(env_secs("CELERY_TASK_SOFT_TIME_LIMIT", 120), hard),
        hard,
    )
});

/// Celery's (soft, hard) task time limits: CELERY_TASK_SOFT_TIME_LIMIT / CELERY_TASK_TIME_LIMIT,
/// LLM_TIMEOUT + 15 / + 30 for the LLM tasks. A soft limit of 0 is off, as in Celery.
fn time_limits(name: &str) -> (Option<Duration>, Duration) {
    let (soft, hard) = if RESULT_TASKS.contains(&name) {
        let llm = env_secs("LLM_TIMEOUT", 900);
        (llm + 15, llm + 30)
    } else {
        *LIMITS
    };
    (
        (soft > 0).then(|| Duration::from_secs(soft)),
        Duration::from_secs(hard),
    )
}

pub const SOFT_TIME_LIMIT_EXCEEDED: &str = "SoftTimeLimitExceeded";

tokio::task_local! {
    /// When the running task's soft limit fires; cleared once it has (Celery signals it once).
    static SOFT_DEADLINE: std::cell::Cell<Option<tokio::time::Instant>>;
}

/// Time left until the running task's soft limit (`None` outside a task or when it is off).
pub fn soft_remaining() -> Option<Duration> {
    SOFT_DEADLINE
        .try_with(|d| d.get())
        .ok()
        .flatten()
        .map(|d| d.saturating_duration_since(tokio::time::Instant::now()))
}

/// Await one of a task's blocking calls (ConnectWise, LLM). `None` when the soft limit passes
/// first: the call is dropped where billiard would have raised SoftTimeLimitExceeded inside it.
/// Outside a task (web requests) the call just runs.
pub async fn soft_limited<F: Future>(call: F) -> Option<F::Output> {
    let Some(deadline) = SOFT_DEADLINE.try_with(|d| d.get()).ok().flatten() else {
        return Some(call.await);
    };
    tokio::select! {
        biased;
        () = tokio::time::sleep_until(deadline) => {
            let _ = SOFT_DEADLINE.try_with(|d| d.set(None));
            None
        }
        out = call => Some(out),
    }
}

/// Run one queued job: the task, its result for polled tasks, and a retry when it asks.
pub async fn execute(app: &App, job: &Json) {
    let name = job["task"].as_str().unwrap_or_default().to_string();
    let id = job["id"].as_str().unwrap_or_default().to_string();
    let args: Vec<Json> = job["args"].as_array().cloned().unwrap_or_default();
    let kwargs: Map<String, Json> = job["kwargs"].as_object().cloned().unwrap_or_default();
    let retries = job["retries"].as_i64().unwrap_or(0);
    let (soft, hard) = time_limits(&name);
    let deadline = soft.map(|s| tokio::time::Instant::now() + s);
    let run = SOFT_DEADLINE.scope(
        std::cell::Cell::new(deadline),
        run_task(app, &name, &args, &kwargs, retries),
    );
    let outcome = match tokio::time::timeout(hard, run).await {
        Ok(o) => o,
        Err(_) => Outcome::Failed(TaskErr::new(
            "TimeLimitExceeded",
            format!("TimeLimitExceeded({})", hard.as_secs()),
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

/// Per-worker liveness key (`<prefix><host>:<pid>`): another worker recovers a processing list
/// only once its owner's key has expired.
const ALIVE_PREFIX: &str = "hookwise:worker:alive:";
/// Jobs a worker has taken but not finished, one list per worker (`<prefix><host>:<pid>`). The
/// pop moves a job here atomically and the worker removes it when the job is done, so a crash
/// never loses a job; entries keep the queue's job format.
pub const PROCESSING_PREFIX: &str = "hookwise:jobs:processing:";
/// How long BLMOVE blocks; the queue connection's response timeout stays above it.
const BLOCK_SECS: f64 = 1.0;
const RECOVER_EVERY: Duration = Duration::from_secs(60);
const RECONNECT_MAX: Duration = Duration::from_secs(30);

fn worker_id() -> String {
    let host = std::env::var("HOSTNAME").unwrap_or_else(|_| "worker".into());
    format!("{host}:{}", std::process::id())
}

async fn heartbeat(redis: redis::aio::ConnectionManager, id: String) {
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
        let _ = r
            .set_ex::<_, _, ()>(format!("{ALIVE_PREFIX}{id}"), "1", HEARTBEAT_TTL)
            .await;
        tokio::time::sleep(HEARTBEAT_EVERY).await;
    }
}

/// Move a processing list's jobs back to the queue, the oldest ending up next to be popped.
async fn requeue_list(
    r: &mut redis::aio::ConnectionManager,
    list: &str,
) -> redis::RedisResult<usize> {
    let mut n = 0;
    loop {
        let moved: Option<String> = redis::cmd("LMOVE")
            .arg(list)
            .arg(jobs::QUEUE)
            .arg("LEFT")
            .arg("RIGHT")
            .query_async(r)
            .await?;
        if moved.is_none() {
            return Ok(n);
        }
        n += 1;
    }
}

/// Re-queue the unfinished jobs of workers that are gone (liveness key expired). With
/// `include_own`, also this worker's own list: at start it can only hold jobs of an earlier
/// process with the same host and pid (a restarted container), never running ones.
pub async fn recover_orphans(
    redis: &redis::aio::ConnectionManager,
    me: &str,
    include_own: bool,
) -> redis::RedisResult<usize> {
    let mut r = redis.clone();
    let mut lists: Vec<String> = Vec::new();
    let mut cursor = 0u64;
    loop {
        let (next, keys): (u64, Vec<String>) = redis::cmd("SCAN")
            .arg(cursor)
            .arg("MATCH")
            .arg(format!("{PROCESSING_PREFIX}*"))
            .arg("COUNT")
            .arg(100)
            .query_async(&mut r)
            .await?;
        lists.extend(keys);
        if next == 0 {
            break;
        }
        cursor = next;
    }
    let mut total = 0;
    for list in lists {
        let owner = &list[PROCESSING_PREFIX.len()..];
        let take = if owner == me {
            include_own
        } else {
            !r.exists::<_, bool>(format!("{ALIVE_PREFIX}{owner}"))
                .await?
        };
        if !take {
            continue;
        }
        let moved = requeue_list(&mut r, &list).await?;
        if moved > 0 {
            tracing::warn!("re-queued {moved} unfinished job(s) of worker {owner}");
        }
        total += moved;
    }
    Ok(total)
}

/// The queue connection. BLMOVE blocks it for BLOCK_SECS, so it is a connection of its own
/// with a response timeout well above that.
async fn queue_connection(
    client: &redis::Client,
) -> redis::RedisResult<redis::aio::MultiplexedConnection> {
    let cfg = redis::AsyncConnectionConfig::new()
        .set_connection_timeout(Some(Duration::from_secs(5)))
        .set_response_timeout(Some(Duration::from_secs_f64(BLOCK_SECS + 10.0)));
    client
        .get_multiplexed_async_connection_with_config(&cfg)
        .await
}

/// WORKER_CONCURRENCY, else CELERY_CONCURRENCY; 20 (the Celery compose default) when neither is
/// set or the value is not a positive number.
fn concurrency(worker: Option<String>, celery: Option<String>) -> usize {
    worker
        .or(celery)
        .and_then(|v| v.parse::<usize>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(20)
}

/// Wait until no job holds a slot, at most `bound`. True when every job finished.
async fn drain(slots: &tokio::sync::Semaphore, total: usize, bound: Duration) -> bool {
    let total = u32::try_from(total).unwrap_or(u32::MAX);
    matches!(
        tokio::time::timeout(bound, slots.acquire_many(total)).await,
        Ok(Ok(_))
    )
}

/// Sleep, cut short by the shutdown signal (true when it fired).
async fn sleep_or<F: Future<Output = ()>>(d: Duration, shutdown: std::pin::Pin<&mut F>) -> bool {
    tokio::select! {
        biased;
        () = shutdown => true,
        () = tokio::time::sleep(d) => false,
    }
}

/// `celery worker`: run queued jobs (WORKER_CONCURRENCY at a time) until SIGTERM/Ctrl-C, then
/// stop taking jobs and wait for the running ones, as Celery's warm shutdown does.
pub async fn run_worker() -> anyhow::Result<()> {
    let app = App::start().await?;
    LazyLock::force(&LIMITS); // the limit validation warning at startup, as at import
    let concurrency = concurrency(
        std::env::var("WORKER_CONCURRENCY").ok(),
        std::env::var("CELERY_CONCURRENCY").ok(),
    );
    let slots = Arc::new(tokio::sync::Semaphore::new(concurrency));
    let me = worker_id();
    let processing = format!("{PROCESSING_PREFIX}{me}");
    if let Err(e) = recover_orphans(&app.redis, &me, true).await {
        tracing::warn!("unfinished jobs not recovered: {e}");
    }
    // Alive before the first pop, so no other worker's recovery takes this worker's jobs.
    let mut r = app.redis.clone();
    if let Err(e) = r
        .set_ex::<_, _, ()>(format!("{ALIVE_PREFIX}{me}"), "1", HEARTBEAT_TTL)
        .await
    {
        tracing::warn!("worker liveness not written: {e}");
    }
    let hb = tokio::spawn(heartbeat(app.redis.clone(), me.clone()));
    let client = redis::Client::open(app.config.redis_url.as_str())?;
    let mut blocking: Option<redis::aio::MultiplexedConnection> = None;
    let mut reconnect = Duration::from_secs(1);
    let mut recovered_at = tokio::time::Instant::now();
    let shutdown = crate::server::shutdown_signal();
    tokio::pin!(shutdown);
    tracing::info!("worker ready ({concurrency} slots)");
    loop {
        if recovered_at.elapsed() >= RECOVER_EVERY {
            recovered_at = tokio::time::Instant::now();
            if let Err(e) = recover_orphans(&app.redis, &me, false).await {
                tracing::warn!("unfinished jobs not recovered: {e}");
            }
        }
        if let Err(e) = promote_due(&app.redis).await {
            tracing::warn!("scheduled jobs not promoted: {e}");
        }
        let permit = tokio::select! {
            biased;
            () = &mut shutdown => break,
            p = slots.clone().acquire_owned() => p?,
        };
        let conn = match blocking.as_mut() {
            Some(c) => c,
            None => match queue_connection(&client).await {
                Ok(c) => {
                    reconnect = Duration::from_secs(1);
                    blocking.insert(c)
                }
                Err(e) => {
                    tracing::warn!("queue connection failed: {e}; retrying in {reconnect:?}");
                    if sleep_or(reconnect, shutdown.as_mut()).await {
                        break;
                    }
                    reconnect = (reconnect * 2).min(RECONNECT_MAX);
                    continue;
                }
            },
        };
        // A pop cut short by the signal may still have moved a job: it stays in the processing
        // list and is handed back below.
        let popped: redis::RedisResult<Option<String>> = tokio::select! {
            biased;
            () = &mut shutdown => break,
            r = conn.blmove(
                jobs::QUEUE,
                &processing,
                redis::Direction::Right,
                redis::Direction::Left,
                BLOCK_SECS,
            ) => r,
        };
        let raw = match popped {
            Ok(Some(raw)) => raw,
            Ok(None) => continue,
            Err(e) => {
                tracing::warn!("queue read failed: {e}");
                blocking = None;
                if sleep_or(Duration::from_secs(1), shutdown.as_mut()).await {
                    break;
                }
                continue;
            }
        };
        let app = app.clone();
        let processing = processing.clone();
        tokio::spawn(async move {
            match crate::pyjson::loads(&raw) {
                Ok(job) => execute(&app, &job).await,
                Err(e) => tracing::error!("dropping unreadable job: {e}"),
            }
            let mut r = app.redis.clone();
            if let Err(e) = r.lrem::<_, _, ()>(&processing, 1, &raw).await {
                tracing::warn!("finished job not removed from {processing}: {e}");
            }
            drop(permit);
        });
    }
    tracing::info!("worker: Warm shutdown (MainProcess)");
    // Every job ends by its hard time limit, so the longest one bounds the wait.
    let bound = LIMITS.1.max(env_secs("LLM_TIMEOUT", 900) + 30) + 1;
    if !drain(&slots, concurrency, Duration::from_secs(bound)).await {
        tracing::warn!("worker: jobs still running after {bound}s; they are re-queued");
    }
    hb.abort();
    if let Err(e) = requeue_list(&mut r, &processing).await {
        tracing::warn!("unfinished jobs left in {processing}: {e}");
    }
    let _ = r.del::<_, ()>(format!("{ALIVE_PREFIX}{me}")).await;
    Ok(())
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

/// Last send time (epoch seconds) per periodic task, as Celery beat's schedule file kept it, so
/// a restarted beat keeps the schedule (a daily task still runs when beat restarts more often).
pub const BEAT_LAST_RUN: &str = "hookwise:beat:last-run";

/// When a periodic task is due (epoch seconds): one interval after its last run. A task never
/// run counts from now (a fresh Celery beat entry); a last run in the future (clock change) too.
fn next_due(last_run: Option<f64>, now: f64, every: f64) -> f64 {
    last_run
        .filter(|t| t.is_finite() && *t <= now)
        .unwrap_or(now)
        + every
}

/// `celery beat`: enqueue each periodic task once per interval until SIGTERM/Ctrl-C.
pub async fn run_beat() -> anyhow::Result<()> {
    let app = App::start().await?;
    // Liveness for the container healthcheck (`hookwise healthcheck beat`), as the schedule file mtime was.
    let hb_redis = app.redis.clone();
    let hb = tokio::spawn(async move {
        loop {
            let mut r = hb_redis.clone();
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
    let mut r = app.redis.clone();
    let stored: std::collections::HashMap<String, String> =
        r.hgetall(BEAT_LAST_RUN).await.unwrap_or_default();
    let now = jobs::now_f64();
    let mut next = Vec::with_capacity(BEAT_SCHEDULE.len());
    for (task, every) in BEAT_SCHEDULE {
        let last = stored.get(task).and_then(|v| v.parse::<f64>().ok());
        if last.is_none() {
            let _ = r.hset::<_, _, _, ()>(BEAT_LAST_RUN, task, now).await;
        }
        next.push(next_due(last, now, every));
    }
    let shutdown = crate::server::shutdown_signal();
    tokio::pin!(shutdown);
    loop {
        let (i, due) = next
            .iter()
            .copied()
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .expect("schedule");
        let wait = Duration::from_secs_f64((due - jobs::now_f64()).max(0.0));
        if sleep_or(wait, shutdown.as_mut()).await {
            break;
        }
        let (task, every) = BEAT_SCHEDULE[i];
        let sent = jobs::now_f64();
        match jobs::enqueue(&app.redis, task, vec![], Map::new()).await {
            Ok(id) => tracing::info!("Scheduler: Sending due task {task} ({id})"),
            Err(e) => tracing::error!("Scheduler: could not send {task}: {e}"),
        }
        if let Err(e) = r.hset::<_, _, _, ()>(BEAT_LAST_RUN, task, sent).await {
            tracing::warn!("beat: last run of {task} not stored: {e}");
        }
        next[i] = sent + every;
    }
    hb.abort();
    tracing::info!("beat: Shutting down");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn soft_limit_is_kept_below_the_hard_limit() {
        assert_eq!(clamp_soft(120, 300), 120);
        assert_eq!(clamp_soft(300, 300), 299);
        assert_eq!(clamp_soft(9, 3), 2);
        assert_eq!(clamp_soft(5, 1), 0); // off, like Celery's soft_time_limit=0
    }

    #[tokio::test]
    async fn soft_limit_fires_once_at_the_blocking_call() {
        let slow = || tokio::time::sleep(Duration::from_millis(300));
        // Outside a task there is no soft limit.
        assert!(soft_limited(slow()).await.is_some());
        let deadline = Some(tokio::time::Instant::now() + Duration::from_millis(100));
        SOFT_DEADLINE
            .scope(std::cell::Cell::new(deadline), async {
                assert!(soft_limited(async { 1 }).await.is_some());
                assert!(soft_limited(slow()).await.is_none());
                // Fired once: the task's error handling then runs its calls normally.
                assert!(soft_limited(slow()).await.is_some());
            })
            .await;
    }

    #[test]
    fn concurrency_defaults_to_celerys_20() {
        assert_eq!(concurrency(None, None), 20);
        assert_eq!(concurrency(None, Some("4".into())), 4);
        assert_eq!(concurrency(Some("8".into()), Some("4".into())), 8);
        assert_eq!(concurrency(Some("0".into()), None), 20);
        assert_eq!(concurrency(Some("x".into()), None), 20);
    }

    #[test]
    fn beat_keeps_the_schedule_across_restarts() {
        // Never run: one interval from now, like a fresh Celery beat entry.
        assert_eq!(next_due(None, 1000.0, 10.0), 1010.0);
        // Run 23 h ago: the daily task is due in one hour, not a day after the restart.
        assert_eq!(next_due(Some(0.0), 82800.0, 86400.0), 86400.0);
        // Overdue: due at once (in the past).
        assert!(next_due(Some(0.0), 200000.0, 86400.0) < 200000.0);
        // A last run in the future (clock change) counts as now.
        assert_eq!(next_due(Some(5000.0), 1000.0, 10.0), 1010.0);
        assert_eq!(next_due(Some(f64::NAN), 1000.0, 10.0), 1010.0);
    }

    #[tokio::test]
    async fn shutdown_waits_for_running_jobs_up_to_the_bound() {
        let slots = Arc::new(tokio::sync::Semaphore::new(3));
        let job = slots.clone().acquire_owned().await.unwrap();
        let release = tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(100)).await;
            drop(job);
        });
        assert!(drain(&slots, 3, Duration::from_secs(5)).await);
        release.await.unwrap();
        let _stuck = slots.clone().acquire_owned().await.unwrap();
        let start = std::time::Instant::now();
        assert!(!drain(&slots, 3, Duration::from_millis(100)).await);
        assert!(start.elapsed() < Duration::from_secs(2));
    }

    /// Needs a Redis (`REDIS_URL`); skipped without one.
    #[tokio::test]
    async fn orphaned_jobs_are_requeued_in_order() {
        let Ok(url) = std::env::var("REDIS_URL") else {
            return;
        };
        let client = redis::Client::open(url).unwrap();
        let mut r = redis::aio::ConnectionManager::new(client).await.unwrap();
        let tag = uuid::Uuid::new_v4().to_string();
        let job = |n: &str| format!("{n}-{tag}");
        let dead = format!("{PROCESSING_PREFIX}dead-{tag}");
        let alive = format!("{PROCESSING_PREFIX}alive-{tag}");
        let mine = format!("{PROCESSING_PREFIX}me-{tag}");
        // Processing lists hold the newest job on the left (BLMOVE ... RIGHT LEFT).
        let _: () = r.lpush(&dead, &[job("d1"), job("d2")]).await.unwrap();
        let _: () = r.lpush(&alive, job("a1")).await.unwrap();
        let _: () = r.lpush(&mine, job("m1")).await.unwrap();
        let _: () = r
            .set_ex(format!("{ALIVE_PREFIX}alive-{tag}"), "1", 30)
            .await
            .unwrap();
        let me = format!("me-{tag}");
        // Other orphans in this Redis may be re-queued too; only this test's jobs are checked.
        recover_orphans(&r, &me, false).await.unwrap();
        let mine_left: usize = r.llen(&mine).await.unwrap();
        assert_eq!(mine_left, 1, "own list untouched while running");
        recover_orphans(&r, &me, true).await.unwrap();
        // Re-queued at the pop (right) end, the oldest orphan of a list popped first.
        let queue: Vec<String> = r.lrange(jobs::QUEUE, 0, -1).await.unwrap();
        let ours: Vec<String> = queue.into_iter().filter(|j| j.ends_with(&tag)).collect();
        assert_eq!(ours, vec![job("d2"), job("d1"), job("m1")]);
        let left: usize = r.llen(&alive).await.unwrap();
        assert_eq!(left, 1);
        for j in ["d1", "d2", "m1"] {
            let _: () = r.lrem(jobs::QUEUE, 1, job(j)).await.unwrap();
        }
        let _: () = r
            .del(&[alive, format!("{ALIVE_PREFIX}alive-{tag}")])
            .await
            .unwrap();
    }
}
