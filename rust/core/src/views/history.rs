//! Delivery history and audit pages (api.py: history, audit_logs, replay_webhook, delete_log,
//! delete_all_logs, bulk_delete_logs) plus the shared WebhookLog helpers; the troubleshooting
//! APIs of history_ops.py live in `history_ops.rs`.

use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use minijinja::value::Value;
use serde_json::{Value as Json, json};

use crate::db::{self, Cell, Query, Rec};
use crate::forwarding::mask_secrets;
use crate::models::{new_id, now_naive};
use crate::web::{Ctx, Fail, Resp, Result};
use crate::{pyjson, pyrepr};

pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Option<Result<Resp>> {
    Some(match endpoint {
        "main.history" => history(cx).await,
        "main.audit_logs" => audit_logs(cx).await,
        "main.replay_webhook" => replay_webhook(cx).await,
        "main.delete_log" => delete_log(cx).await,
        "main.delete_all_logs" => delete_all_logs(cx).await,
        "main.bulk_delete_logs" => bulk_delete_logs(cx).await,
        _ => return super::history_ops::dispatch(endpoint, cx).await,
    })
}

// ---------------------------------------------------------------- WebhookLog helpers

/// One SQL bind of a dynamic filter.
pub enum Bind {
    S(String),
    F(f64),
    T(DateTime<Utc>),
}

/// `_filter_logs` as a WHERE clause over webhook_log; `?` in a condition is its one bind.
#[derive(Default)]
pub struct Filter {
    conds: Vec<String>,
    binds: Vec<Bind>,
}

impl Filter {
    pub fn push(&mut self, cond: &str, bind: Option<Bind>) {
        match bind {
            Some(b) => {
                self.binds.push(b);
                self.conds
                    .push(cond.replace('?', &format!("${}", self.binds.len())));
            }
            None => self.conds.push(cond.to_string()),
        }
    }
    pub fn where_sql(&self) -> String {
        if self.conds.is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", self.conds.join(" AND "))
        }
    }
    pub fn bind<'q>(&'q self, mut q: Query<'q>) -> Query<'q> {
        for b in &self.binds {
            q = match b {
                Bind::S(s) => q.bind(s.as_str()),
                Bind::F(f) => q.bind(*f),
                Bind::T(t) => q.bind(*t),
            };
        }
        q
    }
    /// `WebhookLog.query.filter(db.false())`.
    pub fn none() -> Filter {
        Filter {
            conds: vec!["false".into()],
            binds: Vec::new(),
        }
    }
}

fn take(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/// `_filter_logs(request.args)`; Err carries `str(exc)` of the ValueError.
pub fn filter_logs(cx: &Ctx) -> std::result::Result<Filter, String> {
    let get = |k: &str| cx.arg(k).filter(|v| !v.is_empty()).map(str::to_string);
    let mut f = Filter::default();
    if let Some(v) = get("endpoint_id") {
        f.push("config_id = ?", Some(Bind::S(take(&v, 64))));
    }
    if let Some(v) = get("status") {
        if ![
            "queued",
            "retrying",
            "processed",
            "skipped",
            "failed",
            "dlq",
        ]
        .contains(&v.as_str())
        {
            return Err("Unsupported status".into());
        }
        f.push("status = ?", Some(Bind::S(v)));
    }
    if let Some(v) = get("date_from") {
        f.push("created_at >= ?", Some(Bind::T(parse_datetime(&v)?)));
    }
    if let Some(v) = get("date_to") {
        // shortcut: 9999-12-31 + 1 day is an OverflowError (500) in Python; here it saturates.
        let t = parse_datetime(&v)?;
        f.push(
            "created_at <= ?",
            Some(Bind::T(
                t.checked_add_signed(Duration::days(1)).unwrap_or(t),
            )),
        );
    }
    if let Some(v) = get("ticket") {
        // shortcut: str.isdigit() also accepts non-ASCII digits; ASCII only here.
        if !v.chars().all(|c| c.is_ascii_digit()) {
            return Err("ticket must be numeric".into());
        }
        f.push("ticket_id = ?::numeric", Some(Bind::S(v)));
    }
    if let Some(v) = get("request_id") {
        f.push(
            "request_id ILIKE ?",
            Some(Bind::S(format!("%{}%", take(&v, 100)))),
        );
    }
    if let Some(v) = get("search") {
        f.push(
            "(request_id ILIKE ? OR error_message ILIKE ?)",
            Some(Bind::S(format!("%{}%", take(&v, 200)))),
        );
    }
    if let Some(v) = get("error_type") {
        f.push(
            "error_type ILIKE ?",
            Some(Bind::S(format!("%{}%", take(&v, 100)))),
        );
    }
    if let Some(v) = get("http_status") {
        let code: Option<u32> = if v.chars().all(|c| c.is_ascii_digit()) {
            v.parse().ok()
        } else {
            None
        };
        if !code.is_some_and(|c| (100..=599).contains(&c)) {
            return Err("http_status must be an HTTP status code".into());
        }
        f.push("error_message ILIKE ?", Some(Bind::S(format!("%{v}%"))));
    }
    for (arg, cond) in [
        ("min_processing", "processing_time >= ?"),
        ("max_processing", "processing_time <= ?"),
    ] {
        if let Some(v) = get(arg) {
            let parsed =
                crate::pyint::parse_float(&v).ok_or_else(|| format!("{arg} must be numeric"))?;
            f.push(cond, Some(Bind::F(parsed)));
        }
    }
    for (arg, cond) in [
        ("min_retry", "retry_count >= ?::numeric"),
        ("max_retry", "retry_count <= ?::numeric"),
    ] {
        if let Some(v) = get(arg) {
            let parsed =
                crate::pyint::parse_int(&v).ok_or_else(|| format!("{arg} must be numeric"))?;
            f.push(cond, Some(Bind::S(parsed.to_string())));
        }
    }
    if ["1", "true", "yes"].contains(&cx.arg("dlq_only").unwrap_or("").to_lowercase().as_str()) {
        f.push("status = 'dlq'", None);
    }
    Ok(f)
}

/// `_parse_datetime`: `datetime.fromisoformat(value.replace("Z", "+00:00"))` in UTC.
pub fn parse_datetime(value: &str) -> std::result::Result<DateTime<Utc>, String> {
    fromisoformat(&value.replace('Z', "+00:00"))
}

/// Python 3.14 `datetime.fromisoformat` with its error messages, as UTC (naive = UTC).
pub fn fromisoformat(s: &str) -> std::result::Result<DateTime<Utc>, String> {
    let (naive, offset) = fromisoformat_parts(s)?;
    Ok((naive - Duration::microseconds(offset.unwrap_or(0))).and_utc())
}

/// Python 3.14 `datetime.fromisoformat` with its error messages: the naive local value and the
/// UTC offset in microseconds when one was given. The one parser behind history, the dashboard,
/// the ops page and forwarding.
/// shortcut: ISO week dates, offsets of 24 h or more and CPython's tolerance of one stray character
/// before the offset are reported as invalid strings.
pub fn fromisoformat_parts(s: &str) -> std::result::Result<(NaiveDateTime, Option<i64>), String> {
    let invalid = || format!("Invalid isoformat string: {}", pyrepr::repr_str(s));
    let c: Vec<char> = s.chars().collect();
    let digits = |from: usize, n: usize| -> Option<u32> {
        let part = c.get(from..from + n)?;
        if part.iter().all(char::is_ascii_digit) {
            part.iter().collect::<String>().parse().ok()
        } else {
            None
        }
    };
    let (year, month, day, date_len) = if c.get(4) == Some(&'-') {
        if c.get(7) != Some(&'-') {
            return Err(invalid());
        }
        (digits(0, 4), digits(5, 2), digits(8, 2), 10)
    } else {
        (digits(0, 4), digits(4, 2), digits(6, 2), 8)
    };
    let (Some(year), Some(month), Some(day)) = (year, month, day) else {
        return Err(invalid());
    };
    let (mut hms, mut micro, mut offset) = ([0u32; 3], 0u32, None);
    if c.len() > date_len {
        let t = &c[date_len + 1..];
        if t.is_empty() {
            return Err(invalid());
        }
        let tz_at = t
            .iter()
            .position(|ch| matches!(ch, '+' | '-' | 'Z'))
            .unwrap_or(t.len());
        let (body, tz) = t.split_at(tz_at);
        let (fields, frac) = parse_hms(body).ok_or_else(invalid)?;
        hms = fields;
        micro = frac;
        if tz == ['Z'] {
            offset = Some(0);
        } else if tz.first() == Some(&'Z') {
            return Err(invalid());
        } else if !tz.is_empty() {
            let sign = if tz[0] == '-' { -1 } else { 1 };
            let (o, of) = parse_hms(&tz[1..]).ok_or_else(invalid)?;
            if o[0] >= 24 {
                return Err(invalid());
            }
            offset = Some(
                sign * (i64::from(o[0]) * 3600 + i64::from(o[1]) * 60 + i64::from(o[2]))
                    * 1_000_000
                    + sign * i64::from(of),
            );
        }
    }
    if !(1..=9999).contains(&year) {
        return Err(format!("year must be in 1..9999, not {year}"));
    }
    if !(1..=12).contains(&month) {
        return Err(format!("month must be in 1..12, not {month}"));
    }
    let dim = NaiveDate::from_ymd_opt(year as i32 + i32::from(month == 12), month % 12 + 1, 1)
        .and_then(|n| n.pred_opt())
        .map_or(31, |d| chrono::Datelike::day(&d));
    if day < 1 || day > dim {
        return Err(format!(
            "day {day} must be in range 1..{dim} for month {month} in year {year}"
        ));
    }
    let next_day = hms == [24, 0, 0] && micro == 0;
    if hms[0] > 23 && !next_day {
        return Err(format!("hour must be in 0..23, not {}", hms[0]));
    }
    if hms[1] > 59 {
        return Err(format!("minute must be in 0..59, not {}", hms[1]));
    }
    if hms[2] > 59 {
        return Err(format!("second must be in 0..59, not {}", hms[2]));
    }
    let date = NaiveDate::from_ymd_opt(year as i32, month, day).ok_or_else(invalid)?;
    let time =
        NaiveTime::from_hms_micro_opt(if next_day { 0 } else { hms[0] }, hms[1], hms[2], micro)
            .ok_or_else(invalid)?;
    let mut naive = NaiveDateTime::new(date, time);
    if next_day {
        naive += Duration::days(1);
    }
    Ok((naive, offset))
}

/// `HH[:MM[:SS[(.|,)f+]]]` or `HH[MM[SS[(.|,)f+]]]` (one separator style) -> ([h, m, s], microseconds).
fn parse_hms(t: &[char]) -> Option<([u32; 3], u32)> {
    let mut out = [0u32; 3];
    let mut i = 0;
    let has_sep = t.get(2) == Some(&':');
    for (n, slot) in out.iter_mut().enumerate() {
        if n > 0 {
            if i == t.len() {
                return Some((out, 0));
            }
            if has_sep {
                if t[i] != ':' {
                    return None;
                }
                i += 1;
            }
        }
        let two = t.get(i..i + 2)?;
        if !two.iter().all(char::is_ascii_digit) {
            return None;
        }
        *slot = two.iter().collect::<String>().parse().ok()?;
        i += 2;
    }
    if i == t.len() {
        return Some((out, 0));
    }
    if t[i] != '.' && t[i] != ',' {
        return None;
    }
    let frac = &t[i + 1..];
    if frac.is_empty() || !frac.iter().all(char::is_ascii_digit) {
        return None;
    }
    let six: String = frac.iter().take(6).collect();
    Some((out, format!("{six:0<6}").parse().ok()?))
}

/// werkzeug `request.args.get(name, default, type=int)`.
pub fn arg_int(cx: &Ctx, name: &str, default: i64) -> i64 {
    cx.arg(name)
        .and_then(crate::pyint::parse_int)
        .map_or(default, |v| {
            v.clamp(i64::MIN.into(), i64::MAX.into()) as i64
        })
}

/// WebhookLog rows with the config name the `config` relationship gives.
pub const LOG_SELECT: &str = "SELECT webhook_log.*, (SELECT c.name FROM webhook_config c WHERE c.id = webhook_log.config_id) AS config_name FROM webhook_log";

pub async fn get_log(cx: &Ctx, id: &str) -> Result<Rec> {
    db::one(
        &cx.app.db,
        sqlx::query(sqlx::AssertSqlSafe(format!("{LOG_SELECT} WHERE id = $1"))).bind(id),
    )
    .await?
    .ok_or(Fail::Abort(404))
}

/// `WebhookLog._masked_json`.
pub fn masked_json(value: Option<&str>) -> Option<String> {
    let v = value?;
    Some(match pyjson::loads(v) {
        Ok(j) => pyjson::dumps(&mask_secrets(&j), pyjson::DUMPS),
        Err(_) => v.to_string(),
    })
}

pub fn masked_payload(rec: &Rec) -> String {
    masked_json(rec.s("payload"))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "{}".into())
}

fn json_or_null(rec: &Rec, k: &str) -> Json {
    rec.get(k).to_json()
}

/// `WebhookLog.to_dict()`.
pub fn log_to_dict(rec: &Rec) -> serde_json::Map<String, Json> {
    let mut m = serde_json::Map::new();
    for k in ["id", "config_id", "request_id"] {
        m.insert(k.into(), json_or_null(rec, k));
    }
    m.insert("payload".into(), Json::String(masked_payload(rec)));
    m.insert(
        "headers".into(),
        masked_json(rec.s("headers")).map_or(Json::Null, Json::String),
    );
    for k in [
        "status",
        "action",
        "error_message",
        "ticket_id",
        "configuration_link_status",
        "configuration_id",
        "matched_rule",
        "processing_time",
        "source_ip",
        "retry_count",
        "correlation_id",
        "received_at",
        "queued_at",
        "processing_started_at",
        "connectwise_started_at",
        "connectwise_responded_at",
        "completed_at",
        "connectwise_duration_ms",
        "error_type",
        "error_chain",
        "replay_of_log_id",
        "retry_exhausted_at",
        "created_at",
    ] {
        m.insert(k.into(), json_or_null(rec, k));
    }
    m.insert(
        "config_name".into(),
        json!(rec.s("config_name").unwrap_or("Unknown")),
    );
    m
}

/// A WebhookLog for templates: columns plus `config`, `masked_payload`, `masked_headers`.
pub fn log_value(rec: &Rec) -> Value {
    let config = rec.s("config_name").map_or(Value::from(()), |n| {
        crate::templates::from_serialize(json!({"name": n}))
    });
    let headers = masked_json(rec.s("headers")).map_or(Value::from(()), Value::from);
    rec.value_with(vec![
        ("config", config),
        ("masked_payload", Value::from(masked_payload(rec))),
        ("masked_headers", headers),
    ])
}

/// `endpoint_accepts_replay`: paused or archived endpoints take no replays.
pub async fn endpoint_accepts_replay(cx: &Ctx, config_id: &str) -> Result<bool> {
    let row: Option<(bool, bool)> =
        sqlx::query_as("SELECT is_enabled, archived_at IS NULL FROM webhook_config WHERE id = $1")
            .bind(config_id)
            .fetch_optional(&cx.app.db)
            .await?;
    Ok(row.is_some_and(|(enabled, live)| enabled && live))
}

/// The replay WebhookLog through `stage_delivery` + `commit_and_dispatch`: (log id, dispatched).
pub async fn stage_replay(
    cx: &Ctx,
    src: &Rec,
    request_id: &str,
    correlation_id: &str,
    payload: &Json,
) -> anyhow::Result<(String, bool)> {
    let id = new_id();
    let config_id = src.str_or("config_id", "");
    let now = now_naive();
    let mut tx = cx.app.db.begin().await?;
    sqlx::query(
        "INSERT INTO webhook_log (id, config_id, request_id, correlation_id, payload, status, received_at, queued_at, replay_of_log_id, retry_count, created_at) \
         VALUES ($1, $2, $3, $4, $5, 'pending_enqueue', $6, $6, $7, 0, $8)",
    )
    .bind(&id)
    .bind(&config_id)
    .bind(request_id)
    .bind(correlation_id)
    .bind(pyjson::dumps(payload, pyjson::DUMPS))
    .bind(now)
    .bind(src.id())
    .bind(now_naive())
    .execute(&mut *tx)
    .await?;
    let staged =
        crate::outbox::stage_delivery(&mut tx, &id, &config_id, request_id, payload, None, None)
            .await?;
    tx.commit().await?;
    let ok = match staged.outbox_id {
        Some(o) => crate::outbox::dispatch_outbox(&cx.app, &o).await?,
        None => true,
    };
    Ok((id, ok))
}

/// `secrets.token_hex(4)`.
pub fn token_hex4() -> String {
    hex::encode(rand::random::<[u8; 4]>())
}

/// The hard check (`routen_recht_fehlt`) the replay views answer with their own 403.
pub async fn missing_permission(cx: &mut Ctx) -> Result<Option<Resp>> {
    Ok(crate::rbac::route_permission_missing(cx).await?.map(|p| {
        Resp::json(
            403,
            &json!({"error": format!("Missing permission: {p}"), "required": p}),
        )
    }))
}

/// Flask-SQLAlchemy `paginate(page=page, per_page=n, error_out=False)` over a ready query.
struct Page {
    page: i64,
    total: i64,
    per_page: i64,
}

impl Page {
    fn new(page: i64, per_page: i64, total: i64) -> Page {
        Page {
            page: page.max(1),
            total,
            per_page,
        }
    }
    fn offset(&self) -> i64 {
        (self.page - 1).saturating_mul(self.per_page)
    }
    fn value(&self) -> Value {
        let pages = if self.total == 0 {
            0
        } else {
            (self.total + self.per_page - 1) / self.per_page
        };
        let (has_prev, has_next) = (self.page > 1, self.page < pages);
        // Built from Values: from_serialize(json!) would expose arbitrary_precision number maps.
        let opt = |cond: bool, n: i64| {
            if cond {
                Value::from(n)
            } else {
                Value::from(())
            }
        };
        Value::from_pairs([
            ("page", Value::from(self.page)),
            ("per_page", Value::from(self.per_page)),
            ("total", Value::from(self.total)),
            ("pages", Value::from(pages)),
            ("has_prev", Value::from(has_prev)),
            ("prev_num", opt(has_prev, self.page - 1)),
            ("has_next", Value::from(has_next)),
            ("next_num", opt(has_next, self.page + 1)),
        ])
    }
}

// ---------------------------------------------------------------- views

/// GET /history: history.html, or history_rows.html with ?partial=true.
pub async fn history(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let page = arg_int(cx, "page", 1);
    let arg = |cx: &Ctx, k: &str| cx.arg(k).unwrap_or("").to_string();
    let (search, date_from, date_to, endpoint_id, status, source_ip) = (
        arg(cx, "search"),
        arg(cx, "date_from"),
        arg(cx, "date_to"),
        arg(cx, "endpoint_id"),
        arg(cx, "status"),
        arg(cx, "source_ip"),
    );
    let mut filter = match filter_logs(cx) {
        Ok(f) => f,
        Err(msg) => {
            cx.session.flash(&msg, "warning");
            Filter::none()
        }
    };
    if !source_ip.is_empty() {
        filter.push("source_ip ILIKE ?", Some(Bind::S(format!("%{source_ip}%"))));
    }
    let where_sql = filter.where_sql();
    let total: i64 = filter
        .bind(sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT count(*) FROM webhook_log{where_sql}"
        ))))
        .fetch_one(&cx.app.db)
        .await
        .map(|r| sqlx::Row::get(&r, 0))?;
    let p = Page::new(page, 25, total);
    let sql = format!(
        "{LOG_SELECT}{where_sql} ORDER BY created_at DESC LIMIT 25 OFFSET {}",
        p.offset()
    );
    let rows = db::all(
        &cx.app.db,
        filter.bind(sqlx::query(sqlx::AssertSqlSafe(sql.as_str()))),
    )
    .await?;
    let logs = Value::from(rows.iter().map(log_value).collect::<Vec<_>>());
    if cx.arg("partial") == Some("true") {
        return crate::web::render_page(cx, 200, "history_rows.html", vec![("logs", logs)]).await;
    }
    let debug_mode = std::env::var("DEBUG_MODE")
        .unwrap_or_else(|_| "false".into())
        .to_lowercase()
        == "true";
    let configs = db::all(
        &cx.app.db,
        sqlx::query("SELECT * FROM webhook_config WHERE is_draft = false ORDER BY name"),
    )
    .await?;
    crate::web::render_page(
        cx,
        200,
        "history.html",
        vec![
            ("pagination", p.value()),
            ("logs", logs),
            ("search", Value::from(search)),
            ("date_from", Value::from(date_from)),
            ("date_to", Value::from(date_to)),
            ("endpoint_id", Value::from(endpoint_id)),
            ("status", Value::from(status)),
            ("source_ip", Value::from(source_ip)),
            ("all_configs", db::values(&configs)),
            ("debug_mode", Value::from(debug_mode)),
        ],
    )
    .await
}

/// GET /audit.
pub async fn audit_logs(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    // The MCP tool list_audit_log. Paged by a (created_at, id) cursor, not an offset: each call
    // writes an audit row itself, which would shift every offset page by one.
    if cx.arg("format") == Some("json") {
        let cursor = match cx.arg("cursor").filter(|c| !c.is_empty()) {
            None => None,
            Some(c) => match c.split_once('|').and_then(|(t, id)| {
                NaiveDateTime::parse_from_str(t, "%Y-%m-%dT%H:%M:%S%.f")
                    .ok()
                    .map(|t| (t, id.to_string()))
            }) {
                Some(parsed) => Some(parsed),
                None => {
                    return Ok(Resp::json(
                        400,
                        &json!({"status": "error", "message": "Invalid cursor."}),
                    ));
                }
            },
        };
        let rows = match &cursor {
            None => {
                db::all(
                    &cx.app.db,
                    sqlx::query(
                        "SELECT * FROM audit_log ORDER BY created_at DESC, id DESC LIMIT 50",
                    ),
                )
                .await?
            }
            Some((t, id)) => {
                db::all(
                    &cx.app.db,
                    sqlx::query(
                        "SELECT * FROM audit_log WHERE (created_at, id) < ($1, $2) \
                         ORDER BY created_at DESC, id DESC LIMIT 50",
                    )
                    .bind(t)
                    .bind(id),
                )
                .await?
            }
        };
        let next_cursor = (rows.len() == 50)
            .then(|| rows.last())
            .flatten()
            .and_then(|r| match r.get("created_at") {
                Cell::Ts(t) => Some(format!("{}|{}", t.format("%Y-%m-%dT%H:%M:%S%.6f"), r.id())),
                _ => None,
            });
        let logs: Vec<Json> = rows
            .iter()
            .map(|r| Json::Object(r.0.iter().map(|(k, c)| (k.clone(), c.to_json())).collect()))
            .collect();
        return Ok(Resp::json(
            200,
            &json!({"logs": logs, "next_cursor": next_cursor}),
        ));
    }
    let page = arg_int(cx, "page", 1);
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM audit_log")
        .fetch_one(&cx.app.db)
        .await?;
    let p = Page::new(page, 50, total);
    let rows = db::all(
        &cx.app.db,
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "SELECT * FROM audit_log ORDER BY created_at DESC LIMIT 50 OFFSET {}",
            p.offset()
        ))),
    )
    .await?;
    crate::web::render_page(
        cx,
        200,
        "audit.html",
        vec![("pagination", p.value()), ("logs", db::values(&rows))],
    )
    .await
}

/// POST /api/logs/<id>/replay and /history/replay/<id>: resend the stored payload.
pub async fn replay_webhook(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    if let Some(r) = missing_permission(cx).await? {
        return Ok(r);
    }
    let log = get_log(cx, cx.view_arg("log_id")).await?;
    if !endpoint_accepts_replay(cx, log.s("config_id").unwrap_or("")).await? {
        return Ok(Resp::json(
            409,
            &json!({"status": "error", "message": "The endpoint is paused or archived; resume it before replaying."}),
        ));
    }
    let attempt: anyhow::Result<Resp> = async {
        let data = pyjson::loads(log.s("payload").unwrap_or(""))?;
        let original = log.str_or("request_id", "");
        let secs = Utc::now().timestamp();
        let request_id = take(
            &format!("replay_{secs}_{}_{}", token_hex4(), take(&original, 8)),
            100,
        );
        let correlation = log
            .s("correlation_id")
            .filter(|s| !s.is_empty())
            .map_or_else(|| take(&original, 100), str::to_string);
        let (_, dispatched) = stage_replay(cx, &log, &request_id, &correlation, &data).await?;
        if !dispatched {
            return Ok(Resp::json(
                503,
                &json!({"status": "enqueue_failed", "message": "Replay retained for retry"}),
            ));
        }
        let name = log.str_or("config_name", "");
        crate::live::log_to_web(
            &cx.app.redis,
            &format!("REPLAY started (Original: {})", take(&original, 8)),
            "info",
            &name,
            Some(&data),
            None,
        )
        .await;
        Ok(Resp::json(
            200,
            &json!({"status": "success", "message": "Replay queued", "request_id": request_id}),
        ))
    }
    .await;
    Ok(attempt.unwrap_or_else(|e| {
        tracing::error!("Failed to replay webhook: {e:?}");
        Resp::json(500, &json!({"status": "error", "message": "Replay failed"}))
    }))
}

/// `delete_delivery_history(ids)` and the log rows in one transaction (cascades do the rest).
async fn delete_logs(cx: &Ctx, ids: Option<&[String]>) -> Result<()> {
    let mut tx = cx.app.db.begin().await?;
    delete_logs_in(&mut tx, ids).await?;
    tx.commit().await?;
    Ok(())
}

async fn delete_logs_in(tx: &mut sqlx::PgConnection, ids: Option<&[String]>) -> Result<()> {
    match ids {
        Some(ids) => {
            sqlx::query("DELETE FROM customer_webhook_delivery WHERE log_id = ANY($1)")
                .bind(ids)
                .execute(&mut *tx)
                .await?;
            sqlx::query("DELETE FROM webhook_log WHERE id = ANY($1)")
                .bind(ids)
                .execute(&mut *tx)
                .await?;
        }
        None => {
            sqlx::query("DELETE FROM customer_webhook_delivery")
                .execute(&mut *tx)
                .await?;
            sqlx::query("DELETE FROM webhook_log")
                .execute(&mut *tx)
                .await?;
        }
    }
    Ok(())
}

/// Deletes every dead-lettered log (status 'dlq') and records `user`'s audit entry in the same transaction.
/// Children before parents, like `delete_logs_in`, so concurrent deletes take locks in the same order.
pub async fn delete_dead_letters(db: &sqlx::PgPool, user: &str) -> Result<u64> {
    let mut tx = db.begin().await?;
    sqlx::query("DELETE FROM customer_webhook_delivery WHERE log_id IN (SELECT id FROM webhook_log WHERE status = 'dlq')")
        .execute(&mut *tx)
        .await?;
    let deleted = sqlx::query("DELETE FROM webhook_log WHERE status = 'dlq'")
        .execute(&mut *tx)
        .await?
        .rows_affected();
    let details = format!("Cleared {deleted} dead-lettered deliveries");
    crate::models::insert_audit(&mut *tx, user, "clear_dead_letters", None, Some(&details)).await?;
    tx.commit().await?;
    Ok(deleted)
}

pub async fn delete_log(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    // Deviation from Python (ADR-010): deletes need history:delete even with RBAC_ENFORCE=log|off, and are audited.
    if let Some(r) = missing_permission(cx).await? {
        return Ok(r);
    }
    let log = get_log(cx, cx.view_arg("log_id")).await?;
    let (id, config_id) = (log.id(), log.s("config_id").map(str::to_string));
    delete_logs(cx, Some(std::slice::from_ref(&id))).await?;
    crate::auth::audit(
        cx,
        "delete_log",
        config_id.as_deref(),
        &format!("Deleted log {id}"),
    )
    .await?;
    Ok(Resp::json(200, &json!({"status": "success"})))
}

pub async fn delete_all_logs(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    if let Some(r) = missing_permission(cx).await? {
        return Ok(r);
    }
    delete_logs(cx, None).await?;
    crate::auth::audit(cx, "delete_all_logs", None, "Deleted all logs").await?;
    Ok(Resp::json(
        200,
        &json!({"status": "success", "message": "All logs deleted"}),
    ))
}

/// `request.json` (not silent): 415 without a JSON content type, 400 on a body it cannot parse.
fn request_json(cx: &Ctx) -> Result<std::result::Result<Json, Resp>> {
    let ct = cx.header("content-type").unwrap_or("").to_ascii_lowercase();
    let mime = ct.split(';').next().unwrap_or("").trim();
    if !(mime == "application/json"
        || (mime.starts_with("application/") && mime.ends_with("+json")))
    {
        return Ok(Err(crate::web::werkzeug_error(
            415,
            "Unsupported Media Type",
            "Did not attempt to load JSON data because the request Content-Type was not &#39;application/json&#39;.",
        )));
    }
    pyjson::loads_bytes(&cx.body)
        .map(Ok)
        .map_err(|_| Fail::Abort(400))
}

pub async fn bulk_delete_logs(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    if let Some(r) = missing_permission(cx).await? {
        return Ok(r);
    }
    let body = match request_json(cx)? {
        Ok(b) => b,
        Err(r) => return Ok(r),
    };
    let Json::Object(body) = body else {
        return Err(Fail::Error(anyhow::anyhow!(
            "AttributeError: 'get' on a non-dict JSON body"
        )));
    };
    let ids = body.get("ids").cloned().unwrap_or_else(|| json!([]));
    if !crate::pyjson::truthy(&ids) {
        return Ok(Resp::json(
            400,
            &json!({"status": "error", "message": "No IDs provided"}),
        ));
    }
    // Postgres refuses `varchar IN (<non-text>)`; SQLAlchemy refuses a non-list: both a 500.
    let Json::Array(items) = ids else {
        return Err(Fail::Error(anyhow::anyhow!("ids is not a list")));
    };
    let mut ids = Vec::new();
    for item in items {
        match item {
            Json::String(s) => ids.push(s),
            Json::Null => {}
            other => {
                return Err(Fail::Error(anyhow::anyhow!(
                    "operator does not exist: character varying = {other}"
                )));
            }
        }
    }
    delete_logs(cx, Some(&ids)).await?;
    let details = format!("Deleted {} logs", ids.len());
    crate::auth::audit(cx, "bulk_delete_logs", None, &details).await?;
    Ok(Resp::json(200, &json!({"status": "success"})))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masked_json_keeps_python_constants_and_masks() {
        // Python: json.dumps(mask_secrets(json.loads(payload))); the bare constants come back as
        // strings (pyjson::loads) instead of falling back to the raw text.
        assert_eq!(
            masked_json(Some(r#"{"password": "x", "v": NaN, "n": [-Infinity]}"#)).as_deref(),
            Some(r#"{"password": "***", "v": "NaN", "n": ["-Infinity"]}"#)
        );
    }

    #[test]
    fn fromisoformat_like_python() {
        let ok = |s: &str| fromisoformat(s).unwrap().naive_utc().to_string();
        assert_eq!(ok("2026-01-01"), "2026-01-01 00:00:00");
        assert_eq!(ok("20260101"), "2026-01-01 00:00:00");
        assert_eq!(ok("2026-01-01T10"), "2026-01-01 10:00:00");
        assert_eq!(ok("2026-01-01x1030"), "2026-01-01 10:30:00");
        assert_eq!(ok("2026-01-01 10:00:00+02:00"), "2026-01-01 08:00:00");
        assert_eq!(
            ok("2026-01-01T10:30:00,123456789"),
            "2026-01-01 10:30:00.123456"
        );
        assert_eq!(ok("2026-01-01T10:00-05:30"), "2026-01-01 15:30:00");
        assert_eq!(ok("2026-01-01T24:00"), "2026-01-02 00:00:00");
        let err = |s: &str| fromisoformat(s).unwrap_err();
        assert_eq!(err("notadate"), "Invalid isoformat string: 'notadate'");
        assert_eq!(err(""), "Invalid isoformat string: ''");
        assert_eq!(err("2026-13-01"), "month must be in 1..12, not 13");
        assert_eq!(
            err("2026-02-30"),
            "day 30 must be in range 1..28 for month 2 in year 2026"
        );
        assert_eq!(err("0000-01-01"), "year must be in 1..9999, not 0");
        assert_eq!(err("2026-01-01T25:00"), "hour must be in 0..23, not 25");
        assert_eq!(err("2026-01-01T10:60"), "minute must be in 0..59, not 60");
        assert_eq!(
            err("2026-01-01T10:30:61"),
            "second must be in 0..59, not 61"
        );
        for bad in [
            "2026-01-01T1",
            "2026-01-01T10:5",
            "2026-1-01",
            "2026-01-01T",
            "2026-01-01 ",
            "2026-01-01T10:00:00.",
            "2026-01-0110:00",
            " 2026-01-01",
        ] {
            assert_eq!(
                err(bad),
                format!("Invalid isoformat string: '{bad}'"),
                "{bad}"
            );
        }
    }

    #[test]
    fn fromisoformat_parts_match_python_3_14() {
        // (input, Python's naive isoformat(" ") and utcoffset in µs, or its error).
        let ok = [
            ("2026-01-01T1030", "2026-01-01 10:30:00", None),
            ("2026-01-01T10:30:00.5", "2026-01-01 10:30:00.500", None),
            ("2026-01-01T10:30:00Z", "2026-01-01 10:30:00", Some(0)),
            (
                "2026-01-01T10:30:00+01",
                "2026-01-01 10:30:00",
                Some(3_600_000_000),
            ),
            (
                "2026-01-01T10:30:00+0130",
                "2026-01-01 10:30:00",
                Some(5_400_000_000),
            ),
            (
                "2026-01-01T10:30:00+01:30:15.5",
                "2026-01-01 10:30:00",
                Some(5_415_500_000),
            ),
            (
                "2026-01-01T24:00:00+01:00",
                "2026-01-02 00:00:00",
                Some(3_600_000_000),
            ),
            ("2026-01-01T10:30:00-00:00", "2026-01-01 10:30:00", Some(0)),
            ("2026-01-01T10Z", "2026-01-01 10:00:00", Some(0)),
            ("2026-01-01T10:30:00.5Z", "2026-01-01 10:30:00.500", Some(0)),
            (
                "2026-01-01T10:30:00-0530",
                "2026-01-01 10:30:00",
                Some(-19_800_000_000),
            ),
            (
                "2026-01-01T10:30:00+01:00:00.123456",
                "2026-01-01 10:30:00",
                Some(3_600_123_456),
            ),
            (
                "2026-01-01T10:30:00+01:99",
                "2026-01-01 10:30:00",
                Some(9_540_000_000),
            ),
            (
                "2026-01-01T10:30:00+00:00:60",
                "2026-01-01 10:30:00",
                Some(60_000_000),
            ),
        ];
        for (s, naive, off) in ok {
            let (n, o) = fromisoformat_parts(s).unwrap();
            assert_eq!((n.to_string().as_str(), o), (naive, off), "{s}");
        }
        for bad in [
            "2026-01-01T10:3000",
            "2026-01-01T1030:00",
            "2026-01-01T10:30.5",
            "2026-01-01T10:30:00+01:3",
            "2026-01-01T10:30:00Z+01:00",
            "2026-01-01T10:30:00+01:30.5",
            "2026-01-01Z",
            "2026-01-01T10:30:00z",
            "2026-01-01T10:30:00.5 +01:00",
            "2026-01-01T10:30:00  +01:00",
            "2026-01-01T10:30:00+01:00 ",
        ] {
            assert_eq!(
                fromisoformat_parts(bad).unwrap_err(),
                format!("Invalid isoformat string: '{bad}'")
            );
        }
    }

    #[test]
    fn masked_json_reserializes_like_python() {
        assert_eq!(
            masked_json(Some(r#"{"api_key": "s", "n": 1e2, "x": [2.50]}"#)).unwrap(),
            r#"{"api_key": "***", "n": 100.0, "x": [2.5]}"#
        );
        assert_eq!(masked_json(Some("not json{")).unwrap(), "not json{");
        assert_eq!(masked_json(None), None);
    }

    /// Clearing the DLQ removes only status 'dlq' rows and counts them. Needs Postgres (`DATABASE_URL`); skipped without it.
    #[tokio::test]
    async fn delete_dead_letters_removes_only_dlq_rows() {
        let Ok(url) = std::env::var("DATABASE_URL") else {
            return eprintln!("skipped: no DATABASE_URL");
        };
        let admin = sqlx::PgPool::connect(&url).await.unwrap();
        let name = format!("hw_dlq_test_{}", std::process::id());
        for sql in [
            format!("DROP DATABASE IF EXISTS {name}"),
            format!("CREATE DATABASE {name}"),
        ] {
            sqlx::raw_sql(sqlx::AssertSqlSafe(sql))
                .execute(&admin)
                .await
                .unwrap();
        }
        let opts: sqlx::postgres::PgConnectOptions = url.parse().unwrap();
        let db = sqlx::PgPool::connect_with(opts.database(&name))
            .await
            .unwrap();
        crate::migrate::upgrade(&db).await.unwrap();
        sqlx::raw_sql(
            r#"INSERT INTO webhook_config (id, name, bearer_token) VALUES ('cfg-1', 'one', 'token');
               INSERT INTO webhook_log (id, config_id, request_id, payload, status, created_at) VALUES
                 ('dlq-1', 'cfg-1', 'r1', '{}', 'dlq', '2026-01-01'),
                 ('dlq-2', 'cfg-1', 'r2', '{}', 'dlq', '2026-01-01'),
                 ('ok-1', 'cfg-1', 'r3', '{}', 'processed', '2026-01-01'),
                 ('err-1', 'cfg-1', 'r4', '{}', 'error', '2026-01-01');"#,
        )
        .execute(&db)
        .await
        .unwrap();

        assert_eq!(delete_dead_letters(&db, "tester").await.unwrap(), 2);
        let left: Vec<String> = sqlx::query_scalar("SELECT id FROM webhook_log ORDER BY id")
            .fetch_all(&db)
            .await
            .unwrap();
        assert_eq!(left, ["err-1", "ok-1"]);
        assert_eq!(delete_dead_letters(&db, "tester").await.unwrap(), 0);

        db.close().await;
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!("DROP DATABASE {name}")))
            .execute(&admin)
            .await
            .unwrap();
    }
}
