//! /metrics, /health/services and the LLM health probes (api.py).

use std::sync::Mutex;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use redis::AsyncCommands;
use serde_json::{Map, Value as Json, json};

use crate::web::{Ctx, Resp, Result};

/// One labelled child of a Redis-backed counter, kept for the process lifetime as
/// prometheus_client keeps `Counter.labels(...)` children (first-seen order).
struct Child {
    metric: &'static str,
    labels: Vec<(&'static str, String)>,
    value: f64,
    created: f64,
}

static CHILDREN: Mutex<Vec<Child>> = Mutex::new(Vec::new());
static QUEUE_SIZE: AtomicU64 = AtomicU64::new(0); // f64 bits of hookwise_celery_queue_size

/// The counters `/metrics` syncs from Redis: (metric name, help, label names).
const COUNTERS: &[(&str, &str, &[&str])] = &[
    (
        "hookwise_webhooks_total",
        "Total webhooks received",
        &["config_id", "status"],
    ),
    (
        "hookwise_psa_tasks_total",
        "Total PSA tasks (ticket creation/resolution)",
        &["type", "result"],
    ),
    (
        "hookwise_webhooks_received_total",
        "Total webhooks received",
        &["status", "config_name"],
    ),
];

/// prometheus_client `floatToGoString`.
pub fn float_to_go(d: f64) -> String {
    if d == f64::INFINITY {
        return "+Inf".into();
    }
    if d == f64::NEG_INFINITY {
        return "-Inf".into();
    }
    if d.is_nan() {
        return "NaN".into();
    }
    let s = crate::pyjson::float_repr(d);
    match s.find('.') {
        Some(dot) if d > 0.0 && dot > 6 => {
            let mantissa = format!("{}.{}{}", &s[..1], &s[1..dot], &s[dot + 1..]);
            format!("{}e+{:02}", mantissa.trim_end_matches(['0', '.']), dot - 1)
        }
        _ => s,
    }
}

fn label_escape(v: &str) -> String {
    v.replace('\\', "\\\\")
        .replace('\n', "\\n")
        .replace('"', "\\\"")
}

/// `RedisMetricRegistry.sync_to_prometheus`.
async fn sync_from_redis(cx: &Ctx) {
    let mut r = cx.app.redis.clone();
    // SCAN, not KEYS: KEYS blocks Redis for every other client while it walks the keyspace.
    let keys: Vec<String> = match r
        .scan_match::<_, String>("hookwise:metrics:counter:*")
        .await
    {
        Ok(mut it) => {
            let mut keys = Vec::new();
            while let Some(k) = futures_util::StreamExt::next(&mut it).await {
                match k {
                    Ok(k) => keys.push(k),
                    Err(e) => {
                        tracing::error!("Failed to sync metrics from Redis: {e}");
                        return;
                    }
                }
            }
            keys
        }
        Err(e) => {
            tracing::error!("Failed to sync metrics from Redis: {e}");
            return;
        }
    };
    for key in keys {
        let parts: Vec<&str> = key.splitn(5, ':').collect();
        if parts.len() < 5 {
            continue;
        }
        let Some((metric, _, names)) = COUNTERS.iter().find(|(m, _, _)| *m == parts[3]) else {
            continue;
        };
        let Ok(Json::Object(labels)) = crate::pyjson::loads(parts[4]) else {
            tracing::error!("Error syncing key {key}");
            continue;
        };
        let raw: Option<String> = r.get(&key).await.unwrap_or(None);
        let Some(raw) = raw.filter(|v| !v.is_empty()) else {
            continue;
        };
        let Some(value) = crate::pyint::parse_float(&raw) else {
            tracing::error!("Error syncing key {key}");
            continue;
        };
        // .labels(**labels) needs exactly the label names.
        if labels.len() != names.len() || !names.iter().all(|n| labels.contains_key(*n)) {
            tracing::error!("Error syncing key {key}");
            continue;
        }
        let values: Vec<(&'static str, String)> = names
            .iter()
            .map(|n| (*n, crate::pyjson::py_str(&labels[*n])))
            .collect();
        let mut children = CHILDREN.lock().expect("metrics registry");
        match children
            .iter_mut()
            .find(|c| c.metric == *metric && c.labels == values)
        {
            Some(c) => c.value = value,
            None => children.push(Child {
                metric,
                labels: values,
                value,
                created: crate::jobs::now_f64(),
            }),
        }
    }
}

fn sample(name: &str, labels: &[(&str, String)], value: f64) -> String {
    if labels.is_empty() {
        return format!("{name} {}\n", float_to_go(value));
    }
    let mut sorted: Vec<&(&str, String)> = labels.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(b.0));
    let body: Vec<String> = sorted
        .iter()
        .map(|(k, v)| format!("{k}=\"{}\"", label_escape(v)))
        .collect();
    format!("{name}{{{}}} {}\n", body.join(","), float_to_go(value))
}

fn counter_family(out: &mut String, metric: &str, help: &str, children: &[Child]) {
    let base = metric.strip_suffix("_total").unwrap_or(metric);
    out.push_str(&format!(
        "# HELP {base}_total {help}\n# TYPE {base}_total counter\n"
    ));
    let mine: Vec<&Child> = children.iter().filter(|c| c.metric == metric).collect();
    for c in &mine {
        out.push_str(&sample(&format!("{base}_total"), &c.labels, c.value));
    }
    if !mine.is_empty() {
        out.push_str(&format!(
            "# HELP {base}_created {help}\n# TYPE {base}_created gauge\n"
        ));
        for c in &mine {
            out.push_str(&sample(&format!("{base}_created"), &c.labels, c.created));
        }
    }
}

/// prometheus_client's ProcessCollector for this process (Linux /proc).
fn process_metrics(out: &mut String) {
    // shortcut: clock ticks and page size are the Linux defaults (100, 4096); read sysconf if a
    // target differs.
    const TICKS: f64 = 100.0;
    const PAGE: f64 = 4096.0;
    let btime = std::fs::read_to_string("/proc/stat").ok().and_then(|s| {
        s.lines().find_map(|l| {
            l.strip_prefix("btime ")
                .and_then(|v| v.trim().parse::<f64>().ok())
        })
    });
    let Some(btime) = btime else { return };
    let gauge = |out: &mut String, name: &str, help: &str, kind: &str, v: f64| {
        out.push_str(&format!(
            "# HELP {name} {help}\n# TYPE {name} {kind}\n{name} {}\n",
            float_to_go(v)
        ));
    };
    if let Ok(stat) = std::fs::read_to_string("/proc/self/stat") {
        let parts: Vec<&str> = stat
            .rsplit(')')
            .next()
            .unwrap_or("")
            .split_whitespace()
            .collect();
        let num = |i: usize| {
            parts
                .get(i)
                .and_then(|v| v.parse::<f64>().ok())
                .unwrap_or(0.0)
        };
        gauge(
            out,
            "process_virtual_memory_bytes",
            "Virtual memory size in bytes.",
            "gauge",
            num(20),
        );
        gauge(
            out,
            "process_resident_memory_bytes",
            "Resident memory size in bytes.",
            "gauge",
            num(21) * PAGE,
        );
        gauge(
            out,
            "process_start_time_seconds",
            "Start time of the process since unix epoch in seconds.",
            "gauge",
            num(19) / TICKS + btime,
        );
        gauge(
            out,
            "process_cpu_seconds_total",
            "Total user and system CPU time spent in seconds.",
            "counter",
            num(11) / TICKS + num(12) / TICKS,
        );
    }
    let max_fds = std::fs::read_to_string("/proc/self/limits")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|l| l.starts_with("Max open file"))
                .and_then(|l| l.split_whitespace().nth(3)?.parse::<f64>().ok())
        });
    if let (Some(max_fds), Ok(fds)) = (max_fds, std::fs::read_dir("/proc/self/fd")) {
        gauge(
            out,
            "process_open_fds",
            "Number of open file descriptors.",
            "gauge",
            fds.count() as f64,
        );
        gauge(
            out,
            "process_max_fds",
            "Maximum number of open file descriptors.",
            "gauge",
            max_fds,
        );
    }
}

/// `/metrics`: prometheus_client's text exposition of the default registry. The CPython runtime
/// collectors (python_gc_*, python_info) have no Rust equivalent and are left out.
pub async fn metrics(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    sync_from_redis(cx).await;
    let mut r = cx.app.redis.clone();
    // The Celery queue until cutover, the Rust worker's queue after it.
    let celery: redis::RedisResult<u64> = r.llen("celery").await;
    let rust: redis::RedisResult<u64> = r.llen(crate::jobs::QUEUE).await;
    if let (Ok(a), Ok(b)) = (celery, rust) {
        QUEUE_SIZE.store(((a + b) as f64).to_bits(), Ordering::Relaxed);
    }
    let mut out = String::new();
    process_metrics(&mut out);
    let children = CHILDREN.lock().expect("metrics registry");
    // Registration order of the Python app: tasks.py, then api.py, then webhook.py.
    counter_family(&mut out, COUNTERS[0].0, COUNTERS[0].1, &children);
    counter_family(&mut out, COUNTERS[1].0, COUNTERS[1].1, &children);
    out.push_str("# HELP hookwise_psa_task_seconds Time spent on PSA tasks\n# TYPE hookwise_psa_task_seconds histogram\n");
    out.push_str("# HELP hookwise_celery_queue_size Approximate number of tasks in queue\n# TYPE hookwise_celery_queue_size gauge\n");
    out.push_str(&sample(
        "hookwise_celery_queue_size",
        &[],
        f64::from_bits(QUEUE_SIZE.load(Ordering::Relaxed)),
    ));
    counter_family(&mut out, COUNTERS[2].0, COUNTERS[2].1, &children);
    drop(children);
    Ok(Resp::new(
        200,
        "text/plain; version=1.0.0; charset=utf-8; charset=utf-8",
        out,
    ))
}

/// The Rust worker refreshes this key with a short TTL while it runs (replaces
/// `celery.control.inspect`, so a dead worker reads as absent); its value may be a JSON object
/// with the number of running jobs under "active".
pub const WORKER_HEARTBEAT_KEY: &str = "hookwise:worker:heartbeat";
const LAST_RUN_KEY: &str = "hookwise_timeout_check_last_run";
const LAST_RUN_STALE_AFTER_SECONDS: i64 = 3 * 300;

/// `stale_monitor.last_run_status`.
fn last_run_status(raw: Option<String>, now: chrono::DateTime<chrono::Utc>) -> Json {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else {
        return json!({"state": "unknown", "message": "No timeout check has finished yet."});
    };
    let unreadable =
        || json!({"state": "unknown", "message": "The last timeout check summary is unreadable."});
    let Ok(Json::Object(summary)) = crate::pyjson::loads(&raw) else {
        return unreadable();
    };
    let Some(Json::String(finished)) = summary.get("finished_at") else {
        return unreadable();
    };
    let Ok((at, offset)) = super::history::fromisoformat_parts(finished) else {
        return unreadable();
    };
    let utc = at - chrono::Duration::microseconds(offset.unwrap_or(0));
    let offset = (offset.unwrap_or(0) / 1_000_000) as i32;
    let age = (now.naive_utc() - utc)
        .num_microseconds()
        .map_or(0, |us| us / 1_000_000);
    let state = if age > LAST_RUN_STALE_AFTER_SECONDS {
        json!("stale")
    } else {
        summary.get("status").cloned().unwrap_or(json!("unknown"))
    };
    json!({
        "state": state,
        "finished_at": super::dashboard_api::isoformat_offset(&at, offset),
        "age_seconds": age,
        "checked": summary.get("checked").cloned().unwrap_or(json!(0)),
        "failed": summary.get("failed").cloned().unwrap_or(json!(0)),
        "run_id": summary.get("run_id").cloned().unwrap_or(Json::Null),
    })
}

pub async fn health_services(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let mut data = Map::new();
    data.insert("redis".into(), json!("down"));
    data.insert("database".into(), json!("down"));
    data.insert("celery".into(), json!("down"));
    data.insert("timestamp".into(), crate::health::time_time());
    let mut status = 200;
    if sqlx::query("SELECT 1").execute(&cx.app.db).await.is_ok() {
        data.insert("database".into(), json!("up"));
    } else {
        tracing::error!("Database health check failed");
        status = 503;
    }
    let mut r = cx.app.redis.clone();
    if r.ping::<String>().await.is_ok() {
        data.insert("redis".into(), json!("up"));
    } else {
        tracing::error!("Redis health check failed");
        status = 503;
    }
    match r.get::<_, Option<String>>(WORKER_HEARTBEAT_KEY).await {
        Ok(beat) => {
            let active = beat
                .as_deref()
                .and_then(|b| crate::pyjson::loads(b).ok())
                .and_then(|v| v.get("active").and_then(Json::as_i64))
                .unwrap_or(0);
            data.insert(
                "celery".into(),
                json!(if beat.is_some() { "up" } else { "warning" }),
            );
            data.insert("celery_active".into(), json!(active));
        }
        Err(e) => tracing::error!("Celery health check failed: {e}"),
    }
    let stale = match r.get::<_, Option<String>>(LAST_RUN_KEY).await {
        Ok(raw) => last_run_status(raw, chrono::Utc::now()),
        Err(e) => {
            tracing::error!("Stale monitor health check failed: {e}");
            json!({"state": "unknown", "message": "Stale monitor status could not be read."})
        }
    };
    let state = match stale.get("state").and_then(Json::as_str) {
        Some("ok") => "up",
        Some("partial_failed") | Some("unknown") => "warning",
        _ => "down",
    };
    data.insert("stale_monitor".into(), json!(state));
    data.insert("stale_monitor_detail".into(), stale);
    Ok(Resp::json(status, &Json::Object(data)))
}

/// `type(e).__name__` of what `requests` would raise for this failure.
fn requests_error_name(e: &reqwest::Error) -> &'static str {
    if e.is_timeout() {
        if e.is_connect() {
            "ConnectTimeout"
        } else {
            "ReadTimeout"
        }
    } else if e.is_connect() || e.is_request() {
        "ConnectionError"
    } else if e.is_builder() {
        "InvalidURL"
    } else if e.is_body() || e.is_decode() {
        "ChunkedEncodingError"
    } else {
        "RequestException"
    }
}

/// The `models` names from Ollama's /api/tags payload, or the Python exception name.
fn model_names(payload: &Json) -> std::result::Result<Vec<Json>, &'static str> {
    let Json::Object(obj) = payload else {
        return Err("AttributeError");
    };
    match obj.get("models") {
        None => Ok(Vec::new()),
        Some(Json::Array(items)) => items
            .iter()
            .map(|m| {
                m.as_object()
                    .map(|o| o.get("name").cloned().unwrap_or(Json::Null))
                    .ok_or("AttributeError")
            })
            .collect(),
        Some(Json::Object(keys)) if keys.is_empty() => Ok(Vec::new()),
        Some(Json::String(s)) if s.is_empty() => Ok(Vec::new()),
        Some(Json::Object(_)) | Some(Json::String(_)) => Err("AttributeError"),
        Some(_) => Err("TypeError"),
    }
}

async fn llm_probe(host: &str) -> std::result::Result<Vec<Json>, &'static str> {
    let url = format!("{host}/api/tags");
    let Some((scheme, _)) = url.split_once("://") else {
        return Err("MissingSchema");
    };
    if !scheme.eq_ignore_ascii_case("http") && !scheme.eq_ignore_ascii_case("https") {
        return Err("InvalidSchema");
    }
    let client = crate::netutil::http_client(false)
        .connect_timeout(std::time::Duration::from_secs(5))
        .read_timeout(std::time::Duration::from_secs(5))
        .build()
        .map_err(|_| "RequestException")?;
    let resp = client
        .get(&url)
        .send()
        .await
        .map_err(|e| requests_error_name(&e))?;
    if resp.status().is_client_error() || resp.status().is_server_error() {
        return Err("HTTPError");
    }
    let body = resp.bytes().await.map_err(|e| requests_error_name(&e))?;
    let payload = std::str::from_utf8(&body)
        .ok()
        .and_then(|t| crate::pyjson::loads(t).ok())
        .ok_or("JSONDecodeError")?;
    model_names(&payload)
}

/// `_get_llm_health` for /health/llm and /api/health/llm.
pub async fn health_llm(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let host = std::env::var("OLLAMA_HOST").unwrap_or_else(|_| "http://hookwise-llm:11434".into());
    let t0 = Instant::now();
    let result = llm_probe(&host).await;
    let ms = super::dashboard::round_int(t0.elapsed().as_secs_f64() * 1000.0);
    let body = match result {
        Ok(models) => {
            let model = models.first().cloned().unwrap_or(json!("unknown"));
            json!({"status": "ok", "models": models, "model": model, "response_ms": ms})
        }
        Err(name) => {
            tracing::warn!("LLM health check failed: {name}");
            json!({"status": "error", "error": name, "response_ms": ms})
        }
    };
    Ok(Resp::json(200, &body))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn go_floats() {
        assert_eq!(float_to_go(1.0), "1.0");
        assert_eq!(float_to_go(0.0), "0.0");
        assert_eq!(float_to_go(1048576.0), "1.048576e+06");
        assert_eq!(float_to_go(1000000.0), "1e+06");
        assert_eq!(float_to_go(1764531191.25), "1.76453119125e+09");
        assert_eq!(float_to_go(123456.5), "123456.5");
    }

    #[test]
    fn exposition_lines() {
        let labels = vec![
            ("status", "queued".to_string()),
            ("config_name", "Alpha \"up\"".to_string()),
        ];
        assert_eq!(
            sample("x_total", &labels, 2.0),
            "x_total{config_name=\"Alpha \\\"up\\\"\",status=\"queued\"} 2.0\n"
        );
    }

    #[test]
    fn llm_payload_shapes() {
        assert_eq!(model_names(&json!({})), Ok(vec![]));
        assert_eq!(
            model_names(&json!({"models": [{"name": "a"}, {}]})),
            Ok(vec![json!("a"), Json::Null])
        );
        assert_eq!(model_names(&json!([])), Err("AttributeError"));
        assert_eq!(model_names(&json!({"models": null})), Err("TypeError"));
        assert_eq!(
            model_names(&json!({"models": ["x"]})),
            Err("AttributeError")
        );
    }

    #[test]
    fn stale_status() {
        let now = chrono::DateTime::parse_from_rfc3339("2026-01-01T00:10:00Z")
            .unwrap()
            .with_timezone(&chrono::Utc);
        assert_eq!(last_run_status(None, now)["state"], "unknown");
        let v = last_run_status(
            Some(
                r#"{"finished_at": "2026-01-01T00:05:00+00:00", "status": "ok", "checked": 3}"#
                    .into(),
            ),
            now,
        );
        assert_eq!(v["state"], "ok");
        assert_eq!(v["age_seconds"], 300);
        assert_eq!(v["finished_at"], "2026-01-01T00:05:00+00:00");
        assert_eq!(
            last_run_status(Some("[1]".into()), now)["message"],
            "The last timeout check summary is unreadable."
        );
    }
}
