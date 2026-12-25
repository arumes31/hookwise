//! System settings, maintenance mode, admin tools and configuration backups: the handlers
//! admin_api.py and backup_api.py register (implemented in api.py) and services/backups.py.

use minijinja::Value;
use redis::AsyncCommands;
use serde_json::{Map, Value as Json, json};
use sha2::{Digest, Sha256};

use crate::backups::{self, MAX_BACKUP_BYTES, RestoreErr};
use crate::db;
use crate::pystr::strip;
use crate::routes::url;
use crate::web::{Ctx, Fail, Resp, Result, render_page, werkzeug_error};
use crate::{jobs, pyint, pyurl};

const MAX_LOG_RETENTION_DAYS: i128 = 3650;
const MASTER_API_KEY_HASH: &str = "hookwise_master_api_key_sha256";
const LEGACY_MASTER_API_KEY: &str = "hookwise_master_api_key";
const CIPP_EXCLUDE_KEY: &str = "hookwise_cipp_app_certificate_exclude_names";
const MAINTENANCE_KEY: &str = "hookwise_maintenance_mode";

pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Option<Result<Resp>> {
    Some(match endpoint {
        "main.settings" => settings(cx).await,
        "main.update_settings" => update_settings(cx).await,
        "main.admin_maintenance" => admin_maintenance(cx).await,
        "main.maintenance_mode" => maintenance_mode(cx).await,
        "main.clear_cache" => clear_cache(cx).await,
        "main.generate_api_key" => generate_api_key(cx).await,
        "main.llm_test" => llm_test(cx).await,
        "main.llm_test_status" => llm_test_status(cx).await,
        "main.submit_feedback" => submit_feedback(cx).await,
        "main.trigger_timeout_check" => trigger_timeout_check(cx).await,
        "main.backup_config" => backup_config(cx).await,
        "main.restore_config" => restore_config(cx).await,
        _ => return None,
    })
}

/// `redis_client.get(key)` decoded when truthy.
async fn redis_text(cx: &Ctx, key: &str) -> Result<Option<String>> {
    let mut r = cx.app.redis.clone();
    let raw: Option<Vec<u8>> = r.get(key).await?;
    match raw.filter(|b| !b.is_empty()) {
        Some(b) => {
            Ok(Some(String::from_utf8(b).map_err(|e| {
                anyhow::anyhow!("'utf-8' codec can't decode: {e}")
            })?))
        }
        None => Ok(None),
    }
}

/// `_master_api_key_configured`: migrates a legacy plaintext key to its digest.
async fn master_api_key_configured(cx: &Ctx) -> Result<bool> {
    let mut r = cx.app.redis.clone();
    let legacy: Option<Vec<u8>> = r.get(LEGACY_MASTER_API_KEY).await?;
    if let Some(raw) = legacy.filter(|b| !b.is_empty()) {
        r.set::<_, _, ()>(MASTER_API_KEY_HASH, hex::encode(Sha256::digest(&raw)))
            .await?;
        r.del::<_, ()>(LEGACY_MASTER_API_KEY).await?;
        return Ok(true);
    }
    let hash: Option<Vec<u8>> = r.get(MASTER_API_KEY_HASH).await?;
    Ok(hash.is_some_and(|b| !b.is_empty()))
}

/// `_redacted_destination`.
fn redacted_destination(url: &str) -> String {
    if url.is_empty() {
        return String::new();
    }
    let netloc = pyurl::urlsplit(url).netloc;
    let bracketed = (netloc.contains('['), netloc.contains(']'));
    if bracketed.0 != bracketed.1 {
        return "configured".into();
    }
    let parts = pyurl::urlsplit(url);
    match parts.hostname() {
        Some(host) if !parts.scheme.is_empty() => format!("{}://{host}/…", parts.scheme),
        _ => "configured".into(),
    }
}

pub async fn settings(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let retention = match redis_text(cx, "hookwise_log_retention_days").await? {
        Some(v) => v,
        None => std::env::var("LOG_RETENTION_DAYS").unwrap_or_else(|_| "30".into()),
    };
    let health_webhook = redis_text(cx, "hookwise_health_webhook")
        .await?
        .unwrap_or_default();
    let exclude = redis_text(cx, CIPP_EXCLUDE_KEY).await?.unwrap_or_default();
    let configured = master_api_key_configured(cx).await?;
    render_page(
        cx,
        200,
        "settings.html",
        vec![
            ("log_retention_days", Value::from(retention)),
            ("master_api_key_configured", Value::from(configured)),
            (
                "health_webhook_configured",
                Value::from(!health_webhook.is_empty()),
            ),
            (
                "health_webhook_destination",
                Value::from(redacted_destination(&health_webhook)),
            ),
            ("cipp_app_certificate_exclude_names", Value::from(exclude)),
        ],
    )
    .await
}

pub async fn update_settings(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let retention = cx.form_get("log_retention_days");
    let health_webhook = cx.form_get("health_webhook");
    let exclude = cx
        .form_get("cipp_app_certificate_exclude_names")
        .unwrap_or_default();
    let mut days: Option<i128> = None;
    if let Some(raw) = retention.filter(|r| !r.is_empty()) {
        days = pyint::parse_int(strip(&raw)).filter(|d| (1..=MAX_LOG_RETENTION_DAYS).contains(d));
        if days.is_none() {
            cx.session.flash(&format!("Log retention must be a whole number of days between 1 and {MAX_LOG_RETENTION_DAYS}."), "danger");
            return Ok(Resp::redirect(&url("main.settings", &[]), 302));
        }
    }
    let health_webhook = health_webhook
        .map(|h| h.trim().to_string())
        .filter(|h| !h.is_empty());
    if let Some(h) = &health_webhook
        && crate::forwarding::validate_target_url(h).is_err()
    {
        cx.session.flash(
            "The health webhook must be an HTTPS URL on port 443 that points to a public address.",
            "danger",
        );
        return Ok(Resp::redirect(&url("main.settings", &[]), 302));
    }
    let mut r = cx.app.redis.clone();
    if let Some(d) = days {
        r.set::<_, _, ()>("hookwise_log_retention_days", d.to_string())
            .await?;
    }
    if let Some(h) = &health_webhook {
        r.set::<_, _, ()>("hookwise_health_webhook", h).await?;
    }
    r.set::<_, _, ()>(
        CIPP_EXCLUDE_KEY,
        crate::processing::cipp::parse_exclude_patterns(&exclude).join("\n"),
    )
    .await?;
    crate::auth::audit(
        cx,
        "settings_updated",
        None,
        &format!(
            "Settings updated (retention: {}, health webhook: {})",
            days.map_or("unchanged".into(), |d| format!("{d} days")),
            if health_webhook.is_some() {
                "changed"
            } else {
                "unchanged"
            }
        ),
    )
    .await?;
    cx.session
        .flash("Settings updated successfully!", "message");
    Ok(Resp::redirect(&url("main.settings", &[]), 302))
}

/// api.py `_wants_json` (not the error handlers' rule: no /api/ or Sec-Fetch-Dest check).
fn wants_json(cx: &Ctx) -> bool {
    cx.is_json()
        || cx.accept_best().as_deref() == Some("application/json")
        || cx.header("x-requested-with") == Some("XMLHttpRequest")
}

async fn maintenance_enabled(cx: &Ctx) -> Result<bool> {
    let mut r = cx.app.redis.clone();
    let mode: Option<Vec<u8>> = r.get(MAINTENANCE_KEY).await?;
    match mode.filter(|m| !m.is_empty()) {
        Some(m) => Ok(String::from_utf8(m).map_err(|e| anyhow::anyhow!("{e}"))? == "true"),
        None => Ok(false),
    }
}

pub async fn admin_maintenance(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let enabled = maintenance_enabled(cx).await?;
    if wants_json(cx) {
        return Ok(Resp::json(200, &json!({"maintenance_mode": enabled})));
    }
    let last = db::one(
        &cx.app.db,
        sqlx::query("SELECT id, config_id, action, \"user\", details, created_at FROM audit_log WHERE audit_log.action = $1 ORDER BY audit_log.created_at DESC LIMIT 1")
            .bind("maintenance_toggle"),
    )
    .await?;
    let last_change = last.map_or(Value::from(()), |r| r.value());
    render_page(
        cx,
        200,
        "admin_maintenance.html",
        vec![
            ("maintenance_mode", Value::from(enabled)),
            ("last_change", last_change),
        ],
    )
    .await
}

use crate::pyjson::py_str;

pub async fn maintenance_mode(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let requested: Option<Json> = if cx.is_json() {
        // `(source or {}).get("enabled")`: a truthy non-dict has no .get (AttributeError).
        match cx.json_silent() {
            Some(Json::Object(o)) => o.get("enabled").cloned(),
            Some(v) if crate::pyjson::truthy(&v) => {
                return Err(Fail::Error(anyhow::anyhow!(
                    "'{}' object has no attribute 'get'",
                    "list"
                )));
            }
            _ => None,
        }
    } else {
        cx.form_get("enabled").map(Json::String)
    };
    let new_state = match requested {
        None | Some(Json::Null) => !maintenance_enabled(cx).await?,
        Some(v) => ["true", "1", "on", "yes"].contains(&strip(&py_str(&v)).to_lowercase().as_str()),
    };
    let state_text = if new_state { "true" } else { "false" };
    let mut r = cx.app.redis.clone();
    r.set::<_, _, ()>(MAINTENANCE_KEY, state_text).await?;
    crate::auth::audit(
        cx,
        "maintenance_toggle",
        None,
        &format!("Maintenance mode set to {state_text}"),
    )
    .await?;
    if wants_json(cx) {
        return Ok(Resp::json(
            200,
            &json!({"status": "success", "maintenance_mode": new_state}),
        ));
    }
    if new_state {
        cx.session.flash("Maintenance mode enabled.", "warning");
    } else {
        cx.session.flash("Maintenance mode disabled.", "success");
    }
    Ok(Resp::redirect(&url("main.admin_maintenance", &[]), 302))
}

pub async fn clear_cache(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let outcome: anyhow::Result<usize> = async {
        let mut r = cx.app.redis.clone();
        let keys: Vec<Vec<u8>> = {
            let mut it = r.scan_match::<_, Vec<u8>>("hookwise_cw_*").await?;
            let mut keys = Vec::new();
            while let Some(k) = futures_util::StreamExt::next(&mut it).await {
                keys.push(k?);
            }
            keys
        };
        let mut count = 0;
        for k in keys {
            r.del::<_, ()>(k).await?;
            count += 1;
        }
        Ok(count)
    }
    .await;
    let outcome = match outcome {
        Ok(count) => crate::auth::audit(
            cx,
            "clear_cache",
            None,
            &format!("Cleared {count} ConnectWise API cache keys"),
        )
        .await
        .map(|_| count),
        Err(e) => Err(Fail::Error(e)),
    };
    match outcome {
        Ok(count) => Ok(Resp::json(
            200,
            &json!({"status": "success", "count": count}),
        )),
        Err(e) => {
            tracing::error!("Failed to clear ConnectWise cache: {e:?}");
            Ok(Resp::json(
                500,
                &json!({"status": "error", "message": "Failed to clear cache"}),
            ))
        }
    }
}

pub async fn generate_api_key(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let key = crate::user_sessions::token_urlsafe(64);
    let mut r = cx.app.redis.clone();
    r.set::<_, _, ()>(
        MASTER_API_KEY_HASH,
        hex::encode(Sha256::digest(key.as_bytes())),
    )
    .await?;
    r.del::<_, ()>(LEGACY_MASTER_API_KEY).await?;
    crate::auth::audit(
        cx,
        "generate_master_api_key",
        None,
        "New master API key generated",
    )
    .await?;
    Ok(Resp::json(
        200,
        &json!({"status": "success", "api_key": key}),
    ))
}

/// tasks.py `LLM_TASK_TIME_LIMIT`.
fn llm_task_time_limit() -> i64 {
    let raw = std::env::var("LLM_TIMEOUT").unwrap_or_else(|_| "900".into());
    let request = if !raw.is_empty() && raw.chars().all(|c| c.is_ascii_digit()) {
        raw.parse::<i64>().unwrap_or(900).max(1)
    } else {
        900
    };
    request + 15 + 15
}

pub async fn llm_test(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let Some(Json::Object(data)) = cx.json_silent() else {
        return Ok(Resp::json(
            400,
            &json!({"status": "error", "message": "JSON body as dictionary is required"}),
        ));
    };
    let prompt = data.get("prompt").cloned().unwrap_or(Json::Null);
    if !crate::pyjson::truthy(&prompt) {
        return Ok(Resp::json(
            400,
            &json!({"status": "error", "message": "Prompt is required"}),
        ));
    }
    match jobs::enqueue(
        &cx.app.redis,
        "hookwise.run_llm_test",
        vec![prompt],
        Map::new(),
    )
    .await
    {
        Ok(id) => Ok(Resp::json(
            202,
            &json!({"status": "pending", "task_id": id, "poll_after_ms": 2000, "timeout_seconds": llm_task_time_limit() + 30}),
        )),
        Err(e) => {
            tracing::error!("Failed to enqueue LLM diagnostic: {e}");
            Ok(Resp::json(
                503,
                &json!({"status": "error", "message": "Failed to enqueue LLM diagnostic"}),
            ))
        }
    }
}

/// How `llm_test_status` reports a Celery state and result.
pub fn llm_status_response(state: &str, result: &Json) -> (u16, Json) {
    match state {
        "PENDING" | "RECEIVED" | "STARTED" | "RETRY" => (
            200,
            json!({"status": "pending", "state": state.to_lowercase()}),
        ),
        "SUCCESS" if result.is_object() => (200, result.clone()),
        "SUCCESS" => (
            500,
            json!({"status": "error", "message": "LLM diagnostic returned an invalid result"}),
        ),
        other => (
            500,
            json!({"status": "error", "message": format!("LLM diagnostic failed: {other}")}),
        ),
    }
}

pub async fn llm_test_status(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let (state, result) = jobs::result(&cx.app.redis, cx.view_arg("task_id")).await;
    let (status, body) = llm_status_response(&state, &result);
    Ok(Resp::json(status, &body))
}

pub async fn submit_feedback(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    // `request.json`: a non-JSON body is 415, malformed JSON 400.
    if !cx.is_json() {
        return Ok(werkzeug_error(
            415,
            "Unsupported Media Type",
            "Did not attempt to load JSON data because the request Content-Type was not &#39;application/json&#39;.",
        ));
    }
    let data = crate::pyjson::loads_bytes(&cx.body).map_err(|_| Fail::Abort(400))?;
    let Json::Object(data) = data else {
        return Err(Fail::Error(anyhow::anyhow!(
            "feedback body has no attribute 'get'"
        )));
    };
    // The audit log is never pruned, so one entry stays small.
    let get = |k: &str, max: usize| -> String {
        let v = py_str(data.get(k).unwrap_or(&Json::Null));
        v.chars().take(max).collect()
    };
    let details = format!(
        "Feedback: {} | UA: {}",
        get("message", 2000),
        get("ua", 300)
    );
    crate::auth::audit(cx, "feedback_submitted", None, &details).await?;
    Ok(Resp::json(200, &json!({"status": "success"})))
}

pub async fn trigger_timeout_check(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    match jobs::enqueue(
        &cx.app.redis,
        "hookwise.check_webhook_timeouts",
        vec![],
        Map::new(),
    )
    .await
    {
        Ok(id) => Ok(Resp::json(
            200,
            &json!({"status": "success", "message": "Manual timeout check triggered in background.", "task_id": id}),
        )),
        Err(e) => {
            tracing::error!("Failed to enqueue timeout check: {e}");
            Ok(Resp::json(
                503,
                &json!({"status": "error", "message": "Failed to enqueue timeout check"}),
            ))
        }
    }
}

pub async fn backup_config(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let payload = backups::export_backup(&cx.app.db).await?;
    crate::auth::audit(cx, "backup_config", None, "Exported the configuration").await?;
    let mut resp = Resp::new(200, "application/vnd.hookwise.backup", payload);
    resp.add_header(
        "Content-Disposition",
        "attachment;filename=hookwise-config.hwbackup",
    );
    Ok(resp)
}

pub async fn restore_config(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let ct = cx.header("content-type").unwrap_or("").to_string();
    let upload = if ct.to_ascii_lowercase().starts_with("multipart/form-data") {
        crate::multipart::parts(&ct, &cx.body)
            .into_iter()
            .find(|p| p.name == "backup_file" && p.filename.is_some())
    } else {
        None
    };
    let Some(upload) = upload else {
        return Ok(Resp::json(
            400,
            &json!({"status": "error", "message": "No file"}),
        ));
    };
    let raw = &upload.data[..upload.data.len().min(MAX_BACKUP_BYTES + 1)];
    // Deviation from Python (ADR-010): an unauthenticated plaintext backup can rewrite endpoint
    // authentication, so it needs the permissions that do that directly, not settings:write alone.
    if backups::is_plaintext(raw) {
        let perms = crate::rbac::current_permissions(cx).await?;
        for p in ["endpoint:write", "secret:rotate"] {
            if !perms.contains(p) {
                return Ok(Resp::json(
                    403,
                    &json!({"error": format!("Missing permission: {p}"), "required": p}),
                ));
            }
        }
    }
    let outcome: std::result::Result<(usize, bool), RestoreErr> = async {
        let document = backups::parse_backup(raw)?;
        let mut tx = cx.app.db.begin().await?;
        let restored = backups::restore_backup(&mut tx, &document).await?;
        tx.commit().await?;
        Ok(restored)
    }
    .await;
    match outcome {
        Ok((count, bump)) => {
            if bump {
                crate::views::tenantmap::bump_revision(cx).await;
            }
            match crate::auth::audit(
                cx,
                "restore_config",
                None,
                &format!("Restored {count} endpoint configurations"),
            )
            .await
            {
                Ok(()) => Ok(Resp::json(
                    200,
                    &json!({"status": "success", "restored": count}),
                )),
                Err(e) => {
                    tracing::error!("Failed to import configuration: {e:?}");
                    Ok(Resp::json(
                        500,
                        &json!({"status": "error", "message": "Configuration import failed"}),
                    ))
                }
            }
        }
        Err(RestoreErr::Invalid(m)) => {
            tracing::warn!("Rejected configuration backup: {m}");
            Ok(Resp::json(
                400,
                &json!({"status": "error", "message": "Backup validation failed"}),
            ))
        }
        Err(RestoreErr::Other(e)) => {
            tracing::error!("Failed to import configuration: {e:?}");
            Ok(Resp::json(
                500,
                &json!({"status": "error", "message": "Configuration import failed"}),
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn llm_states() {
        assert_eq!(
            llm_status_response("STARTED", &Json::Null),
            (200, json!({"status": "pending", "state": "started"}))
        );
        assert_eq!(
            llm_status_response("SUCCESS", &json!({"status": "ok", "result": "x"})).1,
            json!({"status": "ok", "result": "x"})
        );
        assert_eq!(llm_status_response("SUCCESS", &json!("x")).0, 500);
        assert_eq!(
            llm_status_response("FAILURE", &Json::Null),
            (
                500,
                json!({"status": "error", "message": "LLM diagnostic failed: FAILURE"})
            )
        );
    }

    #[test]
    fn settings_helpers() {
        assert_eq!(
            redacted_destination("https://Discord.com/api/webhooks/1/secret"),
            "https://discord.com/…"
        );
        assert_eq!(redacted_destination("not a url"), "configured");
        assert_eq!(redacted_destination("http://[::1/x"), "configured");
        assert_eq!(redacted_destination(""), "");
        assert_eq!(
            crate::processing::cipp::parse_exclude_patterns(" A*\r\na*\n\nB \u{2028}C"),
            vec!["A*", "B", "C"]
        );
    }
}
