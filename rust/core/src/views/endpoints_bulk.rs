//! Endpoint import, export and bulk routes (endpoints.py `_register_bulk_routes`, export/import).

use chrono::Utc;
use serde_json::{Map, Value as Json, json};

use super::endpoints::{Fields, V, defaults, insert_config, load, name_of, tags_of};
use crate::auth;
use crate::db::{self, Rec};
use crate::pyjson::{self, py_repr, py_str};
use crate::web::{Ctx, Resp, Result};

pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Option<Result<Resp>> {
    Some(match endpoint {
        "main.export_endpoint" => export_endpoint(cx).await,
        "main.import_endpoint" => import_endpoint(cx).await,
        "main.bulk_archive_endpoints" => bulk_archive(cx).await,
        "main.bulk_pause_endpoints" => bulk_set_enabled(cx, false).await,
        "main.bulk_resume_endpoints" => bulk_set_enabled(cx, true).await,
        "main.bulk_update_endpoints" => bulk_update(cx).await,
        "main.bulk_export_endpoints" => bulk_export(cx).await,
        _ => return None,
    })
}

/// `WebhookConfig.to_dict()` keys, in order (without the token).
const TO_DICT: &[&str] = &[
    "id",
    "name",
    "customer_id_default",
    "board",
    "status",
    "close_status",
    "ticket_type",
    "subtype",
    "item",
    "priority",
    "trigger_field",
    "open_value",
    "close_value",
    "ticket_prefix",
    "description_template",
    "summary_remove_strings",
    "json_mapping",
    "routing_rules",
    "maintenance_windows",
    "trusted_ips",
    "bearer_auth_enabled",
    "allow_unauthenticated",
    "bearer_token_last4",
    "rate_limit_per_minute",
    "retry_enabled",
    "connectwise_delivery_enabled",
    "forwarding_enabled",
    "retry_max_attempts",
    "retry_base_delay_seconds",
    "retry_max_delay_seconds",
    "is_enabled",
    "is_pinned",
    "ai_rca_enabled",
    "ai_prompt_template",
    "global_routing_enabled",
    "auto_link_configuration_enabled",
    "config_health_status",
    "config_health_message",
    "last_ip",
    "timeout_alerts_enabled",
    "timeout_hours",
    "notify_failure_threshold",
    "notify_window_minutes",
    "timeout_ticket_id",
    "last_stale_alert_at",
    "created_at",
    "last_seen_at",
];

fn to_dict(rec: &Rec) -> Map<String, Json> {
    TO_DICT
        .iter()
        .map(|k| (k.to_string(), rec.get(k).to_json()))
        .collect()
}

#[derive(Clone, Copy)]
enum Kind {
    Bool,
    Int,
    Str(Option<usize>),
}

/// CONFIG_FIELDS that import accepts (no secrets, name or state), with their SQLAlchemy column type.
const IMPORTABLE: &[(&str, Kind)] = &[
    ("notify_failure_threshold", Kind::Int),
    ("notify_window_minutes", Kind::Int),
    ("customer_id_default", Kind::Str(Some(50))),
    ("board", Kind::Str(Some(100))),
    ("status", Kind::Str(Some(100))),
    ("close_status", Kind::Str(Some(100))),
    ("ticket_type", Kind::Str(Some(100))),
    ("subtype", Kind::Str(Some(100))),
    ("item", Kind::Str(Some(100))),
    ("priority", Kind::Str(Some(100))),
    ("trigger_field", Kind::Str(Some(100))),
    ("open_value", Kind::Str(Some(50))),
    ("close_value", Kind::Str(Some(50))),
    ("ticket_prefix", Kind::Str(Some(100))),
    ("description_template", Kind::Str(None)),
    ("summary_remove_strings", Kind::Str(Some(500))),
    ("json_mapping", Kind::Str(None)),
    ("routing_rules", Kind::Str(None)),
    ("maintenance_windows", Kind::Str(None)),
    ("trusted_ips", Kind::Str(None)),
    ("bearer_auth_enabled", Kind::Bool),
    ("allow_unauthenticated", Kind::Bool),
    ("rate_limit_per_minute", Kind::Int),
    ("retry_enabled", Kind::Bool),
    ("connectwise_delivery_enabled", Kind::Bool),
    ("forwarding_enabled", Kind::Bool),
    ("retry_max_attempts", Kind::Int),
    ("retry_base_delay_seconds", Kind::Int),
    ("retry_max_delay_seconds", Kind::Int),
    ("display_order", Kind::Int),
    ("ai_rca_enabled", Kind::Bool),
    ("ai_prompt_template", Kind::Str(None)),
    ("global_routing_enabled", Kind::Bool),
    ("auto_link_configuration_enabled", Kind::Bool),
    ("timeout_alerts_enabled", Kind::Bool),
    ("timeout_hours", Kind::Int),
];

fn importable(key: &str) -> Option<(&'static str, Kind)> {
    IMPORTABLE.iter().find(|(k, _)| *k == key).copied()
}

/// Keys of CONFIG_FIELDS that to_dict() carries and the export keeps (no secrets).
fn exported(key: &str) -> bool {
    key == "name"
        || matches!(key, "is_enabled" | "is_pinned")
        || (importable(key).is_some() && key != "display_order")
}

async fn export_endpoint(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let id = cx.view_arg("config_id").to_string();
    let rec = load(cx, &id).await?;
    let mut data: Map<String, Json> = to_dict(&rec)
        .into_iter()
        .filter(|(k, _)| exported(k))
        .collect();
    let tags = tags_of(&cx.app.db, &id).await?;
    data.insert(
        "tags".into(),
        Json::Array(tags.iter().map(|t| json!(t.s("name"))).collect()),
    );
    let mut r = Resp::json(
        200,
        &json!({"format": "hookwise-endpoint", "version": 1, "endpoint": data}),
    );
    let file: String = name_of(&rec)
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let file = if file.is_empty() {
        "endpoint".to_string()
    } else {
        file
    };
    r.set_header(
        "Content-Disposition",
        &format!("attachment; filename=\"{file}.hookwise.json\""),
    );
    Ok(r)
}

fn error(message: &str) -> Resp {
    Resp::json(400, &json!({"status": "error", "message": message}))
}

async fn import_endpoint(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let data = cx
        .json_silent()
        .filter(crate::pyjson::truthy)
        .unwrap_or_else(|| json!({}));
    let Json::Object(data) = data else {
        // `daten.get` on a list or scalar: AttributeError, the 500 page.
        return Err(anyhow::anyhow!("import body is not an object").into());
    };
    if data.get("format") != Some(&json!("hookwise-endpoint")) || !data.contains_key("endpoint") {
        return Ok(error("Not a HookWise endpoint file."));
    }
    let Some(Json::Object(fields)) = data.get("endpoint") else {
        return Ok(error("Not a HookWise endpoint file."));
    };
    let raw_name = fields
        .get("name")
        .filter(|v| crate::pyjson::truthy(v))
        .map(py_str)
        .unwrap_or_default();
    let name = crate::pystr::strip(&raw_name).to_string();
    if name.is_empty() || name.chars().count() > 100 {
        return Ok(error("Invalid name in the file."));
    }
    let mut f: Fields = defaults();
    f.insert("name", V::S(Some(name.clone())));
    f.insert("is_enabled", V::B(false));
    for (key, value) in fields {
        let Some((key, kind)) = importable(key) else {
            continue;
        };
        let v = match kind {
            Kind::Bool => match value {
                Json::Bool(b) => V::B(*b),
                _ => return Ok(error(&format!("Invalid value for {key}."))),
            },
            Kind::Int => match value {
                Json::Number(n) if !crate::pyjson::is_float(n) => {
                    // A Python int beyond int8 fails at the INSERT as well (500).
                    V::I(Some(
                        n.to_string()
                            .parse::<i64>()
                            .map_err(|e| anyhow::anyhow!("integer out of range: {e}"))?,
                    ))
                }
                _ => return Ok(error(&format!("Invalid value for {key}."))),
            },
            Kind::Str(limit) => match value {
                Json::Null => V::S(None),
                Json::String(s) if limit.is_some_and(|l| s.chars().count() > l) => {
                    return Ok(error(&format!("Value too long for {key}.")));
                }
                Json::String(s) => V::S(Some(s.clone())),
                _ => return Ok(error(&format!("Invalid value for {key}."))),
            },
        };
        super::endpoints::put(&mut f, key, v);
    }
    if let Some(V::S(rules)) = f.get("routing_rules")
        && crate::routing::too_many_rules(rules.as_deref())
    {
        return Ok(error(crate::routing::TOO_MANY_RULES));
    }
    let plain = crate::user_sessions::token_urlsafe(32);
    f.insert(
        "bearer_token",
        V::S(Some(crate::crypto::encrypt_string(&plain)?)),
    );
    let id = match f.get("id") {
        Some(V::S(Some(id))) => id.clone(),
        _ => unreachable!("defaults set the id"),
    };
    let mut tx = cx.app.db.begin().await?;
    insert_config(&mut tx, &f).await?;
    // flush, then the last4 hint as a second write (as new_endpoint/clone_endpoint record it).
    let last4 = plain[plain.len() - 4..].to_string();
    sqlx::query("UPDATE webhook_config SET bearer_token_last4=$1 WHERE webhook_config.id = $2")
        .bind(last4)
        .bind(&id)
        .execute(&mut *tx)
        .await?;
    tx.commit().await?;
    auth::audit(
        cx,
        "import",
        Some(&id),
        &format!("Endpoint {name} imported from JSON"),
    )
    .await?;
    Ok(Resp::json(
        200,
        &json!({"status": "success", "id": id, "name": name}),
    ))
}

/// `_bulk_ids`: a non-empty list of strings from the JSON body, else None.
fn bulk_ids(cx: &Ctx) -> Option<Vec<String>> {
    let ids = match cx.json_silent() {
        Some(Json::Object(m)) => m.get("ids").cloned().unwrap_or(json!([])),
        _ => json!([]),
    };
    let ids = ids.as_array()?;
    if ids.is_empty() {
        return None;
    }
    ids.iter().map(|v| v.as_str().map(str::to_string)).collect()
}

fn no_ids() -> Resp {
    error("No IDs provided")
}

async fn bulk_archive(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let Some(ids) = bulk_ids(cx) else {
        return Ok(no_ids());
    };
    let done = sqlx::query(
        "UPDATE webhook_config SET archived_at=$1, is_enabled=false WHERE webhook_config.id = ANY($2) AND webhook_config.archived_at IS NULL",
    )
    .bind(Utc::now())
    .bind(&ids)
    .execute(&cx.app.db)
    .await?
    .rows_affected();
    auth::audit(
        cx,
        "bulk_archive",
        None,
        &format!("Archived endpoints: {}", ids.join(", ")),
    )
    .await?;
    Ok(Resp::json(
        200,
        &json!({"status": "success", "message": format!("Archived {done} endpoints")}),
    ))
}

async fn bulk_set_enabled(cx: &mut Ctx, enabled: bool) -> Result<Resp> {
    crate::auth_required!(cx);
    let Some(ids) = bulk_ids(cx) else {
        return Ok(no_ids());
    };
    sqlx::query("UPDATE webhook_config SET is_enabled=$1 WHERE webhook_config.id = ANY($2) AND webhook_config.archived_at IS NULL")
        .bind(enabled)
        .bind(&ids)
        .execute(&cx.app.db)
        .await?;
    let (action, verb) = if enabled {
        ("bulk_resume", "Resumed")
    } else {
        ("bulk_pause", "Paused")
    };
    auth::audit(
        cx,
        action,
        None,
        &format!("{verb} endpoints: {}", ids.join(", ")),
    )
    .await?;
    Ok(Resp::json(
        200,
        &json!({"status": "success", "message": format!("{verb} {} endpoints", ids.len())}),
    ))
}

async fn bulk_update(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let data = cx.json_silent();
    let ids = bulk_ids(cx);
    let get = |k: &str| match &data {
        Some(Json::Object(m)) => m.get(k).cloned().unwrap_or(Json::Null),
        _ => Json::Null,
    };
    let (field, value) = (get("field"), get("value"));
    let Some(ids) = ids else { return Ok(no_ids()) };
    let Some(field) = field
        .as_str()
        .filter(|f| ["board", "priority", "close_status", "status"].contains(f))
    else {
        return Ok(error("Invalid field"));
    };
    let text = match &value {
        Json::Null => None,
        Json::String(s) if s.chars().count() <= 100 => Some(s.clone()),
        _ => return Ok(error("Invalid value")),
    };
    let done = sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE webhook_config SET {field}=$1 WHERE webhook_config.id = ANY($2)"
    )))
    .bind(text)
    .bind(&ids)
    .execute(&cx.app.db)
    .await?
    .rows_affected();
    auth::audit(
        cx,
        "bulk_update",
        None,
        &format!("Set {field}={} on {done} endpoints", py_repr(&value)),
    )
    .await?;
    Ok(Resp::json(
        200,
        &json!({"status": "success", "message": format!("Updated {done} endpoints")}),
    ))
}

async fn bulk_export(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let Some(ids) = bulk_ids(cx) else {
        return Ok(no_ids());
    };
    let configs = db::all(
        &cx.app.db,
        sqlx::query("SELECT * FROM webhook_config WHERE webhook_config.id = ANY($1)").bind(&ids),
    )
    .await?;
    let items: Vec<Json> = configs
        .iter()
        .map(|c| {
            let mut d = to_dict(c);
            for k in ["bearer_token", "id", "created_at", "last_seen_at"] {
                d.shift_remove(k);
            }
            Json::Object(d)
        })
        .collect();
    let body = pyjson::dumps(
        &Json::Array(items),
        pyjson::Opts {
            indent: Some(2),
            ..pyjson::DUMPS
        },
    );
    let mut r = Resp::new(200, "application/json", body);
    r.add_header(
        "Content-Disposition",
        "attachment;filename=hookwise_export.json",
    );
    Ok(r)
}
