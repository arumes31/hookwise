//! Dashboard pages (routes.py: index, webhooks, webhook_detail, webhook_detail_json, favicon_ico).
//! The JSON APIs live in `dashboard_api.rs`, metrics/health in `ops.rs`, static files in
//! `static_files.rs`; this module dispatches all of them.

use std::collections::{BTreeMap, HashMap};

use chrono::{DateTime, Duration, NaiveDate, Utc};
use minijinja::value::Value;
use serde_json::{Map, Value as Json, json};

use super::{dashboard_api, ops, static_files};
use crate::db::{self, Cell, Rec};
use crate::templates::PyDateTime;
use crate::web::{Ctx, Fail, Resp, Result};

/// The endpoints this module answers; None for any other endpoint.
pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Option<Result<Resp>> {
    Some(match endpoint {
        "main.index" => index(cx).await,
        "main.webhooks" => webhooks(cx).await,
        "main.webhook_detail" => webhook_detail(cx).await,
        "main.webhook_detail_json" => webhook_detail_json(cx).await,
        "main.favicon_ico" => favicon_ico(cx).await,
        "main.dashboard_overview" => dashboard_api::overview(cx).await,
        "main.dashboard_analytics" => dashboard_api::analytics(cx).await,
        "main.dashboard_preferences" => dashboard_api::preferences(cx).await,
        "main.activity_stream" => dashboard_api::activity_stream(cx).await,
        "main.get_activity_history" => dashboard_api::activity_history(cx).await,
        "main.activity_annotation" => dashboard_api::activity_annotation(cx).await,
        "main.endpoint_summary" => dashboard_api::endpoint_summary(cx).await,
        "main.get_stats" => dashboard_api::get_stats(cx).await,
        "main.get_stats_history" => dashboard_api::get_stats_history(cx).await,
        "main.metrics" => ops::metrics(cx).await,
        "main.health_services" => ops::health_services(cx).await,
        "main.health_llm" | "main.api_health_llm" => ops::health_llm(cx).await,
        "static" => static_files::send_static_file(cx).await,
        _ => return None,
    })
}

/// `_get_aggregated_counts`: per config, per status (dlq counted as failed), in row order.
async fn aggregated_counts(
    cx: &Ctx,
    since: Option<DateTime<Utc>>,
) -> Result<HashMap<String, Vec<(String, i64)>>> {
    let rows = match since {
        Some(t) => {
            db::all(
                &cx.app.db,
                sqlx::query(
                    "SELECT webhook_log.config_id, webhook_log.status, count(webhook_log.id) AS n FROM webhook_log \
                     WHERE webhook_log.created_at >= $1 GROUP BY webhook_log.config_id, webhook_log.status",
                )
                .bind(t.naive_utc()),
            )
            .await?
        }
        None => {
            db::all(
                &cx.app.db,
                sqlx::query(
                    "SELECT webhook_log.config_id, webhook_log.status, count(webhook_log.id) AS n FROM webhook_log \
                     GROUP BY webhook_log.config_id, webhook_log.status",
                ),
            )
            .await?
        }
    };
    let mut counts: HashMap<String, Vec<(String, i64)>> = HashMap::new();
    for r in rows {
        let status = r.str_or("status", "");
        let status = if status == "dlq" {
            "failed".to_string()
        } else {
            status
        };
        let entry = counts.entry(r.str_or("config_id", "")).or_default();
        let n = r.i("n").unwrap_or(0);
        match entry.iter_mut().find(|(s, _)| *s == status) {
            Some(slot) => slot.1 += n,
            None => entry.push((status, n)),
        }
    }
    Ok(counts)
}

fn counts_value(counts: &HashMap<String, Vec<(String, i64)>>) -> Value {
    let map: BTreeMap<String, Value> = counts
        .iter()
        .map(|(k, v)| {
            (
                k.clone(),
                Value::from_pairs(v.iter().map(|(s, n)| (s.clone(), Value::from(*n)))),
            )
        })
        .collect();
    Value::from(map)
}

/// `_get_latest_log_info`: last status and error per config (later rows overwrite earlier).
async fn latest_log_info(
    cx: &Ctx,
) -> Result<(HashMap<String, String>, HashMap<String, Option<String>>)> {
    let rows = db::all(
        &cx.app.db,
        sqlx::query(
            "SELECT webhook_log.config_id, webhook_log.status, webhook_log.error_message FROM webhook_log \
             JOIN (SELECT webhook_log.config_id AS config_id, max(webhook_log.created_at) AS max_created FROM webhook_log \
             GROUP BY webhook_log.config_id) AS anon_1 \
             ON webhook_log.config_id = anon_1.config_id AND webhook_log.created_at = anon_1.max_created",
        ),
    )
    .await?;
    let (mut statuses, mut errors) = (HashMap::new(), HashMap::new());
    for r in rows {
        let status = r.str_or("status", "");
        let status = if status == "dlq" {
            "failed".to_string()
        } else {
            status
        };
        let cid = r.str_or("config_id", "");
        errors.insert(
            cid.clone(),
            if status == "failed" {
                r.s("error_message").map(str::to_string)
            } else {
                None
            },
        );
        statuses.insert(cid, status);
    }
    Ok((statuses, errors))
}

/// `_get_sparkline_data`: events per day for the last seven UTC days, oldest first.
async fn sparklines(cx: &Ctx, configs: &[Rec]) -> Result<BTreeMap<String, Vec<i64>>> {
    let today = Utc::now().date_naive();
    let rows = db::all(
        &cx.app.db,
        sqlx::query(
            "SELECT webhook_log.config_id, date(webhook_log.created_at) AS day, count(webhook_log.id) AS n FROM webhook_log \
             WHERE date(webhook_log.created_at) >= $1 GROUP BY webhook_log.config_id, date(webhook_log.created_at)",
        )
        .bind(today - Duration::days(7)),
    )
    .await?;
    let mut spark: HashMap<(String, String), i64> = HashMap::new();
    for r in rows {
        spark.insert(
            (r.str_or("config_id", ""), r.str_or("day", "")),
            r.i("n").unwrap_or(0),
        );
    }
    let mut out = BTreeMap::new();
    for c in configs {
        let days: Vec<i64> = (0..7)
            .rev()
            .map(|i: i64| {
                let day: NaiveDate = today - Duration::days(i);
                spark.get(&(c.id(), day.to_string())).copied().unwrap_or(0)
            })
            .collect();
        out.insert(c.id(), days);
    }
    Ok(out)
}

/// `_get_next_stale_times` (aware datetimes).
fn next_stale_times(configs: &[Rec]) -> BTreeMap<String, DateTime<Utc>> {
    let mut out = BTreeMap::new();
    for c in configs {
        if !c.b("timeout_alerts_enabled") {
            continue;
        }
        let Some(last) = c.ts("last_seen_at").or_else(|| c.ts("created_at")) else {
            continue;
        };
        let delta = Duration::hours(c.i("timeout_hours").filter(|h| *h != 0).unwrap_or(24));
        let from_seen = last + delta;
        let at = match c.ts("last_stale_alert_at") {
            Some(alert) => from_seen.max(alert + delta),
            None => from_seen,
        };
        out.insert(c.id(), at);
    }
    out
}

/// `_dashboard_context`.
async fn dashboard_context(cx: &mut Ctx) -> Result<Vec<(&'static str, Value)>> {
    let all = db::all(
        &cx.app.db,
        sqlx::query("SELECT * FROM webhook_config ORDER BY webhook_config.is_pinned DESC, webhook_config.display_order ASC, webhook_config.created_at DESC"),
    )
    .await?;
    let (configs, archived): (Vec<Rec>, Vec<Rec>) = all
        .into_iter()
        .partition(|c| c.get("archived_at").is_null());
    let mut counts = aggregated_counts(cx, Some(Utc::now() - Duration::hours(24))).await?;
    let mut total_counts = aggregated_counts(cx, None).await?;
    let (mut last_statuses, mut last_errors) = latest_log_info(cx).await?;
    let spark = sparklines(cx, &configs).await?;
    let stale = next_stale_times(&configs);
    let zero = || {
        vec![
            ("processed".to_string(), 0),
            ("failed".to_string(), 0),
            ("skipped".to_string(), 0),
        ]
    };
    for c in &configs {
        counts.entry(c.id()).or_insert_with(zero);
        total_counts.entry(c.id()).or_insert_with(zero);
        last_statuses.entry(c.id()).or_insert_with(|| "none".into());
        last_errors.entry(c.id()).or_insert(None);
    }
    let live: Vec<&Rec> = configs.iter().filter(|c| !c.b("is_draft")).collect();
    let events_24h: i64 = live
        .iter()
        .map(|c| {
            counts
                .get(&c.id())
                .map_or(0, |v| v.iter().map(|(_, n)| n).sum())
        })
        .sum();
    let failed_24h: i64 = live
        .iter()
        .map(|c| {
            counts
                .get(&c.id())
                .and_then(|v| v.iter().find(|(s, _)| s == "failed"))
                .map_or(0, |(_, n)| *n)
        })
        .sum();
    let kpis = Value::from_pairs([
        ("total_endpoints", Value::from(live.len())),
        (
            "active_endpoints",
            Value::from(live.iter().filter(|c| c.b("is_enabled")).count()),
        ),
        ("events_24h", Value::from(events_24h)),
        ("failed_24h", Value::from(failed_24h)),
    ]);
    let stale_value: BTreeMap<String, Value> = stale
        .into_iter()
        .map(|(k, v)| (k, PyDateTime::utc(v)))
        .collect();
    Ok(vec![
        ("configs", db::values(&configs)),
        ("counts", counts_value(&counts)),
        ("total_counts", counts_value(&total_counts)),
        (
            "last_statuses",
            crate::templates::from_serialize(&last_statuses),
        ),
        (
            "last_errors",
            crate::templates::from_serialize(&last_errors),
        ),
        ("sparklines", crate::templates::from_serialize(&spark)),
        ("next_stale_times", Value::from(stale_value)),
        ("dashboard_kpis", kpis),
        ("base_url", Value::from(cx.base_url())),
        (
            "debug_mode",
            Value::from(
                std::env::var("DEBUG_MODE")
                    .unwrap_or_else(|_| "false".into())
                    .to_lowercase()
                    == "true",
            ),
        ),
        ("archived_configs", db::values(&archived)),
    ])
}

pub async fn index(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let ctx = dashboard_context(cx).await?;
    crate::web::render_page(cx, 200, "index.html", ctx).await
}

pub async fn webhooks(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let ctx = dashboard_context(cx).await?;
    crate::web::render_page(cx, 200, "webhooks.html", ctx).await
}

async fn config_or_404(cx: &Ctx, id: &str) -> Result<Rec> {
    db::one(
        &cx.app.db,
        sqlx::query("SELECT * FROM webhook_config WHERE webhook_config.id = $1").bind(id),
    )
    .await?
    .ok_or(Fail::Abort(404))
}

pub async fn webhook_detail(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let id = cx.view_arg("config_id").to_string();
    config_or_404(cx, &id).await?;
    Ok(Resp::redirect(
        &crate::routes::url("main.webhooks", &[("detail", &id)]),
        302,
    ))
}

/// Python `round(x)` to an int (ties to even).
pub fn round_int(x: f64) -> i64 {
    x.round_ties_even() as i64
}

pub async fn webhook_detail_json(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let id = cx.view_arg("config_id").to_string();
    let config = config_or_404(cx, &id).await?;
    let base_url = cx.base_url();
    let mut logs = db::all(
        &cx.app.db,
        sqlx::query("SELECT * FROM webhook_log WHERE webhook_log.config_id = $1 ORDER BY webhook_log.created_at DESC LIMIT 40").bind(&id),
    )
    .await?;
    logs.reverse();
    let ms: Vec<i64> = logs
        .iter()
        .map(|l| round_int(l.f("processing_time").unwrap_or(0.0) * 1000.0))
        .collect();
    let since = (Utc::now() - Duration::hours(24)).naive_utc();
    let count = |statuses: &'static [&'static str]| {
        let id = id.clone();
        let db = cx.app.db.clone();
        async move {
            let n: i64 = sqlx::query_scalar(
                "SELECT count(*) FROM webhook_log WHERE webhook_log.config_id = $1 AND webhook_log.created_at >= $2 AND webhook_log.status = ANY($3)",
            )
            .bind(id)
            .bind(since)
            .bind(statuses.iter().map(|s| s.to_string()).collect::<Vec<_>>())
            .fetch_one(&db)
            .await?;
            Ok::<i64, Fail>(n)
        }
    };
    let events24 = count(&["processed", "failed", "skipped", "dlq", "queued"]).await?;
    let failed24 = count(&["failed", "dlq"]).await?;
    let mut sorted = ms.clone();
    sorted.sort();
    if sorted.is_empty() {
        sorted.push(0);
    }
    let p95 = sorted[(sorted.len() - 1).min((sorted.len() as f64 * 0.95) as usize)];
    let avg = if ms.is_empty() {
        0
    } else {
        round_int(ms.iter().sum::<i64>() as f64 / ms.len() as f64)
    };
    let bad = |l: &Rec| matches!(l.s("status"), Some("failed") | Some("dlq"));
    let latencies: Vec<Json> = ms
        .iter()
        .zip(&logs)
        .map(|(m, l)| json!({"ms": m, "ok": !bad(l)}))
        .collect();
    let deliveries: Vec<Json> = logs
        .iter()
        .rev()
        .take(8)
        .map(|l| {
            let ts = match l.get("created_at") {
                Cell::Ts(t) => format!("{}Z", crate::templates::isoformat(t, false, 'T')),
                c => c.to_json().as_str().unwrap_or("").to_string(),
            };
            json!({
                "ts": ts,
                "status": l.get("status").to_json(),
                "ms": round_int(l.f("processing_time").unwrap_or(0.0) * 1000.0),
                "request_id": l.get("request_id").to_json(),
            })
        })
        .collect();
    let py = |c: &Cell| match c {
        Cell::Null => "None".to_string(),
        Cell::Str(s) => s.clone(),
        other => crate::templates::py_str(&other.to_value()),
    };
    let mut stats = Map::new();
    stats.insert("events24".into(), json!(events24));
    stats.insert("failed24".into(), json!(failed24));
    stats.insert("avg_ms".into(), json!(avg));
    stats.insert("p95_ms".into(), json!(p95));
    Ok(Resp::json(
        200,
        &json!({
            "id": config.id(),
            "name": config.get("name").to_json(),
            "url": format!("{base_url}/w/{}", config.id()),
            "board": config.s("board").filter(|b| !b.is_empty()).unwrap_or("Default"),
            "trigger": format!("{} = {}", py(config.get("trigger_field")), py(config.get("open_value"))),
            "is_enabled": config.b("is_enabled"),
            "is_pinned": config.b("is_pinned"),
            "archived": !config.get("archived_at").is_null(),
            "stats": stats,
            "latenzen": latencies,
            "deliveries": deliveries,
        }),
    ))
}

pub async fn favicon_ico(cx: &mut Ctx) -> Result<Resp> {
    static_files::send_from_static(cx, "img/favicon-hook-cyan-32.png", Some("image/png")).await
}
