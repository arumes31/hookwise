//! Transactional outbox for durable task dispatch (services/delivery_queue.py): the task
//! intent is committed with its delivery log, then pushed to the job queue.

use chrono::{Duration, Utc};
use serde_json::{Map, Value as Json, json};
use sqlx::Row;

use crate::app::App;
use crate::models::{new_id, now_naive};

/// Staged task intent: (outbox id, log id) once the row exists.
pub struct Staged {
    pub outbox_id: Option<String>,
}

/// `stage_delivery` inside `tx`: insert the log (already built by the caller), stage
/// Forwarding, and either mark the log skipped or stage the outbox row.
pub async fn stage_delivery(
    tx: &mut sqlx::PgConnection,
    log_id: &str,
    config_id: &str,
    request_id: &str,
    data: &Json,
    source_ip: Option<&str>,
    headers: Option<&Json>,
) -> anyhow::Result<Staged> {
    crate::forwarding::stage_customer_deliveries(tx, log_id, config_id, request_id, data).await?;
    let cw_enabled: Option<bool> =
        sqlx::query_scalar("SELECT connectwise_delivery_enabled FROM webhook_config WHERE id = $1")
            .bind(config_id)
            .fetch_optional(&mut *tx)
            .await?;
    if cw_enabled == Some(false) {
        let now = now_naive();
        sqlx::query("UPDATE webhook_config SET last_seen_at = $1, last_ip = COALESCE($2, last_ip) WHERE id = $3")
            .bind(now)
            .bind(source_ip.filter(|s| !s.is_empty()))
            .bind(config_id)
            .execute(&mut *tx)
            .await?;
        sqlx::query(
            "UPDATE webhook_log SET status = 'skipped', action = 'forwarding', \
             error_message = 'ConnectWise delivery disabled; Forwarding evaluated independently.', completed_at = $1 WHERE id = $2",
        )
        .bind(now)
        .bind(log_id)
        .execute(&mut *tx)
        .await?;
        return Ok(Staged { outbox_id: None });
    }
    let mut args = Map::new();
    args.insert("config_id".into(), json!(config_id));
    args.insert("data".into(), data.clone());
    args.insert("request_id".into(), json!(request_id));
    args.insert(
        "source_ip".into(),
        source_ip.map_or(Json::Null, |s| json!(s)),
    );
    args.insert("headers".into(), headers.cloned().unwrap_or(Json::Null));
    args.insert("log_id".into(), json!(log_id));
    let id = new_id();
    // commit_and_dispatch claims the row in the same transaction ("dispatching").
    sqlx::query(
        "INSERT INTO delivery_outbox (id, log_id, task_name, arguments, status, attempts, last_error, created_at, dispatched_at) \
         VALUES ($1, $2, 'hookwise.process_webhook', $3, 'dispatching', 0, NULL, $4, $4)",
    )
    .bind(&id)
    .bind(log_id)
    .bind(crate::pyjson::dumps(&Json::Object(args), crate::pyjson::COMPACT))
    .bind(now_naive())
    .execute(&mut *tx)
    .await?;
    Ok(Staged {
        outbox_id: Some(id),
    })
}

/// `dispatch_outbox`: push one committed outbox row to the queue and record the result.
pub async fn dispatch_outbox(app: &App, outbox_id: &str) -> anyhow::Result<bool> {
    let db = &app.db;
    let row = sqlx::query(
        "SELECT log_id, arguments, attempts, status FROM delivery_outbox WHERE id = $1",
    )
    .bind(outbox_id)
    .fetch_optional(db)
    .await?;
    let Some(row) = row else { return Ok(false) };
    // Only a claimed row is pushed: one that another dispatcher finished has no arguments left.
    let status: String = row.get("status");
    if status != "dispatching" {
        return Ok(status != "pending");
    }
    let log_id: String = row.get("log_id");
    let arguments: String = row.get("arguments");
    let attempts: i32 = row.get("attempts");
    let attempts = attempts + 1;
    let config_id: Option<String> =
        sqlx::query_scalar("SELECT config_id FROM webhook_log WHERE id = $1")
            .bind(&log_id)
            .fetch_optional(db)
            .await?;
    let Some(config_id) = config_id else {
        sqlx::query("DELETE FROM delivery_outbox WHERE id = $1")
            .bind(outbox_id)
            .execute(db)
            .await?;
        return Ok(false);
    };
    let cfg = sqlx::query("SELECT is_enabled, archived_at IS NOT NULL AS archived, connectwise_delivery_enabled FROM webhook_config WHERE id = $1")
        .bind(&config_id)
        .fetch_optional(db)
        .await?;
    let cancel = cfg.and_then(|c| {
        let (enabled, archived, cw): (bool, bool, bool) = (
            c.get("is_enabled"),
            c.get("archived"),
            c.get("connectwise_delivery_enabled"),
        );
        if !enabled || archived {
            Some("Endpoint paused or archived before dispatch.")
        } else if !cw {
            Some("ConnectWise delivery disabled before dispatch.")
        } else {
            None
        }
    });
    if let Some(reason) = cancel {
        let mut tx = db.begin().await?;
        sqlx::query("UPDATE delivery_outbox SET attempts = $1, status = 'cancelled', arguments = '{}' WHERE id = $2").bind(attempts).bind(outbox_id).execute(&mut *tx).await?;
        sqlx::query("UPDATE webhook_log SET status = 'skipped', error_message = $1, completed_at = $2 WHERE id = $3").bind(reason).bind(now_naive()).bind(&log_id).execute(&mut *tx).await?;
        tx.commit().await?;
        return Ok(true);
    }
    let pushed: anyhow::Result<()> = async {
        let Json::Object(mut args) = crate::pyjson::loads(&arguments)? else {
            anyhow::bail!("TypeError: arguments are not an object")
        };
        let config = args
            .shift_remove("config_id")
            .ok_or_else(|| anyhow::anyhow!("KeyError: 'config_id'"))?;
        let data = args
            .shift_remove("data")
            .ok_or_else(|| anyhow::anyhow!("KeyError: 'data'"))?;
        let request_id = args
            .shift_remove("request_id")
            .ok_or_else(|| anyhow::anyhow!("KeyError: 'request_id'"))?;
        let kwargs: Map<String, Json> = args.into_iter().filter(|(_, v)| !v.is_null()).collect();
        crate::jobs::enqueue(
            &app.redis,
            "hookwise.process_webhook",
            vec![config, data, request_id],
            kwargs,
        )
        .await?;
        Ok(())
    }
    .await;
    // Opened after the push, so no transaction stays open while Redis answers; it commits the
    // same rows as before.
    let mut tx = db.begin().await?;
    if let Err(e) = pushed {
        let msg: String = format!("{e}").chars().take(2000).collect();
        let kept = sqlx::query("UPDATE delivery_outbox SET attempts = $1, status = 'pending', last_error = $2 WHERE id = $3 AND status = 'dispatching'").bind(attempts).bind(msg).bind(outbox_id).execute(&mut *tx).await?;
        if kept.rows_affected() == 0 {
            // Another dispatcher finished or reclaimed the row meanwhile; its result stands.
            return Ok(true);
        }
        sqlx::query("UPDATE webhook_log SET status = 'enqueue_failed', error_type = 'task_enqueue_failed', error_message = 'Task broker unavailable; durable outbox will retry.' WHERE id = $1")
            .bind(&log_id)
            .execute(&mut *tx)
            .await?;
        tx.commit().await?;
        return Ok(false);
    }
    let now = now_naive();
    // The job carries the payload now; the outbox keeps no second copy of it.
    sqlx::query("UPDATE delivery_outbox SET attempts = $1, status = 'dispatched', last_error = NULL, dispatched_at = $2, arguments = '{}' WHERE id = $3").bind(attempts).bind(now).bind(outbox_id).execute(&mut *tx).await?;
    // A worker may already have picked the job up and moved the log on ("processing" and
    // later): only a log still waiting for the queue becomes "queued" and loses its error.
    sqlx::query(
        "UPDATE webhook_log SET queued_at = $1, \
         status = CASE WHEN status IN ('pending_enqueue', 'enqueue_failed') THEN 'queued' ELSE status END, \
         error_type = CASE WHEN status IN ('pending_enqueue', 'enqueue_failed') THEN NULL ELSE error_type END, \
         error_message = CASE WHEN status IN ('pending_enqueue', 'enqueue_failed') THEN NULL ELSE error_message END \
         WHERE id = $2",
    )
    .bind(now)
    .bind(&log_id)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    Ok(true)
}

/// Claims older than this are treated as abandoned by a crashed dispatcher.
pub const CLAIM_TIMEOUT_SECONDS: i64 = 300;

/// `dispatch_pending(limit)`: (dispatched, failed).
pub async fn dispatch_pending(app: &App, limit: i64) -> anyhow::Result<(usize, usize)> {
    let db = &app.db;
    let cutoff = (Utc::now() - Duration::seconds(CLAIM_TIMEOUT_SECONDS)).naive_utc();
    sqlx::query("UPDATE delivery_outbox SET status = 'pending' WHERE status = 'dispatching' AND dispatched_at < $1").bind(cutoff).execute(db).await?;
    let mut tx = db.begin().await?;
    let ids: Vec<String> = sqlx::query_scalar("SELECT id FROM delivery_outbox WHERE status = 'pending' ORDER BY created_at ASC LIMIT $1 FOR UPDATE SKIP LOCKED")
        .bind(limit.clamp(1, 500))
        .fetch_all(&mut *tx)
        .await?;
    if ids.is_empty() {
        return Ok((0, 0));
    }
    sqlx::query(
        "UPDATE delivery_outbox SET status = 'dispatching', dispatched_at = $1 WHERE id = ANY($2)",
    )
    .bind(now_naive())
    .bind(&ids)
    .execute(&mut *tx)
    .await?;
    tx.commit().await?;
    let mut ok = 0;
    for id in &ids {
        if dispatch_outbox(app, id).await? {
            ok += 1;
        }
    }
    Ok((ok, ids.len() - ok))
}
