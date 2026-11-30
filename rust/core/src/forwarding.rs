//! Forwarding (customer webhooks) service: staging alarms at ingest and delivering them
//! (services/customer_webhooks.py). Owned by the forwarding port; stubs until then.

use serde_json::Value as Json;

/// `stage_customer_deliveries(log, data)`: persist matching alarms in the ingest transaction.
pub async fn stage_customer_deliveries(tx: &mut sqlx::PgConnection, log_id: &str, config_id: &str, request_id: &str, data: &Json) -> anyhow::Result<()> {
    let _ = (tx, log_id, config_id, request_id, data);
    Ok(())
}
