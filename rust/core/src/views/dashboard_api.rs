//! Dashboard JSON APIs: dashboard_api.py (overview, analytics, preferences), activity_api.py
//! (stream, annotations), endpoint_summary.py and api.py (activity history, stats).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::str::FromStr;

use chrono::{DateTime, Datelike, Duration, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use serde_json::{Map, Value as Json, json};

use crate::db::{self, Cell, Rec};
use crate::templates::{isoformat, py_round};
use crate::user_sessions::float_json;
use crate::web::{Ctx, Fail, Resp, Result};

const KPI_KEYS: &[&str] = &[
    "total_endpoints",
    "active_endpoints",
    "total_events",
    "processed_events",
    "success_rate",
    "average_latency",
    "dead_letter_queue",
    "skipped_no_action",
    "failed_events",
    "failing_endpoints",
    "stale_endpoints",
];

// ---------------------------------------------------------------- Python helpers

/// `datetime.fromisoformat` (dates, times with optional fraction, Z/offsets): the naive local
/// value and the UTC offset in seconds when one was given.
pub fn fromisoformat(s: &str) -> Option<(NaiveDateTime, Option<i32>)> {
    let b = s.as_bytes();
    let num = |from: usize, len: usize| -> Option<u32> {
        let part = s.get(from..from + len)?;
        part.bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| part.parse().ok())?
    };
    let (date, rest) = if b.len() >= 10 && b[4] == b'-' && b[7] == b'-' {
        (
            NaiveDate::from_ymd_opt(num(0, 4)? as i32, num(5, 2)?, num(8, 2)?)?,
            10,
        )
    } else if b.len() >= 8 && b[..8].iter().all(u8::is_ascii_digit) {
        (
            NaiveDate::from_ymd_opt(num(0, 4)? as i32, num(4, 2)?, num(6, 2)?)?,
            8,
        )
    } else {
        return None;
    };
    if rest == b.len() {
        return Some((date.and_time(NaiveTime::MIN), None));
    }
    // Any single character separates date and time.
    let sep_len = s[rest..].chars().next()?.len_utf8();
    let t = &s[rest + sep_len..];
    let tz_at = t.find(['Z', '+', '-']).unwrap_or(t.len());
    let (time_part, tz_part) = t.split_at(tz_at);
    let time = parse_time(time_part)?;
    let offset = if tz_part.is_empty() {
        None
    } else {
        Some(parse_offset(tz_part)?)
    };
    Some((date.and_time(time), offset))
}

fn parse_time(t: &str) -> Option<NaiveTime> {
    let (main, frac) = match t.find(['.', ',']) {
        Some(i) => (&t[..i], Some(&t[i + 1..])),
        None => (t, None),
    };
    let digits: String = main.chars().filter(|c| *c != ':').collect();
    let colons = main.contains(':');
    if !digits.bytes().all(|c| c.is_ascii_digit()) || ![2, 4, 6].contains(&digits.len()) {
        return None;
    }
    if colons && main.len() != digits.len() + digits.len() / 2 - 1 {
        return None;
    }
    let field = |i: usize| digits.get(i..i + 2).map_or(Some(0), |p| p.parse().ok());
    let micros = match frac {
        Some(f) if !f.is_empty() && f.bytes().all(|c| c.is_ascii_digit()) && digits.len() == 6 => {
            let mut f6: String = f.chars().take(6).collect();
            while f6.len() < 6 {
                f6.push('0');
            }
            f6.parse().ok()?
        }
        Some(_) => return None,
        None => 0,
    };
    NaiveTime::from_hms_micro_opt(field(0)?, field(2)?, field(4)?, micros)
}

fn parse_offset(tz: &str) -> Option<i32> {
    if tz == "Z" {
        return Some(0);
    }
    let sign = match tz.as_bytes().first()? {
        b'+' => 1,
        b'-' => -1,
        _ => return None,
    };
    let t = parse_time(&tz[1..])?;
    Some(sign * (t.num_seconds_from_midnight_i32()))
}

trait SecondsI32 {
    fn num_seconds_from_midnight_i32(&self) -> i32;
}

impl SecondsI32 for NaiveTime {
    fn num_seconds_from_midnight_i32(&self) -> i32 {
        use chrono::Timelike;
        self.num_seconds_from_midnight() as i32
    }
}

/// `datetime.isoformat()` of an aware value with the given UTC offset.
pub fn isoformat_offset(dt: &NaiveDateTime, offset: i32) -> String {
    let mut s = isoformat(dt, false, 'T');
    let sign = if offset < 0 { '-' } else { '+' };
    let o = offset.abs();
    s.push_str(&format!("{sign}{:02}:{:02}", o / 3600, (o % 3600) / 60));
    if o % 60 != 0 {
        s.push_str(&format!(":{:02}", o % 60));
    }
    s
}

fn utc_iso(t: DateTime<Utc>) -> String {
    isoformat(&t.naive_utc(), true, 'T')
}

/// Python `int(str)` for a query argument.
pub fn py_int(s: &str) -> Option<i64> {
    let t = s.trim();
    let (neg, digits) = match t.as_bytes().first()? {
        b'-' => (true, &t[1..]),
        b'+' => (false, &t[1..]),
        _ => (false, t),
    };
    if digits.is_empty()
        || digits.starts_with('_')
        || digits.ends_with('_')
        || digits.contains("__")
    {
        return None;
    }
    let clean: String = digits.chars().filter(|c| *c != '_').collect();
    if !clean.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let v: i64 = clean.parse().ok()?;
    Some(if neg { -v } else { v })
}

/// Python `str()` of a decoded JSON value.
pub fn py_str_json(v: &Json) -> String {
    match v {
        Json::String(s) => s.clone(),
        other => py_repr_json(other),
    }
}

fn py_repr_json(v: &Json) -> String {
    match v {
        Json::Null => "None".into(),
        Json::Bool(b) => {
            if *b {
                "True".into()
            } else {
                "False".into()
            }
        }
        Json::Number(n) => crate::pyjson::number(n),
        Json::String(s) => crate::pyrepr::repr_str(s),
        Json::Array(items) => format!(
            "[{}]",
            items
                .iter()
                .map(py_repr_json)
                .collect::<Vec<_>>()
                .join(", ")
        ),
        Json::Object(m) => format!(
            "{{{}}}",
            m.iter()
                .map(|(k, v)| format!("{}: {}", crate::pyrepr::repr_str(k), py_repr_json(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

/// Python truthiness of a JSON value.
fn truthy(v: &Json) -> bool {
    match v {
        Json::Null => false,
        Json::Bool(b) => *b,
        Json::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        Json::String(s) => !s.is_empty(),
        Json::Array(a) => !a.is_empty(),
        Json::Object(o) => !o.is_empty(),
    }
}

/// `request.get_json(silent=True) or {}`; a truthy non-object body makes `.get` raise (500).
fn json_body(cx: &Ctx) -> Result<Map<String, Json>> {
    match cx.json_silent() {
        Some(Json::Object(m)) => Ok(m),
        Some(v) if truthy(&v) => Err(Fail::Error(anyhow::anyhow!(
            "'{}' object has no attribute 'get'",
            json_type(&v)
        ))),
        _ => Ok(Map::new()),
    }
}

fn json_type(v: &Json) -> &'static str {
    match v {
        Json::Array(_) => "list",
        Json::String(_) => "str",
        Json::Bool(_) => "bool",
        Json::Number(n) if n.is_f64() => "float",
        Json::Number(_) => "int",
        _ => "NoneType",
    }
}

/// `str(session["user_id"])`.
fn session_user_id(cx: &mut Ctx) -> String {
    cx.session
        .get("user_id")
        .map(py_str_json)
        .unwrap_or_else(|| "None".into())
}

const SENSITIVE: &[&str] = &[
    "password",
    "secret",
    "token",
    "key",
    "auth",
    "authorization",
    "bearer",
];

/// utils.mask_secrets.
pub fn mask_secrets(v: &Json) -> Json {
    match v {
        Json::Array(items) => Json::Array(items.iter().map(mask_secrets).collect()),
        Json::Object(m) => Json::Object(
            m.iter()
                .map(|(k, v)| {
                    let lower = k.to_lowercase();
                    let masked = if SENSITIVE.iter().any(|s| lower.contains(s)) {
                        json!("***")
                    } else if v.is_object() || v.is_array() {
                        mask_secrets(v)
                    } else {
                        v.clone()
                    };
                    (k.clone(), masked)
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

/// math.fsum (Shewchuk partials).
fn fsum(values: &[f64]) -> f64 {
    let mut partials: Vec<f64> = Vec::new();
    for &x0 in values {
        let mut x = x0;
        let mut i = 0;
        for j in 0..partials.len() {
            let mut y = partials[j];
            if x.abs() < y.abs() {
                std::mem::swap(&mut x, &mut y);
            }
            let hi = x + y;
            let lo = y - (hi - x);
            if lo != 0.0 {
                partials[i] = lo;
                i += 1;
            }
            x = hi;
        }
        partials.truncate(i);
        partials.push(x);
    }
    let mut hi = 0.0;
    if let Some(mut n) = partials.len().checked_sub(1) {
        hi = partials[n];
        let mut lo = 0.0;
        while n > 0 {
            n -= 1;
            let x = hi;
            let y = partials[n];
            hi = x + y;
            let yr = hi - x;
            lo = y - yr;
            if lo != 0.0 {
                break;
            }
        }
        if n > 0 && ((lo < 0.0 && partials[n - 1] < 0.0) || (lo > 0.0 && partials[n - 1] > 0.0)) {
            let y = lo * 2.0;
            let x = hi + y;
            if y == x - hi {
                hi = x;
            }
        }
    }
    hi
}

/// statistics.mean of floats: the exact sum divided by n, rounded once (Python uses Fractions).
/// The quotient of the rounded sum is corrected by the exact remainder (sum - q*n) / n.
fn mean(values: &[f64]) -> f64 {
    let n = values.len() as f64;
    let q = fsum(values) / n;
    let p_hi = q * n;
    let p_lo = q.mul_add(n, -p_hi);
    let mut rest = values.to_vec();
    rest.extend([-p_hi, -p_lo]);
    q + fsum(&rest) / n
}

/// Builtin `sum()` of floats (CPython 3.12+ Neumaier compensation), starting from int 0.
fn py_sum(values: &[f64]) -> f64 {
    let (mut f, mut c) = (0.0f64, 0.0f64);
    for &x in values {
        let t = f + x;
        if f.abs() >= x.abs() {
            c += (f - t) + x
        } else {
            c += (x - t) + f
        }
        f = t;
    }
    if c != 0.0 && c.is_finite() { f + c } else { f }
}

/// `_percentile`.
fn percentile(values: &[f64], percent: i64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let mut ordered = values.to_vec();
    ordered.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let index = ((ordered.len() - 1) as i64 * percent) as f64 / 100.0;
    let (lower, upper) = (index.floor() as usize, index.ceil() as usize);
    if lower == upper {
        return py_round(ordered[lower], 3);
    }
    py_round(
        ordered[lower] + (ordered[upper] - ordered[lower]) * (index - lower as f64),
        3,
    )
}

/// mean(xs) + 2 * population std, as `_analytics` computes its anomaly thresholds.
fn threshold(xs: &[f64], ints: bool) -> f64 {
    if xs.len() <= 1 {
        return f64::INFINITY;
    }
    let n = xs.len() as f64;
    let m = if ints {
        xs.iter().sum::<f64>() / n
    } else {
        mean(xs)
    };
    let var = if ints && m.fract() == 0.0 {
        // mean() of ints is an int when exact: the squares stay ints, summed exactly.
        xs.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / n
    } else {
        py_sum(&xs.iter().map(|x| (x - m).powi(2)).collect::<Vec<_>>()) / n
    };
    m + 2.0 * var.powf(0.5)
}

fn zone(name: &str) -> Option<chrono_tz::Tz> {
    // shortcut: chrono-tz's IANA database stands in for the system tzdata ZoneInfo reads; names
    // only the system has (posix/..., right/..., localtime) are refused.
    chrono_tz::Tz::from_str(name).ok()
}

// ---------------------------------------------------------------- dashboard_api.py

const BASE_LOGS: &str = "FROM webhook_log JOIN webhook_config ON webhook_config.id = webhook_log.config_id \
     WHERE webhook_config.is_draft IS false AND webhook_log.created_at >= $1 AND webhook_log.created_at < $2";

/// `_parse_window`.
fn parse_window(cx: &Ctx) -> std::result::Result<(DateTime<Utc>, DateTime<Utc>, String), ()> {
    let now = Utc::now();
    let range = cx.arg("range").unwrap_or("24h").to_string();
    let span = match range.as_str() {
        "24h" => Some(Duration::hours(24)),
        "7d" => Some(Duration::days(7)),
        "30d" => Some(Duration::days(30)),
        "90d" => Some(Duration::days(90)),
        _ => None,
    };
    if let Some(span) = span {
        return Ok((now - span, now, range));
    }
    if range != "custom" {
        return Err(());
    }
    let parse = |k: &str| -> std::result::Result<DateTime<Utc>, ()> {
        let (naive, offset) =
            fromisoformat(&cx.arg(k).ok_or(())?.replace('Z', "+00:00")).ok_or(())?;
        Ok((naive - Duration::seconds(i64::from(offset.unwrap_or(0)))).and_utc())
    };
    let (start, end) = (parse("from")?, parse("to")?);
    if start >= end || end > now + Duration::minutes(1) || end - start > Duration::days(366) {
        return Err(());
    }
    Ok((start, end, "custom".into()))
}

async fn count(cx: &Ctx, sql: &str, start: DateTime<Utc>, end: DateTime<Utc>) -> Result<i64> {
    Ok(sqlx::query_scalar(sql)
        .bind(start.naive_utc())
        .bind(end.naive_utc())
        .fetch_one(&cx.app.db)
        .await?)
}

/// `_metric_values`.
async fn metric_values(
    cx: &Ctx,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<Map<String, Json>> {
    let c = |extra: &str| format!("SELECT count(*) {BASE_LOGS}{extra}");
    let total = count(cx, &c(""), start, end).await?;
    let processed = count(cx, &c(" AND webhook_log.status = 'processed'"), start, end).await?;
    let failures = count(
        cx,
        &c(" AND webhook_log.status IN ('failed', 'dlq')"),
        start,
        end,
    )
    .await?;
    let dlq = count(cx, &c(" AND webhook_log.status = 'dlq'"), start, end).await?;
    let skipped = count(cx, &c(" AND webhook_log.status = 'skipped'"), start, end).await?;
    let latency: Option<f64> =
        sqlx::query_scalar(&format!("SELECT avg(webhook_log.processing_time) {BASE_LOGS} AND webhook_log.processing_time IS NOT NULL"))
            .bind(start.naive_utc())
            .bind(end.naive_utc())
            .fetch_one(&cx.app.db)
            .await?;
    let latency = latency.filter(|l| *l != 0.0).unwrap_or(0.0);
    let mut m = Map::new();
    m.insert("total_events".into(), json!(total));
    m.insert("processed_events".into(), json!(processed));
    m.insert("successful_events".into(), json!(processed + skipped));
    let rate = if total != 0 {
        py_round((processed + skipped) as f64 / total as f64 * 100.0, 1)
    } else {
        100.0
    };
    m.insert("success_rate".into(), float_json(rate));
    m.insert("average_latency".into(), float_json(py_round(latency, 3)));
    m.insert("dead_letter_queue".into(), json!(dlq));
    m.insert("skipped_no_action".into(), json!(skipped));
    m.insert("failed_events".into(), json!(failures));
    Ok(m)
}

/// `_stale_config_ids`.
async fn stale_config_ids(cx: &Ctx, now: DateTime<Utc>) -> Result<Vec<String>> {
    let rows = db::all(
        &cx.app.db,
        sqlx::query(
            "SELECT * FROM webhook_config WHERE webhook_config.is_draft IS false AND webhook_config.timeout_alerts_enabled IS true \
             AND webhook_config.is_enabled IS true AND webhook_config.archived_at IS NULL",
        ),
    )
    .await?;
    Ok(rows
        .iter()
        .filter(|c| {
            let Some(seen) = c.ts("last_seen_at").or_else(|| c.ts("created_at")) else {
                return false;
            };
            let hours = c
                .i("timeout_hours")
                .filter(|h| *h != 0)
                .unwrap_or(24)
                .max(1);
            seen + Duration::hours(hours) <= now
        })
        .map(Rec::id)
        .collect())
}

fn number(v: &Json) -> f64 {
    v.as_f64().unwrap_or(0.0)
}

pub async fn overview(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let Ok((start, end, range)) = parse_window(cx) else {
        return Ok(Resp::json(
            400,
            &json!({"error": "Invalid dashboard range."}),
        ));
    };
    let mut current = metric_values(cx, start, end).await?;
    let previous = metric_values(cx, start - (end - start), start).await?;
    let configs = db::all(&cx.app.db, sqlx::query("SELECT * FROM webhook_config WHERE webhook_config.is_draft IS false AND webhook_config.archived_at IS NULL")).await?;
    let all_ids: Vec<String> = configs.iter().map(Rec::id).collect();
    let active_ids: Vec<String> = configs
        .iter()
        .filter(|c| c.b("is_enabled"))
        .map(Rec::id)
        .collect();
    let rows = db::all(
        &cx.app.db,
        sqlx::query(&format!(
            "SELECT webhook_log.config_id, webhook_log.status, webhook_log.processing_time {BASE_LOGS} \
             GROUP BY webhook_log.config_id, webhook_log.status, webhook_log.processing_time"
        ))
        .bind(start.naive_utc())
        .bind(end.naive_utc()),
    )
    .await?;
    let ids = |pred: &dyn Fn(&Rec) -> bool| -> Vec<String> {
        rows.iter()
            .filter(|r| pred(r))
            .map(|r| r.str_or("config_id", ""))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect()
    };
    let status_in = |r: &Rec, s: &[&str]| r.s("status").is_some_and(|x| s.contains(&x));
    let activity = ids(&|_| true);
    let processed = ids(&|r| status_in(r, &["processed"]));
    let failed = ids(&|r| status_in(r, &["failed", "dlq"]));
    let successful = ids(&|r| status_in(r, &["processed", "skipped"]));
    let skipped = ids(&|r| status_in(r, &["skipped"]));
    let dlq = ids(&|r| status_in(r, &["dlq"]));
    let latency = ids(&|r| !r.get("processing_time").is_null());
    let stale = stale_config_ids(cx, end).await?;
    current.insert("total_endpoints".into(), json!(all_ids.len()));
    current.insert("active_endpoints".into(), json!(active_ids.len()));
    current.insert("failing_endpoints".into(), json!(failed.len()));
    current.insert("stale_endpoints".into(), json!(stale.len()));
    let mut deltas = Map::new();
    for key in [
        "total_events",
        "processed_events",
        "success_rate",
        "average_latency",
        "dead_letter_queue",
        "skipped_no_action",
        "failed_events",
    ] {
        let (old, new) = (number(&previous[key]), number(&current[key]));
        deltas.insert(
            key.into(),
            if old == 0.0 {
                Json::Null
            } else {
                float_json(py_round((new - old) / old * 100.0, 1))
            },
        );
    }
    Ok(Resp::json(
        200,
        &json!({
            "kpis": current,
            "deltas": deltas,
            "range": range,
            "from": utc_iso(start),
            "to": utc_iso(end),
            "updated_at": utc_iso(end),
            "filters": {
                "total_endpoints": all_ids,
                "active_endpoints": active_ids,
                "total_events": activity,
                "processed_events": processed,
                "success_rate": successful,
                "average_latency": latency,
                "dead_letter_queue": dlq,
                "skipped_no_action": skipped,
                "failed_events": failed,
                "failing_endpoints": failed,
                "stale_endpoints": stale,
            },
        }),
    ))
}

pub async fn analytics(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let tz_name = cx.arg("timezone").unwrap_or("UTC").to_string();
    let (Ok((start, end, range)), Some(tz)) = (parse_window(cx), zone(&tz_name)) else {
        return Ok(Resp::json(
            400,
            &json!({"error": "Invalid dashboard analytics parameters."}),
        ));
    };
    let logs = db::all(
        &cx.app.db,
        sqlx::query(&format!(
            "SELECT webhook_log.created_at, webhook_log.status, webhook_log.processing_time {BASE_LOGS} ORDER BY webhook_log.created_at ASC LIMIT 50001"
        ))
        .bind(start.naive_utc())
        .bind(end.naive_utc()),
    )
    .await?;
    if logs.len() > 50_000 {
        return Ok(Resp::json(
            413,
            &json!({"error": "This range contains too many events; choose a shorter range."}),
        ));
    }
    let mut buckets: BTreeMap<String, Vec<&Rec>> = BTreeMap::new();
    for log in &logs {
        let Some(at) = log.ts("created_at") else {
            continue;
        };
        buckets
            .entry(at.with_timezone(&tz).format("%Y-%m-%d").to_string())
            .or_default()
            .push(log);
    }
    struct Point {
        label: String,
        volume: i64,
        processed: i64,
        successful: i64,
        failed: i64,
        failure_rate: f64,
        average_latency: Option<f64>,
        p: [f64; 3],
    }
    let status_in = |r: &Rec, s: &[&str]| r.s("status").is_some_and(|x| s.contains(&x));
    let points: Vec<Point> = buckets
        .into_iter()
        .map(|(label, rows)| {
            let total = rows.len() as i64;
            let failed = rows
                .iter()
                .filter(|r| status_in(r, &["failed", "dlq"]))
                .count() as i64;
            let times: Vec<f64> = rows.iter().filter_map(|r| r.f("processing_time")).collect();
            Point {
                label,
                volume: total,
                processed: rows.iter().filter(|r| status_in(r, &["processed"])).count() as i64,
                successful: rows
                    .iter()
                    .filter(|r| status_in(r, &["processed", "skipped"]))
                    .count() as i64,
                failed,
                failure_rate: py_round(failed as f64 / total as f64 * 100.0, 1),
                average_latency: (!times.is_empty()).then(|| py_round(mean(&times), 3)),
                p: [
                    percentile(&times, 50),
                    percentile(&times, 95),
                    percentile(&times, 99),
                ],
            }
        })
        .collect();
    let volumes: Vec<f64> = points.iter().map(|p| p.volume as f64).collect();
    let rates: Vec<f64> = points.iter().map(|p| p.failure_rate).collect();
    let (volume_threshold, failure_threshold) =
        (threshold(&volumes, true), threshold(&rates, false));
    let max_volume = volumes.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let max_rate = rates.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
    let out: Vec<Json> = points
        .iter()
        .map(|p| {
            json!({
                "label": p.label,
                "volume": p.volume,
                "processed": p.processed,
                "successful": p.successful,
                "failed": p.failed,
                "failure_rate": float_json(p.failure_rate),
                "average_latency": p.average_latency.map_or(json!(0), float_json),
                "p50": float_json(p.p[0]),
                "p95": float_json(p.p[1]),
                "p99": float_json(p.p[2]),
                "anomaly": p.volume as f64 >= volume_threshold || p.failure_rate >= failure_threshold,
                "busiest": p.volume as f64 == max_volume,
                "highest_failure": p.failure_rate == max_rate && p.failed > 0,
            })
        })
        .collect();
    let endpoint_rows = db::all(
        &cx.app.db,
        sqlx::query(&format!(
            "SELECT webhook_log.config_id, webhook_config.name, count(webhook_log.id) AS n, \
             sum(CASE WHEN (webhook_log.status IN ('failed', 'dlq')) THEN 1 ELSE 0 END) AS failed {BASE_LOGS} \
             GROUP BY webhook_log.config_id, webhook_config.name ORDER BY count(webhook_log.id) DESC LIMIT 12"
        ))
        .bind(start.naive_utc())
        .bind(end.naive_utc()),
    )
    .await?;
    let activity: Vec<Json> = endpoint_rows
        .iter()
        .map(|r| json!({"id": r.get("config_id").to_json(), "name": r.get("name").to_json(), "processed": r.i("n").unwrap_or(0), "failed": r.i("failed").unwrap_or(0)}))
        .collect();
    Ok(Resp::json(
        200,
        &json!({"range": range, "timezone": tz_name, "points": out, "endpoint_activity": activity, "updated_at": utc_iso(end)}),
    ))
}

fn pref_defaults() -> Json {
    json!({
        "layout": [],
        "hidden": [],
        "compact": false,
        "interval": 30,
        "timezone": "UTC",
        "activity_buffer_size": 200,
        "browser_notifications_enabled": false,
        "sound_notifications_enabled": false,
    })
}

/// `value in {ints}` for a JSON value: Ok(Some(int)) when contained, Ok(None) when not, Err for
/// unhashable values (TypeError, a 500 in Python).
fn in_int_set(v: &Json, allowed: &[i64]) -> Result<Option<i64>> {
    let hit = |i: i64| allowed.contains(&i).then_some(i);
    Ok(match v {
        Json::Number(n) => match n.as_i64() {
            Some(i) => hit(i),
            None => n
                .as_f64()
                .filter(|f| f.fract() == 0.0 && f.abs() < 1e15)
                .and_then(|f| hit(f as i64)),
        },
        Json::Bool(b) => hit(i64::from(*b)),
        Json::Array(_) | Json::Object(_) => {
            return Err(Fail::Error(anyhow::anyhow!("unhashable type")));
        }
        _ => None,
    })
}

/// `set(items) - _KPI_KEYS` is empty (Err for unhashable items).
fn all_kpi_keys(items: &[Json]) -> Result<bool> {
    let mut ok = true;
    for i in items {
        match i {
            Json::Array(_) | Json::Object(_) => {
                return Err(Fail::Error(anyhow::anyhow!("unhashable type")));
            }
            Json::String(s) if KPI_KEYS.contains(&s.as_str()) => {}
            _ => ok = false,
        }
    }
    Ok(ok)
}

pub async fn preferences(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let user_id = session_user_id(cx);
    let row = db::one(
        &cx.app.db,
        sqlx::query("SELECT * FROM user_preference WHERE user_preference.user_id = $1 LIMIT 1")
            .bind(&user_id),
    )
    .await?;
    if cx.method == axum::http::Method::GET {
        let Some(row) = row else {
            return Ok(Resp::json(200, &pref_defaults()));
        };
        let parsed = (|| {
            let layout = crate::pyjson::loads(row.s("dashboard_layout").unwrap_or("[]")).ok()?;
            let hidden = crate::pyjson::loads(row.s("hidden_kpis").unwrap_or("[]")).ok()?;
            Some((layout, hidden))
        })();
        let (layout, hidden) = parsed.unwrap_or((json!([]), json!([])));
        return Ok(Resp::json(
            200,
            &json!({
                "layout": layout,
                "hidden": hidden,
                "compact": row.get("dashboard_compact_mode").to_json(),
                "interval": row.get("dashboard_refresh_interval").to_json(),
                "timezone": row.s("timezone").filter(|t| !t.is_empty()).unwrap_or("UTC"),
                "activity_buffer_size": row.get("activity_buffer_size").to_json(),
                "browser_notifications_enabled": row.get("browser_notifications_enabled").to_json(),
                "sound_notifications_enabled": row.get("sound_notifications_enabled").to_json(),
            }),
        ));
    }
    if cx.method == axum::http::Method::DELETE {
        if let Some(row) = row {
            sqlx::query("DELETE FROM user_preference WHERE user_preference.id = $1")
                .bind(row.id())
                .execute(&cx.app.db)
                .await?;
        }
        return Ok(Resp::json(200, &pref_defaults()));
    }
    let body = json_body(cx)?;
    let get = |k: &str, d: Json| body.get(k).cloned().unwrap_or(d);
    let (layout, hidden) = (get("layout", json!([])), get("hidden", json!([])));
    let (interval, buffer, tz_name) = (
        get("interval", json!(30)),
        get("activity_buffer_size", json!(200)),
        get("timezone", json!("UTC")),
    );
    let layout_ok = match &layout {
        Json::Array(items) => {
            all_kpi_keys(items)?
                && items
                    .iter()
                    .filter_map(Json::as_str)
                    .collect::<BTreeSet<_>>()
                    .len()
                    == items.len()
        }
        _ => false,
    };
    if !layout_ok {
        return Ok(Resp::json(400, &json!({"error": "Invalid KPI layout."})));
    }
    let hidden_ok = match &hidden {
        Json::Array(items) => all_kpi_keys(items)?,
        _ => false,
    };
    if !hidden_ok {
        return Ok(Resp::json(
            400,
            &json!({"error": "Invalid hidden KPI list."}),
        ));
    }
    let Some(interval_v) = in_int_set(&interval, &[0, 15, 30, 60, 300])? else {
        return Ok(Resp::json(
            400,
            &json!({"error": "Invalid refresh interval or activity buffer size."}),
        ));
    };
    let Some(buffer_v) = in_int_set(&buffer, &[100, 200, 500])? else {
        return Ok(Resp::json(
            400,
            &json!({"error": "Invalid refresh interval or activity buffer size."}),
        ));
    };
    let Some(tz_name) = tz_name
        .as_str()
        .filter(|t| zone(t).is_some())
        .map(str::to_string)
    else {
        return Ok(Resp::json(400, &json!({"error": "Invalid timezone."})));
    };
    let exists: Option<String> =
        sqlx::query_scalar("SELECT id FROM \"user\" WHERE \"user\".id = $1 LIMIT 1")
            .bind(&user_id)
            .fetch_optional(&cx.app.db)
            .await?;
    if exists.is_none() {
        return Ok(Resp::json(
            409,
            &json!({"error": "Preferences require a database-backed user."}),
        ));
    }
    // A JSON `false` passes the set check (False == 0) but cannot be stored in an integer column.
    if interval.is_boolean() || buffer.is_boolean() {
        return Err(Fail::Error(anyhow::anyhow!(
            "boolean value for an integer column"
        )));
    }
    let layout_text = crate::pyjson::dumps(&layout, crate::pyjson::DUMPS);
    let hidden_text = crate::pyjson::dumps(&hidden, crate::pyjson::DUMPS);
    let compact = truthy(&get("compact", json!(false)));
    let browser = truthy(&get("browser_notifications_enabled", json!(false)));
    let sound = truthy(&get("sound_notifications_enabled", json!(false)));
    let now = crate::models::now_naive();
    match row {
        None => {
            sqlx::query(
                "INSERT INTO user_preference (id, user_id, dashboard_layout, hidden_kpis, dashboard_compact_mode, dashboard_refresh_interval, \
                 timezone, activity_buffer_size, browser_notifications_enabled, sound_notifications_enabled, created_at, updated_at) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $11)",
            )
            .bind(crate::models::new_id())
            .bind(&user_id)
            .bind(&layout_text)
            .bind(&hidden_text)
            .bind(compact)
            .bind(interval_v as i32)
            .bind(&tz_name)
            .bind(buffer_v as i32)
            .bind(browser)
            .bind(sound)
            .bind(now)
            .execute(&cx.app.db)
            .await?;
        }
        Some(row) => {
            let unchanged = row.s("dashboard_layout") == Some(&layout_text)
                && row.s("hidden_kpis") == Some(&hidden_text)
                && row.opt_b("dashboard_compact_mode") == Some(compact)
                && row.i("dashboard_refresh_interval") == Some(interval_v)
                && row.s("timezone") == Some(&tz_name)
                && row.i("activity_buffer_size") == Some(buffer_v)
                && row.opt_b("browser_notifications_enabled") == Some(browser)
                && row.opt_b("sound_notifications_enabled") == Some(sound);
            // SQLAlchemy issues no UPDATE (and no updated_at bump) when nothing changed.
            if !unchanged {
                sqlx::query(
                    "UPDATE user_preference SET dashboard_layout = $2, hidden_kpis = $3, dashboard_compact_mode = $4, dashboard_refresh_interval = $5, \
                     timezone = $6, activity_buffer_size = $7, browser_notifications_enabled = $8, sound_notifications_enabled = $9, updated_at = $10 \
                     WHERE user_preference.id = $1",
                )
                .bind(row.id())
                .bind(&layout_text)
                .bind(&hidden_text)
                .bind(compact)
                .bind(interval_v as i32)
                .bind(&tz_name)
                .bind(buffer_v as i32)
                .bind(browser)
                .bind(sound)
                .bind(now)
                .execute(&cx.app.db)
                .await?;
            }
        }
    }
    Ok(Resp::json(200, &json!({"status": "saved"})))
}

// ---------------------------------------------------------------- activity_api.py

fn level(log: &Rec) -> &'static str {
    match (log.s("status"), log.s("action")) {
        (Some("failed") | Some("dlq"), _) => "danger",
        (Some("processed"), Some("create")) => "warning",
        (Some("processed"), Some("close")) => "success",
        _ => "info",
    }
}

/// Python `str.title()` for status words.
fn title(s: &str) -> String {
    let mut out = String::new();
    let mut prev_cased = false;
    for c in s.chars() {
        if prev_cased {
            out.extend(c.to_lowercase())
        } else {
            out.extend(c.to_uppercase())
        }
        prev_cased = c.is_alphabetic();
    }
    out
}

fn naive_as_utc_iso(c: &Cell) -> Json {
    match c {
        Cell::Ts(t) => json!(isoformat(t, true, 'T')),
        other => other.to_json(),
    }
}

/// `_entry`.
fn entry(log: &Rec, annotation: Option<&Rec>) -> Json {
    let status = log.str_or("status", "");
    let message = match log.s("error_message").filter(|m| !m.is_empty()) {
        Some(m) => m.to_string(),
        None => format!("{} webhook", title(&status)),
    };
    json!({
        "id": log.get("id").to_json(),
        "timestamp": naive_as_utc_iso(log.get("created_at")),
        "level": level(log),
        "status": log.get("status").to_json(),
        "action": log.s("action").filter(|a| !a.is_empty()).unwrap_or("none"),
        "config_id": log.get("config_id").to_json(),
        "config_name": log.get("config_name").to_json(),
        "board": log.get("config_board").to_json(),
        "request_id": log.get("request_id").to_json(),
        "message": message.chars().take(500).collect::<String>(),
        "ticket_id": log.get("ticket_id").to_json(),
        "annotation": annotation.map_or(Json::Null, |a| json!({"text": a.get("text").to_json(), "is_pinned": a.get("is_pinned").to_json()})),
    })
}

pub async fn activity_stream(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let limit = cx
        .arg("limit")
        .map_or(Some(100), py_int)
        .unwrap_or(100)
        .clamp(1, 250);
    let mut sql = String::from(
        "SELECT webhook_log.*, webhook_config.name AS config_name, webhook_config.board AS config_board FROM webhook_log \
         JOIN webhook_config ON webhook_config.id = webhook_log.config_id WHERE true",
    );
    let mut binds: Vec<String> = Vec::new();
    let arg = |k: &str| cx.arg(k).unwrap_or("").trim().to_string();
    let status = arg("status");
    if ["queued", "processed", "failed", "skipped", "dlq"].contains(&status.as_str()) {
        binds.push(status);
        sql.push_str(&format!(" AND webhook_log.status = ${}", binds.len()));
    }
    let action = arg("action");
    if ["create", "update", "close"].contains(&action.as_str()) {
        binds.push(action);
        sql.push_str(&format!(" AND webhook_log.action = ${}", binds.len()));
    }
    let endpoint_id = arg("endpoint_id");
    if !endpoint_id.is_empty() {
        binds.push(endpoint_id.chars().take(64).collect());
        sql.push_str(&format!(" AND webhook_log.config_id = ${}", binds.len()));
    }
    let board = arg("board");
    if !board.is_empty() {
        binds.push(board.chars().take(100).collect());
        sql.push_str(&format!(" AND webhook_config.board = ${}", binds.len()));
    }
    match arg("severity").as_str() {
        "failure" => sql.push_str(" AND webhook_log.status IN ('failed', 'dlq')"),
        "success" => sql.push_str(" AND webhook_log.status = 'processed'"),
        _ => {}
    }
    sql.push_str(&format!(
        " ORDER BY webhook_log.created_at DESC LIMIT {limit}"
    ));
    let mut q = sqlx::query(&sql);
    for b in &binds {
        q = q.bind(b);
    }
    let logs = db::all(&cx.app.db, q).await?;
    let mut annotations: HashMap<String, Rec> = HashMap::new();
    if !logs.is_empty() {
        let user_id = session_user_id(cx);
        let ids: Vec<String> = logs.iter().map(Rec::id).collect();
        for a in db::all(&cx.app.db, sqlx::query("SELECT * FROM event_annotation WHERE event_annotation.user_id = $1 AND event_annotation.log_id = ANY($2)").bind(user_id).bind(ids)).await? {
            annotations.insert(a.str_or("log_id", ""), a);
        }
    }
    let events: Vec<Json> = logs
        .iter()
        .map(|l| entry(l, annotations.get(&l.id())))
        .collect();
    Ok(Resp::json(
        200,
        &json!({"events": events, "generated_at": utc_iso(Utc::now()), "limit": limit}),
    ))
}

pub async fn activity_annotation(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let log_id = cx.view_arg("log_id").to_string();
    let exists: Option<String> =
        sqlx::query_scalar("SELECT id FROM webhook_log WHERE webhook_log.id = $1")
            .bind(&log_id)
            .fetch_optional(&cx.app.db)
            .await?;
    if exists.is_none() {
        return Err(Fail::Abort(404));
    }
    let user_id = session_user_id(cx);
    let annotation = db::one(
        &cx.app.db,
        sqlx::query("SELECT * FROM event_annotation WHERE event_annotation.user_id = $1 AND event_annotation.log_id = $2 LIMIT 1").bind(&user_id).bind(&log_id),
    )
    .await?;
    let delete = |a: &Rec| {
        sqlx::query("DELETE FROM event_annotation WHERE event_annotation.id = $1").bind(a.id())
    };
    if cx.method == axum::http::Method::DELETE {
        if let Some(a) = &annotation {
            delete(a).execute(&cx.app.db).await?;
        }
        return Ok(Resp::json(200, &json!({"status": "deleted"})));
    }
    let body = json_body(cx)?;
    let text = py_str_json(body.get("text").unwrap_or(&json!("")))
        .trim()
        .to_string();
    let pinned = body.get("is_pinned").cloned().unwrap_or(json!(false));
    let Json::Bool(pinned) = pinned else {
        return Ok(Resp::json(
            400,
            &json!({"error": "is_pinned must be a boolean."}),
        ));
    };
    if text.chars().count() > 280 {
        return Ok(Resp::json(
            400,
            &json!({"error": "Annotation text must be at most 280 characters."}),
        ));
    }
    if text.is_empty() && !pinned {
        if let Some(a) = &annotation {
            delete(a).execute(&cx.app.db).await?;
        }
        return Ok(Resp::json(200, &json!({"status": "deleted"})));
    }
    let now = crate::models::now_naive();
    match &annotation {
        None => {
            sqlx::query("INSERT INTO event_annotation (id, user_id, log_id, text, is_pinned, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $6)")
                .bind(crate::models::new_id())
                .bind(&user_id)
                .bind(&log_id)
                .bind(&text)
                .bind(pinned)
                .bind(now)
                .execute(&cx.app.db)
                .await?;
        }
        Some(a) if a.s("text") != Some(&text) || a.opt_b("is_pinned") != Some(pinned) => {
            sqlx::query("UPDATE event_annotation SET text = $2, is_pinned = $3, updated_at = $4 WHERE event_annotation.id = $1")
                .bind(a.id())
                .bind(&text)
                .bind(pinned)
                .bind(now)
                .execute(&cx.app.db)
                .await?;
        }
        Some(_) => {}
    }
    Ok(Resp::json(200, &json!({"text": text, "is_pinned": pinned})))
}

// ---------------------------------------------------------------- api.py

pub async fn activity_history(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let include_payloads = crate::rbac::has_permission(cx, "history:read").await?;
    let logs = db::all(
        &cx.app.db,
        sqlx::query(
            "SELECT webhook_log.*, webhook_config.name AS config_name FROM webhook_log \
             LEFT OUTER JOIN webhook_config ON webhook_config.id = webhook_log.config_id ORDER BY webhook_log.created_at DESC LIMIT 50",
        ),
    )
    .await?;
    let mut history = Vec::new();
    for log in &logs {
        let error = log.s("error_message").filter(|m| !m.is_empty());
        let ticket = crate::templates::py_str(&log.get("ticket_id").to_value());
        let mut message = error.unwrap_or("Processed").to_string();
        let mut lvl = "info";
        match log.s("status") {
            Some("failed") => {
                message = error.unwrap_or("Unknown error").to_string();
                lvl = "error";
            }
            Some("skipped") => {
                let err = error.unwrap_or("No action required");
                message = if err.trim().starts_with("Skipped:") {
                    err.to_string()
                } else {
                    format!("Skipped: {err}")
                };
            }
            Some("processed") => match log.s("action") {
                Some("create") => {
                    message = format!("Created NEW ticket (ID: {ticket})");
                    lvl = "warning";
                }
                Some("update") => {
                    if error.is_none() {
                        message = format!("Updated existing ticket (ID: {ticket})");
                    }
                }
                Some("close") => {
                    message = format!("Closed ticket (ID: {ticket})");
                    lvl = "success";
                }
                _ => {}
            },
            _ => {}
        }
        let payload = if include_payloads {
            let raw = log.s("payload").unwrap_or("");
            let parsed = (raw.starts_with('{') || raw.starts_with('['))
                .then(|| crate::pyjson::loads(raw).ok())
                .flatten();
            parsed.map_or_else(
                || json!({"raw": log.get("payload").to_json()}),
                |v| mask_secrets(&v),
            )
        } else {
            Json::Null
        };
        history.push(json!({
            "timestamp": log.get("created_at").to_json(),
            "message": message,
            "level": lvl,
            "status": log.get("status").to_json(),
            "config_name": log.s("config_name").map_or(json!("System"), |n| json!(n)),
            "payload": payload,
            "ticket_id": log.get("ticket_id").to_json(),
        }));
    }
    Ok(Resp::json(200, &Json::Array(history)))
}

const STATS_BASE: &str = "SELECT count(*) FROM webhook_log JOIN webhook_config ON webhook_config.id = webhook_log.config_id \
     WHERE webhook_config.is_draft IS false AND webhook_log.created_at >= $1";

pub async fn get_stats(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let today = Utc::now().date_naive().and_time(NaiveTime::MIN);
    let c = |extra: &'static str| {
        let db = cx.app.db.clone();
        async move {
            Ok::<i64, Fail>(
                sqlx::query_scalar(&format!("{STATS_BASE}{extra}"))
                    .bind(today)
                    .fetch_one(&db)
                    .await?,
            )
        }
    };
    let created =
        c(" AND webhook_log.status = 'processed' AND webhook_log.action = 'create'").await?;
    let updated =
        c(" AND webhook_log.status = 'processed' AND webhook_log.action = 'update'").await?;
    let closed =
        c(" AND webhook_log.status = 'processed' AND webhook_log.action = 'close'").await?;
    let failed = c(" AND webhook_log.status = 'failed'").await?;
    let dlq = c(" AND webhook_log.status = 'dlq'").await?;
    let non_action = c(" AND (webhook_log.status = 'skipped' OR (webhook_log.status = 'processed' AND webhook_log.action IS NULL))").await?;
    let total = c("").await?;
    let successful = c(" AND webhook_log.status IN ('processed', 'skipped')").await?;
    let avg: Option<f64> = sqlx::query_scalar("SELECT avg(webhook_log.processing_time) FROM webhook_log WHERE webhook_log.created_at >= $1 AND webhook_log.status = 'processed'")
        .bind(today)
        .fetch_one(&cx.app.db)
        .await?;
    let success_rate = if total > 0 {
        float_json(py_round(successful as f64 / total as f64 * 100.0, 1))
    } else {
        json!(100)
    };
    Ok(Resp::json(
        200,
        &json!({
            "created_today": created,
            "updated_today": updated,
            "closed_today": closed,
            "failed_today": failed,
            "dlq_today": dlq,
            "non_action_today": non_action,
            "success_rate": success_rate,
            "avg_processing_time": float_json(py_round(avg.unwrap_or(0.0), 2)),
        }),
    ))
}

/// `_format_history_response`.
fn format_history(counts: &HashMap<String, [i64; 3]>, period: &str, now: NaiveDate) -> Vec<Json> {
    let row = |label: String, key: &str| {
        let c = counts.get(key).copied().unwrap_or([0; 3]);
        json!({"date": label, "created": c[0], "updated": c[1], "closed": c[2]})
    };
    match period {
        "weekly" => {
            let mut seen: Vec<(i32, u32)> = Vec::new();
            for j in 0..60 {
                let w = (now - Duration::days(j)).iso_week();
                if !seen.contains(&(w.year(), w.week())) {
                    seen.push((w.year(), w.week()));
                    if seen.len() == 4 {
                        break;
                    }
                }
            }
            seen.iter()
                .rev()
                .map(|(y, w)| row(format!("W{w}"), &format!("{y}-W{w}")))
                .collect()
        }
        "monthly" => (0..6)
            .rev()
            .map(|i| {
                let total = now.year() * 12 + now.month() as i32 - 1 - i;
                let (y, m) = (total.div_euclid(12), total.rem_euclid(12) as u32 + 1);
                let name = NaiveDate::from_ymd_opt(y, m, 1)
                    .map(|d| d.format("%b").to_string())
                    .unwrap_or_default();
                row(name, &format!("{y}-{m:02}"))
            })
            .collect(),
        _ => (0..7)
            .rev()
            .map(|i| {
                let k = (now - Duration::days(i)).format("%m-%d").to_string();
                row(k.clone(), &k)
            })
            .collect(),
    }
}

pub async fn get_stats_history(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let period = cx.arg("period").unwrap_or("daily").to_string();
    let days = match period.as_str() {
        "weekly" => 28,
        "monthly" => 180,
        _ => 7,
    };
    let now = Utc::now();
    let cutoff = (now - Duration::days(days)).date_naive();
    let rows = db::all(
        &cx.app.db,
        sqlx::query(
            "SELECT date(webhook_log.created_at) AS day, webhook_log.action, count(webhook_log.id) AS n FROM webhook_log \
             WHERE date(webhook_log.created_at) >= $1 AND webhook_log.status = 'processed' \
             GROUP BY date(webhook_log.created_at), webhook_log.action",
        )
        .bind(cutoff),
    )
    .await?;
    let mut counts: HashMap<String, [i64; 3]> = HashMap::new();
    for r in rows {
        let Some(d) = r
            .s("day")
            .and_then(|s| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
        else {
            continue;
        };
        let key = match period.as_str() {
            "weekly" => format!("{}-W{}", d.iso_week().year(), d.iso_week().week()),
            "monthly" => d.format("%Y-%m").to_string(),
            _ => d.format("%m-%d").to_string(),
        };
        let slot = counts.entry(key).or_insert([0; 3]);
        let n = r.i("n").unwrap_or(0);
        match r.s("action") {
            Some("create") => slot[0] += n,
            Some("update") => slot[1] += n,
            Some("close") => slot[2] += n,
            _ => {}
        }
    }
    Ok(Resp::json(
        200,
        &Json::Array(format_history(&counts, &period, now.date_naive())),
    ))
}

// ---------------------------------------------------------------- endpoint_summary.py

/// `_token_suffix_matches`.
fn token_suffix_matches(config: &Rec, suffix: &str, may_compare_secret: bool) -> bool {
    let shaped = (4..=128).contains(&suffix.len())
        && suffix
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    if !shaped {
        return false;
    }
    let hint = config.s("bearer_token_last4").unwrap_or("");
    if hint.len() != 4
        || !crate::crypto::constant_eq(hint.as_bytes(), &suffix.as_bytes()[suffix.len() - 4..])
    {
        return false;
    }
    if suffix.len() == 4 || !may_compare_secret {
        return true;
    }
    let Ok(full) = crate::crypto::decrypt_string(config.s("bearer_token").unwrap_or("")) else {
        return false;
    };
    full.len() >= suffix.len()
        && crate::crypto::constant_eq(
            &full.as_bytes()[full.len() - suffix.len()..],
            suffix.as_bytes(),
        )
}

fn opt_utc_iso(t: Option<DateTime<Utc>>) -> Json {
    t.map_or(Json::Null, |t| json!(utc_iso(t)))
}

/// `_latest_rows`: the newest log per config with one of `statuses` since `cutoff`.
async fn latest_rows(
    cx: &Ctx,
    ids: &[String],
    statuses: &[&str],
    cutoff: NaiveDateTime,
) -> Result<HashMap<String, Rec>> {
    let rows = db::all(
        &cx.app.db,
        sqlx::query(
            "SELECT anon_1.config_id, anon_1.created_at, anon_1.processing_time, anon_1.error_message, anon_1.rank FROM \
             (SELECT webhook_log.config_id AS config_id, webhook_log.created_at AS created_at, webhook_log.processing_time AS processing_time, \
             webhook_log.error_message AS error_message, row_number() OVER (PARTITION BY webhook_log.config_id ORDER BY webhook_log.created_at DESC) AS rank \
             FROM webhook_log WHERE webhook_log.config_id = ANY($1) AND webhook_log.status = ANY($2) AND webhook_log.created_at >= $3) AS anon_1 \
             WHERE anon_1.rank = 1",
        )
        .bind(ids)
        .bind(statuses.iter().map(|s| s.to_string()).collect::<Vec<_>>())
        .bind(cutoff),
    )
    .await?;
    Ok(rows
        .into_iter()
        .map(|r| (r.str_or("config_id", ""), r))
        .collect())
}

/// `_build_summaries`.
async fn build_summaries(
    cx: &Ctx,
    configs: &[Rec],
    tags: &HashMap<String, Vec<String>>,
) -> Result<Vec<Json>> {
    let ids: Vec<String> = configs.iter().map(Rec::id).collect();
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let now = Utc::now();
    let cutoff = (now - Duration::days(30)).naive_utc();
    let rows = db::all(
        &cx.app.db,
        sqlx::query(
            "SELECT webhook_log.config_id, count(webhook_log.id) AS activity, \
             sum(CASE WHEN (webhook_log.status = 'processed') THEN 1 ELSE 0 END) AS good, \
             sum(CASE WHEN (webhook_log.status IN ('failed', 'dlq')) THEN 1 ELSE 0 END) AS failed, \
             sum(CASE WHEN (webhook_log.status IN ('queued', 'processing', 'retrying')) THEN 1 ELSE 0 END) AS queue, \
             max(CASE WHEN (webhook_log.status IN ('queued', 'processing', 'retrying')) THEN webhook_log.retry_count ELSE 0 END) AS retries, \
             avg(webhook_log.processing_time) AS latency \
             FROM webhook_log WHERE webhook_log.config_id = ANY($1) AND webhook_log.created_at >= $2 GROUP BY webhook_log.config_id",
        )
        .bind(&ids)
        .bind(cutoff),
    )
    .await?;
    let stats: HashMap<String, Rec> = rows
        .into_iter()
        .map(|r| (r.str_or("config_id", ""), r))
        .collect();
    let successes = latest_rows(cx, &ids, &["processed"], cutoff).await?;
    let failures = latest_rows(cx, &ids, &["failed", "dlq"], cutoff).await?;
    let mut out = Vec::new();
    for c in configs {
        let id = c.id();
        let s = stats.get(&id);
        let stat = |k: &str| s.and_then(|r| r.i(k)).unwrap_or(0);
        let (good, failed) = (stat("good"), stat("failed"));
        let latency = s
            .and_then(|r| r.f("latency"))
            .map(|l| float_json(py_round(l, 3)));
        let success = successes.get(&id);
        let failure = failures.get(&id);
        let last_activity = c.ts("last_seen_at").or_else(|| c.ts("created_at"));
        let timeout_hours = c
            .i("timeout_hours")
            .filter(|h| *h != 0)
            .unwrap_or(24)
            .max(1);
        let stale = c.b("timeout_alerts_enabled")
            && c.b("is_enabled")
            && !c.b("is_draft")
            && last_activity.is_some_and(|t| now - t >= Duration::hours(timeout_hours));
        let token_reference = c.ts("last_rotated_at").or_else(|| c.ts("created_at"));
        let outcomes = good + failed;
        let health = c
            .s("config_health_status")
            .filter(|h| !h.is_empty())
            .unwrap_or("OK")
            .to_string();
        let tag_names: Vec<String> = tags
            .get(&id)
            .map(|t| t.iter().take(12).cloned().collect())
            .unwrap_or_default();
        let last_error = failure.map_or(String::new(), |f| {
            let e = match f.get("error_message") {
                Cell::Str(s) if !s.is_empty() => s.clone(),
                _ => String::new(),
            };
            e.chars().take(240).collect()
        });
        out.push(json!({
            "id": id,
            "name": c.get("name").to_json(),
            "url": format!("/w/{id}"),
            "board": c.s("board").filter(|b| !b.is_empty()).unwrap_or("Default"),
            "company": c.s("customer_id_default").filter(|b| !b.is_empty()).unwrap_or(""),
            "status": if c.b("is_enabled") { "enabled" } else { "paused" },
            "is_draft": c.b("is_draft"),
            "is_pinned": c.b("is_pinned"),
            "tags": tag_names,
            "health": health,
            "is_unhealthy": health == "WARNING" || health == "ERROR",
            "is_stale": stale,
            "last_success_at": opt_utc_iso(success.and_then(|r| r.ts("created_at"))),
            "last_failure_at": opt_utc_iso(failure.and_then(|r| r.ts("created_at"))),
            "last_error": last_error,
            "last_response_time": success.map_or(Json::Null, |r| r.get("processing_time").to_json()),
            "average_latency": latency.unwrap_or(Json::Null),
            "queue_depth": stat("queue"),
            "retry_count": stat("retries"),
            "uptime": if outcomes != 0 { float_json(py_round(good as f64 / outcomes as f64 * 100.0, 1)) } else { Json::Null },
            "token_age_days": token_reference.map_or(Json::Null, |t| {
                let micros = (now - t).num_microseconds().unwrap_or(0);
                float_json(py_round(micros as f64 / 1e6 / 86400.0, 1))
            }),
            "last_seen_at": opt_utc_iso(c.ts("last_seen_at")),
            "activity_count": stat("activity"),
        }));
    }
    Ok(out)
}

pub async fn endpoint_summary(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let configs = db::all(
        &cx.app.db,
        sqlx::query(
            "SELECT * FROM webhook_config WHERE webhook_config.archived_at IS NULL \
             ORDER BY webhook_config.is_pinned DESC, webhook_config.display_order, webhook_config.created_at DESC",
        ),
    )
    .await?;
    let ids: Vec<String> = configs.iter().map(Rec::id).collect();
    let mut tags: HashMap<String, Vec<String>> = HashMap::new();
    if !ids.is_empty() {
        let rows = db::all(
            &cx.app.db,
            sqlx::query(
                "SELECT endpoint_tag_association.config_id, endpoint_tag.id, endpoint_tag.name, endpoint_tag.created_at \
                 FROM endpoint_tag_association JOIN endpoint_tag ON endpoint_tag.id = endpoint_tag_association.tag_id \
                 WHERE endpoint_tag_association.config_id = ANY($1)",
            )
            .bind(&ids),
        )
        .await?;
        for r in rows {
            tags.entry(r.str_or("config_id", ""))
                .or_default()
                .push(r.str_or("name", ""));
        }
    }
    let suffix = cx.arg("token_suffix").unwrap_or("").trim().to_string();
    let may_compare = crate::rbac::has_permission(cx, "secret:reveal").await?;
    let matches: Vec<String> = if suffix.is_empty() {
        Vec::new()
    } else {
        configs
            .iter()
            .filter(|c| token_suffix_matches(c, &suffix, may_compare))
            .map(Rec::id)
            .collect()
    };
    let summaries = build_summaries(cx, &configs, &tags).await?;
    Ok(Resp::json(
        200,
        &json!({
            "generated_at": utc_iso(Utc::now()),
            "endpoints": summaries,
            "token_matches": matches,
            "token_search_hint": "Use token: followed by at least the last 4 token characters (a full token works too).",
        }),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isoformat_parsing() {
        let (dt, off) = fromisoformat("2026-01-31T12:00:00+02:00").unwrap();
        assert_eq!(
            (dt.to_string().as_str(), off),
            ("2026-01-31 12:00:00", Some(7200))
        );
        assert_eq!(
            fromisoformat("2026-02-01").unwrap().0.to_string(),
            "2026-02-01 00:00:00"
        );
        assert_eq!(
            fromisoformat("2026-02-01 10:30").unwrap().0.to_string(),
            "2026-02-01 10:30:00"
        );
        assert_eq!(
            fromisoformat("2026-02-01T10:30:00.5")
                .unwrap()
                .0
                .to_string(),
            "2026-02-01 10:30:00.500"
        );
        assert!(fromisoformat("2026-13-01").is_none());
        assert!(fromisoformat("yesterday").is_none());
        assert_eq!(
            isoformat_offset(&fromisoformat("2026-01-01T05:00:00").unwrap().0, -5400),
            "2026-01-01T05:00:00-01:30"
        );
    }

    #[test]
    fn python_numbers() {
        assert_eq!(py_int(" 1_0 "), Some(10));
        assert_eq!(py_int("abc"), None);
        assert_eq!(py_int("-3"), Some(-3));
        assert_eq!(percentile(&[0.25, 0.1, 1.5], 50), 0.25);
        assert_eq!(percentile(&[0.1, 1.5], 95), 1.43);
        assert_eq!(fsum(&[0.1; 10]), 1.0);
        assert_eq!(mean(&[0.1, 0.2, 0.3]), 0.2);
        assert_eq!(threshold(&[1.0], true), f64::INFINITY);
        assert_eq!(title("dlq"), "Dlq");
    }

    #[test]
    fn json_semantics() {
        assert_eq!(py_str_json(&json!(42)), "42");
        assert_eq!(
            py_str_json(&json!({"a": [true, null, "x"]})),
            "{'a': [True, None, 'x']}"
        );
        let masked =
            mask_secrets(&json!({"Token": "t", "n": {"api_key": 1, "ok": [{"password": 2}]}}));
        assert_eq!(
            masked,
            json!({"Token": "***", "n": {"api_key": "***", "ok": [{"password": "***"}]}})
        );
        assert_eq!(in_int_set(&json!(30.0), &[30]).unwrap(), Some(30));
        assert_eq!(in_int_set(&json!(true), &[0, 30]).unwrap(), None);
        assert!(in_int_set(&json!([1]), &[0]).is_err());
    }

    #[test]
    fn stats_history_labels() {
        let today = NaiveDate::from_ymd_opt(2026, 1, 2).unwrap();
        let daily = format_history(&HashMap::new(), "daily", today);
        assert_eq!(daily[6]["date"], "01-02");
        let monthly = format_history(&HashMap::new(), "monthly", today);
        assert_eq!(monthly[0]["date"], "Aug");
        let weekly = format_history(&HashMap::new(), "weekly", today);
        assert_eq!(
            weekly
                .iter()
                .map(|w| w["date"].as_str().unwrap().to_string())
                .collect::<Vec<_>>(),
            ["W50", "W51", "W52", "W1"]
        );
    }
}
