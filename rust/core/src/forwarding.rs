//! Forwarding (customer webhooks) service: staging alarms at ingest and delivering them
//! (services/customer_webhooks.py). Owned by the forwarding port; stubs until then.

use serde_json::Value as Json;

/// `stage_customer_deliveries(log, data)`: persist matching alarms in the ingest transaction.
pub async fn stage_customer_deliveries(tx: &mut sqlx::PgConnection, log_id: &str, config_id: &str, request_id: &str, data: &Json) -> anyhow::Result<()> {
    let _ = (tx, log_id, config_id, request_id, data);
    Ok(())
}

/// `dispatch_customer_deliveries(limit)`: claim and send due deliveries; {"delivered", "failed"}.
/// Stub signature added by the worker port (the forwarding port fills it in).
pub async fn dispatch_customer_deliveries(app: &crate::app::App, limit: i64) -> anyhow::Result<Json> {
    let _ = (app, limit);
    Ok(serde_json::json!({"delivered": 0, "failed": 0}))
}
