//! Template context processors: `inject_navigation_context` (page title, navbar notifications)
//! and `_rbac_kontext` (hw_kann, hw_rechte), plus Flask's `request` object for templates.

use std::collections::BTreeMap;

use chrono::{Duration, NaiveDateTime, Utc};
use minijinja::value::Value;
use serde_json::json;
use sqlx::Row;

use crate::web::{Ctx, Result};

fn page_title(endpoint: &str) -> &'static str {
    match endpoint {
        "main.index" => "Dashboard",
        "main.webhooks" => "Webhooks",
        "main.webhook_detail" => "Webhook",
        "main.tenantmap" => "TenantMap",
        "main.customer_webhooks" => "Forwarding",
        "main.new_customer_webhook" => "Forwarding connector anlegen",
        "main.edit_customer_webhook" => "Forwarding connector bearbeiten",
        "main.customer_webhook_deliveries" => "Forwarding deliveries",
        "main.test_customer_webhook" => "Alert testen",
        "main.history" => "History",
        "main.audit_logs" => "Audit Log",
        "main.settings" => "Settings",
        "main.account_settings" => "Account Settings",
        "main.mcp_settings" => "MCP",
        "main.identity_settings" => "Identity",
        "main.new_endpoint" => "New Endpoint",
        "main.edit_endpoint" => "Edit Endpoint",
        "main.setup_2fa" => "Two-Factor Authentication",
        "main.admin_maintenance" => "Maintenance",
        "main.login" => "Sign In",
        _ => "HookWise",
    }
}

/// Run the app's context processors into `ctx` (template variables override them later).
pub async fn processors(cx: &mut Ctx, ctx: &mut BTreeMap<String, Value>) -> Result<()> {
    ctx.insert(
        "mcp_enabled".into(),
        Value::from(crate::api_tokens::enabled()),
    );
    ctx.insert(
        "page_title".into(),
        Value::from(page_title(cx.endpoint.unwrap_or(""))),
    );
    let partial = cx.header("hx-request").unwrap_or("").to_lowercase() == "true"
        || cx.arg("partial") == Some("true");
    let signed_in = cx
        .session
        .get("user_id")
        .is_some_and(|v| !v.is_null() && v != &json!("") && v != &json!(0) && v != &json!(false));
    let mut notifications = Vec::new();
    if signed_in && !partial {
        match navigation_notifications(cx).await {
            Ok(n) => notifications = n,
            Err(e) => tracing::error!("Unable to load navigation notifications: {e:?}"),
        }
    }
    ctx.insert(
        "navigation_notifications".into(),
        crate::templates::from_serialize(&notifications),
    );
    let all = cx.app.rbac_mode() == "off";
    let perms: Vec<String> = if all {
        crate::rbac::ALL_PERMISSIONS
            .iter()
            .map(|s| s.to_string())
            .collect()
    } else {
        crate::rbac::current_permissions(cx)
            .await?
            .into_iter()
            .collect()
    };
    let mut sorted = perms.clone();
    sorted.sort();
    let joined = sorted.join(" ");
    ctx.insert(
        "hw_rechte".into(),
        Value::from_function(move || joined.clone()),
    );
    ctx.insert(
        "hw_kann".into(),
        Value::from_function(move |p: String| all || perms.contains(&p)),
    );
    Ok(())
}

pub fn request_value(cx: &mut Ctx) -> Value {
    let form: Vec<(String, String)> = cx.form().to_vec();
    let mut form_map = serde_json::Map::new();
    for (k, v) in form {
        form_map.entry(k).or_insert(serde_json::Value::String(v));
    }
    crate::templates::from_serialize(json!({
        "endpoint": cx.endpoint,
        "method": cx.method.as_str(),
        "path": cx.path,
        "form": form_map,
    }))
}

/// `_get_navigation_notifications`.
async fn navigation_notifications(cx: &mut Ctx) -> Result<Vec<serde_json::Value>> {
    let may_endpoints = crate::rbac::has_permission(cx, "endpoint:read").await?;
    let may_history = crate::rbac::has_permission(cx, "history:read").await?;
    let mut out = Vec::new();
    if may_endpoints {
        let rows = sqlx::query(
            "SELECT id, name, config_health_status, config_health_message FROM webhook_config \
             WHERE is_draft IS false AND archived_at IS NULL AND config_health_status IN ('WARNING', 'ERROR') \
             ORDER BY config_health_status ASC, name ASC LIMIT 4",
        )
        .fetch_all(&cx.app.db)
        .await?;
        for r in rows {
            let id: String = r.get("id");
            let name: String = r.get("name");
            let status: String = r.get("config_health_status");
            let message: Option<String> = r.get("config_health_message");
            let msg = message.clone().filter(|m| !m.is_empty());
            out.push(json!({
                "id": format!("endpoint-health:{id}:{status}:{}", message.unwrap_or_default()),
                "severity": if status == "ERROR" { "danger" } else { "warning" },
                "title": format!("{name} needs attention"),
                "message": msg.unwrap_or_else(|| format!("Endpoint health is {}.", status.to_lowercase())),
                "timestamp": "Endpoint health",
                "url": crate::routes::url("main.edit_endpoint", &[("config_id", &id)]),
            }));
        }
    }
    if may_history {
        let cutoff = (Utc::now() - Duration::hours(24)).naive_utc();
        let rows = sqlx::query(
            "SELECT l.id, l.status, l.error_message, l.request_id, l.created_at, c.name FROM webhook_log l \
             JOIN webhook_config c ON c.id = l.config_id \
             WHERE c.is_draft IS false AND l.status IN ('failed', 'dlq') AND l.created_at >= $1 \
             ORDER BY l.created_at DESC LIMIT 6",
        )
        .bind(cutoff)
        .fetch_all(&cx.app.db)
        .await?;
        for r in rows {
            let id: String = r.get("id");
            let status: String = r.get("status");
            let error: Option<String> = r.get("error_message");
            let request_id: Option<String> = r.get("request_id");
            let created: NaiveDateTime = r.get("created_at");
            let name: String = r.get("name");
            let dlq = status == "dlq";
            out.push(json!({
                "id": format!("webhook-failure:{id}:{status}"),
                "severity": if dlq { "danger" } else { "warning" },
                "title": format!("{} webhook: {name}", if dlq { "Dead-lettered" } else { "Failed" }),
                "message": error.filter(|e| !e.is_empty()).unwrap_or_else(|| format!("Request {} requires review.", request_id.clone().unwrap_or_else(|| "None".into()))),
                "timestamp": created.format("%Y-%m-%d %H:%M UTC").to_string(),
                "url": crate::routes::url("main.history", &[("status", &status), ("search", request_id.as_deref().unwrap_or("None"))]),
            }));
        }
    }
    out.truncate(8);
    Ok(out)
}
