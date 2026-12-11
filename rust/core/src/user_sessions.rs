//! Server-side registry of revocable browser sessions in Redis (user_sessions.py), same keys
//! and JSON records.

use chrono::{DateTime, Utc};
use redis::AsyncCommands;
use serde_json::{Map, Value as Json, json};

use crate::models::User;
use crate::pyjson;
use crate::web::Ctx;

const SESSION_PREFIX: &str = "hookwise:user-session:";
const USER_SET_PREFIX: &str = "hookwise:user-sessions:";
const REVOKED_PREFIX: &str = "hookwise:revoked-session:";
const ACCOUNT_REVOKED_PREFIX: &str = "hookwise:user-sessions-revoked-at:";
const ACCOUNT_REVOKED_BY_PREFIX: &str = "hookwise:user-sessions-revoked-by:";
const TOUCH_INTERVAL_SECONDS: i64 = 60;
/// max(30 days, Flask's 31-day cookie lifetime) + 1 day margin.
pub const RETENTION_SECONDS: u64 = 31 * 86400 + 86400;
pub const SESSION_STARTED_AT: &str = "session_started_at";

#[derive(Debug)]
pub struct RevocationError(pub String);

pub fn now_iso() -> String {
    crate::templates::isoformat(&Utc::now().naive_utc(), true, 'T')
}

/// `time.time()` as the JSON number Python stores.
pub fn time_number() -> Json {
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs_f64();
    float_json(secs)
}

pub fn float_json(f: f64) -> Json {
    pyjson::float_value(f)
}

fn request_metadata(cx: &Ctx) -> (String, String) {
    // remote_addr already honours X-Forwarded-For when (and only when) the proxy is trusted.
    let ip = if cx.remote_addr.is_empty() {
        "Unknown".into()
    } else {
        cx.remote_addr.clone()
    };
    let ua = cx
        .header("user-agent")
        .filter(|u| !u.is_empty())
        .unwrap_or("Unknown browser");
    (
        ip.chars().take(64).collect(),
        ua.chars().take(300).collect(),
    )
}

async fn write(cx: &Ctx, record: &Map<String, Json>) -> redis::RedisResult<()> {
    let id = record
        .get("id")
        .and_then(Json::as_str)
        .unwrap_or_default()
        .to_string();
    let user_id = record
        .get("user_id")
        .and_then(Json::as_str)
        .unwrap_or_default()
        .to_string();
    let payload = pyjson::dumps(&Json::Object(record.clone()), pyjson::COMPACT);
    let mut r = cx.app.redis.clone();
    redis::pipe()
        .set_ex(format!("{SESSION_PREFIX}{id}"), payload, RETENTION_SECONDS)
        .ignore()
        .sadd(format!("{USER_SET_PREFIX}{user_id}"), &id)
        .ignore()
        .expire(
            format!("{USER_SET_PREFIX}{user_id}"),
            RETENTION_SECONDS as i64,
        )
        .ignore()
        .query_async::<()>(&mut r)
        .await
}

pub fn token_urlsafe(nbytes: usize) -> String {
    use base64::Engine;
    let mut b = vec![0u8; nbytes];
    rand::RngExt::fill(&mut rand::rng(), &mut b[..]);
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}

/// `start_user_session(user)`.
pub async fn start(cx: &mut Ctx, user: &User) -> String {
    let session_id = token_urlsafe(32);
    let ts = now_iso();
    let (ip, ua) = request_metadata(cx);
    let source = {
        let q = user.quelle();
        if q.is_empty() { "local".to_string() } else { q }
    };
    let mut record = Map::new();
    record.insert("id".into(), json!(session_id));
    record.insert("user_id".into(), json!(user.id));
    record.insert("username".into(), json!(user.username));
    record.insert("auth_source".into(), json!(source));
    record.insert("created_at".into(), json!(ts));
    record.insert("last_seen_at".into(), json!(ts));
    record.insert("ip_address".into(), json!(ip));
    record.insert("user_agent".into(), json!(ua));
    cx.session.set("session_id", json!(session_id));
    cx.session.set("auth_source", json!(source));
    cx.session.set(SESSION_STARTED_AT, time_number());
    let mut r = cx.app.redis.clone();
    let res: redis::RedisResult<()> = async {
        r.del::<_, ()>(format!("{REVOKED_PREFIX}{session_id}"))
            .await?;
        write(cx, &record).await
    }
    .await;
    if let Err(e) = res {
        tracing::error!("Unable to register the authenticated user session: {e}");
    }
    session_id
}

async fn account_revoked_at(cx: &Ctx, user_id: &str) -> redis::RedisResult<Option<f64>> {
    let mut r = cx.app.redis.clone();
    let raw: Option<String> = r.get(format!("{ACCOUNT_REVOKED_PREFIX}{user_id}")).await?;
    Ok(raw.map(|s| s.parse::<f64>().unwrap_or(f64::INFINITY)))
}

fn started_before(cx: &mut Ctx, revoked_at: Option<f64>) -> bool {
    let Some(at) = revoked_at else { return false };
    match cx.session.get(SESSION_STARTED_AT) {
        Some(Json::Number(n)) => n.as_f64().is_some_and(|s| s < at),
        _ => true,
    }
}

fn as_id(v: &Json) -> String {
    match v {
        Json::String(s) => s.clone(),
        other => crate::pyjson::dumps(other, crate::pyjson::DUMPS),
    }
}

/// `ensure_user_session()`. A database error loading the account propagates (the 500 page),
/// as `User.query.get` raised in Python; it is not a deleted account.
pub async fn ensure(cx: &mut Ctx) -> sqlx::Result<bool> {
    let Some(user_id) = cx
        .session
        .get("user_id")
        .filter(|v| crate::pyjson::truthy(v))
        .cloned()
    else {
        return Ok(false);
    };
    let user_id = as_id(&user_id);
    let session_id = cx
        .session
        .get("session_id")
        .filter(|v| crate::pyjson::truthy(v))
        .map(as_id);
    let user = User::get(&cx.app.db, &user_id).await?;
    match &user {
        None => {
            if session_id.is_some()
                || cx.session.get("perms_uid").and_then(Json::as_str) == Some(user_id.as_str())
            {
                return Ok(false);
            }
        }
        Some(u) if !u.aktiv() => return Ok(false),
        _ => {}
    }
    let Some(session_id) = session_id else {
        match account_revoked_at(cx, &user_id).await {
            Ok(Some(_)) => return Ok(false),
            Ok(None) => {}
            Err(e) => {
                tracing::error!("Unable to check account-wide session revocation: {e}");
                return Ok(false);
            }
        }
        if let Some(u) = &user {
            start(cx, u).await;
        }
        return Ok(true);
    };
    let res: anyhow::Result<bool> = async {
        let mut r = cx.app.redis.clone();
        let revoked: Option<String> = r.get(format!("{REVOKED_PREFIX}{session_id}")).await?;
        if revoked.is_some_and(|v| !v.is_empty()) {
            return Ok(false);
        }
        let raw: Option<String> = r.get(format!("{SESSION_PREFIX}{session_id}")).await?;
        let Some(raw) = raw else {
            let at = account_revoked_at(cx, &user_id).await?;
            if started_before(cx, at) {
                return Ok(false);
            }
            if let Some(u) = &user {
                start(cx, u).await;
            }
            return Ok(true);
        };
        let mut record: Map<String, Json> = match pyjson::loads(&raw)? {
            Json::Object(m) => m,
            _ => anyhow::bail!("session record is not an object"),
        };
        if record.get("user_id").map(as_id).as_deref() != Some(user_id.as_str()) {
            return Ok(false);
        }
        // A session registered just after a revocation's member snapshot has no marker of its own:
        // the account-wide cutoff still ends it (the revoking session itself is exempt).
        let started_at = cx.session.get(SESSION_STARTED_AT).and_then(Json::as_f64);
        if session_superseded(&mut r, &user_id, Some(&session_id), started_at).await? {
            return Ok(false);
        }
        let last_seen = record
            .get("last_seen_at")
            .and_then(Json::as_str)
            .unwrap_or_default()
            .to_string();
        let last_seen = DateTime::parse_from_rfc3339(&last_seen)?;
        if (Utc::now() - last_seen.with_timezone(&Utc)).num_milliseconds()
            >= TOUCH_INTERVAL_SECONDS * 1000
        {
            let (ip, ua) = request_metadata(cx);
            record.insert("last_seen_at".into(), json!(now_iso()));
            record.insert("ip_address".into(), json!(ip));
            record.insert("user_agent".into(), json!(ua));
            // The revocation check already passed; a failed touch only leaves last_seen stale.
            if let Err(e) = write(cx, &record).await {
                tracing::warn!("Unable to refresh the session record: {e}");
            }
        }
        Ok(true)
    }
    .await;
    match res {
        Ok(v) => Ok(v),
        Err(e) => {
            // Fail closed without signing the user out: the request errors, the session survives
            // a brief Redis outage, and a revoked one is never accepted unverified.
            tracing::error!("Unable to validate the user session registry: {e:#}");
            Err(sqlx::Error::Protocol(format!(
                "session registry unavailable: {e}"
            )))
        }
    }
}

/// `list_user_sessions(user_id)`.
pub async fn list(cx: &mut Ctx, user_id: &str) -> Vec<Map<String, Json>> {
    let current = cx
        .session
        .get("session_id")
        .filter(|v| crate::pyjson::truthy(v))
        .map(as_id)
        .unwrap_or_default();
    let mut records: Vec<Map<String, Json>> = Vec::new();
    let res: anyhow::Result<()> = async {
        let mut r = cx.app.redis.clone();
        let members: Vec<String> = r.smembers(format!("{USER_SET_PREFIX}{user_id}")).await?;
        for sid in members {
            let raw: Option<String> = r.get(format!("{SESSION_PREFIX}{sid}")).await?;
            let Some(raw) = raw else {
                r.srem::<_, _, ()>(format!("{USER_SET_PREFIX}{user_id}"), &sid)
                    .await?;
                continue;
            };
            let Json::Object(mut rec) = pyjson::loads(&raw)? else {
                continue;
            };
            if rec.get("user_id").map(as_id).as_deref() != Some(user_id) {
                continue;
            }
            rec.insert("current".into(), json!(sid == current));
            records.push(rec);
        }
        Ok(())
    }
    .await;
    if let Err(e) = res {
        tracing::error!("Unable to list active user sessions: {e:#}");
    }
    if !current.is_empty()
        && !records
            .iter()
            .any(|r| r.get("current") == Some(&json!(true)))
    {
        let ts = now_iso();
        let (ip, ua) = request_metadata(cx);
        let username = cx
            .session
            .get("username")
            .filter(|v| crate::pyjson::truthy(v))
            .map(as_id)
            .unwrap_or_default();
        let source = cx
            .session
            .get("auth_source")
            .filter(|v| crate::pyjson::truthy(v))
            .map(as_id)
            .unwrap_or_else(|| "local".into());
        let mut rec = Map::new();
        rec.insert("id".into(), json!(current));
        rec.insert("user_id".into(), json!(user_id));
        rec.insert("username".into(), json!(username));
        rec.insert("auth_source".into(), json!(source));
        rec.insert("created_at".into(), json!(ts));
        rec.insert("last_seen_at".into(), json!(ts));
        rec.insert("current".into(), json!(true));
        rec.insert("ip_address".into(), json!(ip));
        rec.insert("user_agent".into(), json!(ua));
        records.push(rec);
    }
    // Python sorts by (not current, str(created_at)); smembers order breaks ties, as there.
    records.sort_by(|a, b| {
        let key = |r: &Map<String, Json>| {
            (
                r.get("current") != Some(&json!(true)),
                r.get("created_at")
                    .and_then(Json::as_str)
                    .unwrap_or("")
                    .to_string(),
            )
        };
        key(a).cmp(&key(b))
    });
    records
}

/// `revoke_user_session(user_id, session_id)`.
pub async fn revoke(cx: &Ctx, user_id: &str, session_id: &str) -> bool {
    let res: anyhow::Result<bool> = async {
        let mut r = cx.app.redis.clone();
        let raw: Option<String> = r.get(format!("{SESSION_PREFIX}{session_id}")).await?;
        let Some(raw) = raw else { return Ok(false) };
        let rec = pyjson::loads(&raw)?;
        if rec.get("user_id").map(as_id).as_deref() != Some(user_id) {
            return Ok(false);
        }
        redis::pipe()
            .set_ex(
                format!("{REVOKED_PREFIX}{session_id}"),
                "1",
                RETENTION_SECONDS,
            )
            .ignore()
            .del(format!("{SESSION_PREFIX}{session_id}"))
            .ignore()
            .srem(format!("{USER_SET_PREFIX}{user_id}"), session_id)
            .ignore()
            .query_async::<()>(&mut r)
            .await?;
        Ok(true)
    }
    .await;
    res.unwrap_or_else(|e| {
        tracing::error!("Unable to revoke user session: {e:#}");
        false
    })
}

/// `revoke_other_sessions(user_id, current_session_id)`; Err is SessionRevocationError.
pub async fn revoke_others(
    cx: &mut Ctx,
    user_id: &str,
    current: &str,
) -> Result<usize, RevocationError> {
    let mut r = cx.app.redis.clone();
    let mut revoked_at = None;
    let res = revoke_in_registry(&mut r, user_id, current, &mut revoked_at).await;
    // Python moves the revoking session's start past the marker as soon as it is written.
    if let Some(at) = revoked_at
        && !current.is_empty()
        && cx.session.get("session_id").map(as_id).as_deref() == Some(current)
    {
        cx.session.set(SESSION_STARTED_AT, float_json(at));
    }
    res
}

/// `revoke_all_user_sessions(user_id)` outside a request (CLI password reset).
pub async fn revoke_all(
    r: &mut redis::aio::ConnectionManager,
    user_id: &str,
) -> Result<usize, RevocationError> {
    revoke_in_registry(r, user_id, "", &mut None).await
}

/// The Redis side of `revoke_other_sessions`; `revoked_at` is set once the marker is written.
async fn revoke_in_registry(
    r: &mut redis::aio::ConnectionManager,
    user_id: &str,
    current: &str,
    revoked_at_out: &mut Option<f64>,
) -> Result<usize, RevocationError> {
    let res: anyhow::Result<std::result::Result<usize, RevocationError>> = async {
        let user_key = format!("{USER_SET_PREFIX}{user_id}");
        let members: Vec<String> = r.smembers(&user_key).await?;
        let (mut targets, mut stale) = (Vec::new(), Vec::new());
        for sid in members {
            if sid == current {
                continue;
            }
            let raw: Option<String> = r.get(format!("{SESSION_PREFIX}{sid}")).await?;
            let Some(raw) = raw else {
                stale.push(sid);
                continue;
            };
            let rec = pyjson::loads(&raw)?;
            if rec.get("user_id").map(as_id).as_deref() != Some(user_id) {
                return Ok(Err(RevocationError(
                    "Session registry ownership mismatch".into(),
                )));
            }
            targets.push(sid);
        }
        let revoked_at = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs_f64();
        r.set_ex::<_, _, ()>(
            format!("{ACCOUNT_REVOKED_PREFIX}{user_id}"),
            pyjson::float_repr(revoked_at),
            RETENTION_SECONDS,
        )
        .await?;
        r.set_ex::<_, _, ()>(
            format!("{ACCOUNT_REVOKED_BY_PREFIX}{user_id}"),
            if current.is_empty() { "-" } else { current },
            RETENTION_SECONDS,
        )
        .await?;
        *revoked_at_out = Some(revoked_at);
        let marker: Option<String> = r.get(format!("{ACCOUNT_REVOKED_PREFIX}{user_id}")).await?;
        if marker.is_none_or(|m| m.is_empty()) {
            return Ok(Err(RevocationError(
                "Account-wide session revocation could not be verified".into(),
            )));
        }
        if targets.is_empty() && stale.is_empty() {
            return Ok(Ok(0));
        }
        let mut pipe = redis::pipe();
        for sid in &stale {
            pipe.srem(&user_key, sid).ignore();
        }
        for sid in &targets {
            pipe.set_ex(format!("{REVOKED_PREFIX}{sid}"), "1", RETENTION_SECONDS)
                .ignore();
            pipe.del(format!("{SESSION_PREFIX}{sid}")).ignore();
            pipe.srem(&user_key, sid).ignore();
        }
        pipe.query_async::<()>(&mut *r).await?;
        let remaining: Vec<String> = r.smembers(&user_key).await?;
        for sid in &targets {
            let still: Option<String> = r.get(format!("{SESSION_PREFIX}{sid}")).await?;
            let marked: Option<String> = r.get(format!("{REVOKED_PREFIX}{sid}")).await?;
            if still.is_some() || marked.is_none_or(|m| m.is_empty()) || remaining.contains(sid) {
                return Ok(Err(RevocationError(
                    "Session revocation could not be verified".into(),
                )));
            }
        }
        if stale.iter().any(|s| remaining.contains(s)) {
            return Ok(Err(RevocationError(
                "Stale session registry entries could not be removed".into(),
            )));
        }
        Ok(Ok(targets.len()))
    }
    .await;
    match res {
        Ok(Ok(n)) => Ok(n),
        Ok(Err(e)) => {
            tracing::error!("Unable to revoke all other user sessions: {}", e.0);
            Err(e)
        }
        Err(e) => {
            tracing::error!("Unable to revoke all other user sessions: {e:#}");
            Err(RevocationError("Session registry is unavailable".into()))
        }
    }
}

/// `revoke_current_session()` during logout.
pub async fn revoke_current(cx: &mut Ctx) {
    let uid = cx
        .session
        .get("user_id")
        .filter(|v| crate::pyjson::truthy(v))
        .map(as_id);
    let sid = cx
        .session
        .get("session_id")
        .filter(|v| crate::pyjson::truthy(v))
        .map(as_id);
    if let (Some(u), Some(s)) = (uid, sid) {
        revoke(cx, &u, &s).await;
    }
}

/// `session_revoked(session_id)` for Socket.IO; a Redis error propagates (the sweep then
/// disconnects the socket).
pub async fn session_revoked(
    cx_redis: &mut redis::aio::ConnectionManager,
    session_id: &str,
) -> redis::RedisResult<bool> {
    let v: Option<String> = cx_redis
        .get(format!("{REVOKED_PREFIX}{session_id}"))
        .await?;
    Ok(v.is_some_and(|s| !s.is_empty()))
}

/// `session_superseded(user_id, session_id, started_at)`; a Redis error propagates.
pub async fn session_superseded(
    r: &mut redis::aio::ConnectionManager,
    user_id: &str,
    session_id: Option<&str>,
    started_at: Option<f64>,
) -> redis::RedisResult<bool> {
    let raw: Option<String> = r.get(format!("{ACCOUNT_REVOKED_PREFIX}{user_id}")).await?;
    let Some(raw) = raw else { return Ok(false) };
    let at = raw.parse::<f64>().unwrap_or(f64::INFINITY);
    if let Some(sid) = session_id.filter(|s| !s.is_empty()) {
        let by: Option<String> = r
            .get(format!("{ACCOUNT_REVOKED_BY_PREFIX}{user_id}"))
            .await?;
        if by.as_deref() == Some(sid) {
            return Ok(false);
        }
    }
    Ok(started_at.is_none_or(|s| s < at))
}
