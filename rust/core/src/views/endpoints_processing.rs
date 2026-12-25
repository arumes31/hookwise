//! Endpoint processing views that run worker logic in the web process: manual test delivery
//! and dry run (delivery_api.py), the debug preview, the LLM RCA enqueue/poll and the cached
//! ConnectWise lookups (api.py).

use redis::AsyncCommands;
use serde_json::{Map, Value as Json, json};

use crate::db;
use crate::jsonpath;
use crate::models::{new_id, now_naive};
use crate::pyjson::{py_str, truthy};
use crate::routing;
use crate::web::{Ctx, Fail, Resp, Result};
use crate::{cw, jobs, pyjson};

const DEBUG_MAX_MAPPING_ENTRIES: usize = 50;
const DEBUG_RESULT_BUDGET: i64 = 256 * 1024;
const DEBUG_PREVIEW_CHARS: usize = 200;
const DEBUG_PATH_REJECTED: &str =
    "JSONPath skipped: diagnostics accept up to 256 characters and one recursive descent ('..').";

pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Option<Result<Resp>> {
    Some(match endpoint {
        "main.dry_run_endpoint" => dry_run_endpoint(cx).await,
        "main.test_endpoint" => test_endpoint(cx).await,
        "main.debug_process" => debug_process(cx).await,
        "main.dry_run_llm" => dry_run_llm(cx).await,
        "main.dry_run_llm_status" => dry_run_llm_status(cx).await,
        "main.get_cw_boards" => {
            cw_lookup(cx, "hookwise_cw_boards".into(), 3600, Lookup::Boards).await
        }
        "main.get_cw_priorities" => {
            cw_lookup(
                cx,
                "hookwise_cw_priorities".into(),
                86400,
                Lookup::Priorities,
            )
            .await
        }
        "main.get_cw_statuses" => board_lookup(cx, "statuses", Lookup::Statuses).await,
        "main.get_cw_types" => board_lookup(cx, "types", Lookup::Types).await,
        "main.get_cw_subtypes" => board_lookup(cx, "subtypes", Lookup::Subtypes).await,
        "main.get_cw_items" => board_lookup(cx, "items", Lookup::Items).await,
        "main.get_cw_companies" => get_cw_companies(cx).await,
        _ => return None,
    })
}

async fn config_or_404(cx: &Ctx, id: &str) -> Result<db::Rec> {
    db::one(
        &cx.app.db,
        sqlx::query("SELECT * FROM webhook_config WHERE id = $1").bind(id.to_string()),
    )
    .await?
    .ok_or(Fail::Abort(404))
}

fn routing_config(c: &db::Rec) -> routing::RoutingConfig {
    let s = |k: &str| c.s(k).map(str::to_string);
    routing::RoutingConfig {
        json_mapping: s("json_mapping"),
        routing_rules: s("routing_rules"),
        trigger_field: s("trigger_field"),
        open_value: s("open_value"),
        close_value: s("close_value"),
        ticket_prefix: Some(
            s("ticket_prefix")
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| {
                    std::env::var("CW_TICKET_PREFIX").unwrap_or_else(|_| "Alert:".into())
                }),
        ),
    }
}

/// POST /endpoint/test/<config_id>
pub async fn test_endpoint(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let config_id = cx.view_arg("config_id").to_string();
    let config = config_or_404(cx, &config_id).await?;
    let name = config.str_or("name", "");
    let request_id = format!(
        "test_{}_{}",
        chrono::Utc::now().timestamp(),
        hex::encode(rand::random::<[u8; 4]>())
    );
    let mut data = json!({
        "monitor": {"name": format!("Test Monitor for {name}")},
        "status": "0",
        "msg": "Common test message for webhook verification",
        "heartbeat": {"status": "0"},
        "title": "Manual Test Trigger",
        "message": "This is a simulated webhook payload.",
    });
    if let (Some(trigger), Some(open)) = (
        config.s("trigger_field").filter(|t| !t.is_empty()),
        config.s("open_value"),
    ) {
        let path = trigger
            .strip_prefix("$.")
            .or_else(|| trigger.strip_prefix('$'))
            .unwrap_or(trigger);
        let parts: Vec<&str> = path.split('.').filter(|p| !p.is_empty()).collect();
        if !parts.is_empty() && !parts.iter().any(|p| p.contains('[')) {
            let value = crate::pystr::strip(open.split(',').next().unwrap_or(""));
            let mut target = &mut data;
            for part in &parts[..parts.len() - 1] {
                if !target.get(*part).is_some_and(Json::is_object) {
                    target[*part] = json!({});
                }
                target = target.get_mut(*part).expect("just set");
            }
            target[parts[parts.len() - 1]] = json!(value);
        }
    }
    let log_id = new_id();
    let now = now_naive();
    let mut tx = cx.app.db.begin().await?;
    sqlx::query(
        "INSERT INTO webhook_log (id, config_id, request_id, correlation_id, payload, status, source_ip, received_at, queued_at, retry_count, created_at) \
         VALUES ($1, $2, $3, $4, $5, 'pending_enqueue', 'system', $6, $6, 0, $7)",
    )
    .bind(&log_id)
    .bind(&config_id)
    .bind(&request_id)
    .bind(request_id.chars().take(100).collect::<String>())
    .bind(pyjson::dumps(&data, pyjson::DUMPS))
    .bind(now)
    .bind(now_naive())
    .execute(&mut *tx)
    .await?;
    let staged = crate::outbox::stage_delivery(
        &mut tx,
        &log_id,
        &config_id,
        &request_id,
        &data,
        Some("system"),
        None,
    )
    .await?;
    tx.commit().await?;
    if let Some(outbox_id) = staged.outbox_id
        && !crate::outbox::dispatch_outbox(&cx.app, &outbox_id).await?
    {
        return Ok(Resp::json(
            503,
            &json!({"status": "enqueue_failed", "message": "Test retained for retry"}),
        ));
    }
    crate::live::log_to_web(
        &cx.app.redis,
        &format!("Manual test triggered for {name} (ID: {request_id})"),
        "info",
        &name,
        Some(&data),
        None,
    )
    .await;
    Ok(Resp::json(
        200,
        &json!({"status": "success", "message": "Test webhook queued", "request_id": request_id}),
    ))
}

/// POST /endpoint/dry-run/<config_id>
pub async fn dry_run_endpoint(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let config = config_or_404(cx, cx.view_arg("config_id")).await?;
    let data = match cx.json_silent() {
        Some(d @ Json::Object(_)) => d,
        _ => {
            return Ok(Resp::json(
                400,
                &json!({"status": "error", "message": "JSON object body is required"}),
            ));
        }
    };
    let active =
        crate::forwarding::is_in_maintenance(config.s("maintenance_windows"), chrono::Utc::now());
    let mut steps = vec![
        json!({"step": "Maintenance Window", "active": active, "result": if active { "skipped" } else { "ok" }}),
    ];
    if active {
        return Ok(Resp::json(
            200,
            &json!({"action": "skip", "reason": "maintenance_window", "steps": steps}),
        ));
    }
    let decision = routing::evaluate_routing(&data, &routing_config(&config));
    steps.extend(decision.steps.iter().cloned());
    let description = decision
        .values
        .get("description")
        .filter(|v| truthy(v))
        .cloned()
        .unwrap_or_else(|| data.get("msg").cloned().unwrap_or(json!("")));
    let company = decision
        .values
        .get("customer_id")
        .cloned()
        .unwrap_or_else(|| {
            json!(
                config
                    .s("customer_id_default")
                    .filter(|c| !c.is_empty())
                    .unwrap_or("")
            )
        });
    let board = decision
        .values
        .get("board")
        .cloned()
        .unwrap_or_else(|| json!(config.s("board").filter(|c| !c.is_empty()).unwrap_or("")));
    Ok(Resp::json(
        200,
        &json!({
            "action": decision.action,
            "alert_type": decision.alert_type,
            "ticket_summary": decision.summary,
            "description": description,
            "company_id": company,
            "board": board,
            "steps": steps,
        }),
    ))
}

fn preview(text: &str) -> String {
    let n = text.chars().count();
    if n <= DEBUG_PREVIEW_CHARS {
        text.to_string()
    } else {
        format!(
            "{}… ({n} chars)",
            text.chars().take(DEBUG_PREVIEW_CHARS).collect::<String>()
        )
    }
}

/// A Python AttributeError/TypeError inside the view: the 500 page.
fn py_error(what: &str) -> Fail {
    Fail::Error(anyhow::anyhow!("{what}"))
}

fn dict_get<'a>(v: &'a Json, k: &str) -> Result<Option<&'a Json>> {
    match v {
        Json::Object(m) => Ok(m.get(k)),
        _ => Err(py_error("AttributeError: object has no attribute 'get'")),
    }
}

fn bounded_str(v: &Json) -> Option<&str> {
    v.as_str().filter(|p| jsonpath::bounded_allowed(p))
}

/// POST /api/debug/process (CSRF exempt).
pub async fn debug_process(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    // `request.json`: 415 for another content type, 400 for a body that does not parse.
    let ct = cx.header("content-type").unwrap_or("").to_ascii_lowercase();
    let mime = ct.split(';').next().unwrap_or("").trim().to_string();
    if !(mime == "application/json"
        || (mime.starts_with("application/") && mime.ends_with("+json")))
    {
        return Ok(crate::web::werkzeug_error(
            415,
            "Unsupported Media Type",
            "Did not attempt to load JSON data because the request Content-Type was not &#39;application/json&#39;.",
        ));
    }
    let body = pyjson::loads_bytes(&cx.body).map_err(|_| Fail::Abort(400))?;
    let data = dict_get(&body, "payload")?.cloned().unwrap_or(Json::Null);
    let config = dict_get(&body, "config")?
        .cloned()
        .unwrap_or_else(|| json!({}));
    if !truthy(&data) {
        return Ok(Resp::json(
            400,
            &json!({"status": "error", "message": "No sample payload provided"}),
        ));
    }
    if routing::too_many_rules(dict_get(&config, "routing_rules")?.and_then(Json::as_str)) {
        return Ok(Resp::json(
            400,
            &json!({"status": "error", "message": routing::TOO_MANY_RULES}),
        ));
    }
    let mut steps: Vec<String> = Vec::new();
    let mut results: Map<String, Json> = Map::new();

    // _determine_alert_type
    let trigger = dict_get(&config, "trigger_field")?
        .cloned()
        .unwrap_or(json!("heartbeat.status"));
    match bounded_str(&trigger) {
        None => {
            steps.push(DEBUG_PATH_REJECTED.into());
            results.insert("alert_type".into(), json!("GENERIC"));
        }
        Some(path) => {
            let actual =
                jsonpath::resolve_bounded(&data, path).map_or_else(|| "None".into(), py_str);
            steps.push(format!(
                "Trigger field '{}' resolved to: '{}'",
                preview(path),
                preview(&actual)
            ));
            let split = |v: Option<&Json>, d: &str| -> Result<Vec<String>> {
                match v {
                    None => Ok(d
                        .split(',')
                        .map(|p| crate::pystr::strip(p).to_string())
                        .collect()),
                    Some(Json::String(s)) => Ok(s
                        .split(',')
                        .map(|p| crate::pystr::strip(p).to_string())
                        .collect()),
                    Some(_) => Err(py_error("AttributeError: object has no attribute 'split'")),
                }
            };
            let opens = split(dict_get(&config, "open_value")?, "0")?;
            let closes = split(dict_get(&config, "close_value")?, "1")?;
            let t = if opens.contains(&actual) {
                "OPEN (DOWN)"
            } else if closes.contains(&actual) {
                "CLOSE (UP)"
            } else {
                "GENERIC"
            };
            results.insert("alert_type".into(), json!(t));
        }
    }
    steps.push(format!(
        "Alert type determined as: {}",
        py_str(&results["alert_type"])
    ));

    // _apply_json_mapping
    if let Some(raw) = dict_get(&config, "json_mapping")?.filter(|v| truthy(v)) {
        let parsed = raw.as_str().and_then(|s| pyjson::loads(s).ok());
        let ok = (|| -> Option<()> {
            let mapping = parsed?;
            let len = match &mapping {
                Json::Object(m) => m.len(),
                Json::Array(a) => a.len(),
                Json::String(s) => s.chars().count(),
                _ => return None,
            };
            if len > DEBUG_MAX_MAPPING_ENTRIES {
                steps.push(format!(
                    "Only the first {DEBUG_MAX_MAPPING_ENTRIES} mapping entries are previewed."
                ));
            }
            let Json::Object(m) = mapping else {
                return None;
            };
            let mut budget = DEBUG_RESULT_BUDGET;
            for (field, path) in m.iter().take(DEBUG_MAX_MAPPING_ENTRIES) {
                let Some(p) = bounded_str(path) else {
                    steps.push(format!(
                        "Mapping '{}': {DEBUG_PATH_REJECTED}",
                        preview(field)
                    ));
                    continue;
                };
                if let Some(v) = jsonpath::resolve_bounded(&data, p).filter(|v| !v.is_null()) {
                    let text = py_str(v);
                    budget -= (field.chars().count() + text.chars().count()) as i64;
                    if budget < 0 {
                        steps.push(
                            "Preview size limit reached; remaining mappings were not evaluated."
                                .into(),
                        );
                        break;
                    }
                    steps.push(format!(
                        "Mapped '{}' using '{}' -> '{}'",
                        preview(field),
                        preview(p),
                        preview(&text)
                    ));
                    results.insert(field.clone(), json!(text));
                }
            }
            Some(())
        })();
        if ok.is_none() {
            tracing::error!("Failed to parse debug JSON mapping");
            steps.push("Error parsing JSON Mapping".into());
        }
    }

    // _apply_routing_rules
    if let Some(raw) = dict_get(&config, "routing_rules")?.filter(|v| truthy(v)) {
        let parsed = raw.as_str().and_then(|s| pyjson::loads(s).ok());
        let ok = (|| -> Option<()> {
            let rules: Vec<Json> = match parsed? {
                Json::Array(a) => a,
                Json::Object(m) if m.is_empty() => vec![],
                Json::String(s) if s.is_empty() => vec![],
                _ => return None,
            };
            for (i, rule) in rules.iter().enumerate() {
                let Json::Object(r) = rule else { return None };
                let path = r.get("path").cloned().unwrap_or(Json::Null);
                let regex = r.get("regex").cloned().unwrap_or(Json::Null);
                if !(truthy(&path) && truthy(&regex)) {
                    continue;
                }
                let Some(p) = bounded_str(&path) else {
                    steps.push(format!("Rule {}: {DEBUG_PATH_REJECTED}", i + 1));
                    continue;
                };
                let val = jsonpath::resolve_bounded(&data, p).map_or_else(|| "None".into(), py_str);
                if routing::routing_regex_matches(&py_str(&regex), &val) {
                    steps.push(format!(
                        "Rule {} matched: '{}' on '{}' (value: '{val}')",
                        i + 1,
                        py_str(&regex),
                        p
                    ));
                    let overrides = match r.get("overrides") {
                        None => Map::new(),
                        Some(Json::Object(o)) => o.clone(),
                        Some(_) => return None,
                    };
                    for (k, v) in overrides {
                        steps.push(format!("Override applied: {k} -> {}", py_str(&v)));
                        results.insert(k, v);
                    }
                } else {
                    steps.push(format!(
                        "Rule {} did NOT match: '{}' on '{}'",
                        i + 1,
                        py_str(&regex),
                        p
                    ));
                }
            }
            Some(())
        })();
        if ok.is_none() {
            tracing::error!("Failed to parse debug routing rules");
            steps.push("Error parsing Routing Rules".into());
        }
    }

    // _resolve_summary_and_company
    if !data.is_object() {
        return Err(py_error("AttributeError: object has no attribute 'get'"));
    }
    let monitor_name = crate::routing::resolve_monitor_name(&data);
    let prefix = dict_get(&config, "ticket_prefix")?
        .cloned()
        .unwrap_or(json!("Alert:"));
    let summary = match results.get("summary").filter(|v| truthy(v)) {
        Some(v) => v.clone(),
        None if truthy(&prefix) => json!(format!("{} {monitor_name}", py_str(&prefix))),
        None => json!(monitor_name),
    };
    results.insert("summary".into(), summary.clone());
    steps.push(format!("Final Ticket Summary: '{}'", py_str(&summary)));
    let company = match results.get("customer_id").filter(|v| truthy(v)) {
        Some(v) => v.clone(),
        None => match crate::worker::tasks::cw_company_tag(&monitor_name) {
            Some(t) => json!(t),
            None => dict_get(&config, "customer_id_default")?
                .cloned()
                .unwrap_or(Json::Null),
        },
    };
    results.insert("company".into(), company.clone());
    steps.push(format!("Target Company Identifier: '{}'", py_str(&company)));
    Ok(Resp::json(
        200,
        &json!({"status": "success", "steps": steps, "results": results}),
    ))
}

/// POST /endpoint/dry-run-llm/<config_id>
pub async fn dry_run_llm(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let config_id = cx.view_arg("config_id").to_string();
    let config = match config_or_404(cx, &config_id).await {
        Ok(c) => c,
        Err(Fail::Abort(404)) => {
            return Ok(Resp::json(
                500,
                &json!({"status": "error", "rca": "Server error: NotFound"}),
            ));
        }
        Err(e) => return Err(e),
    };
    // get_json(force=True, silent=True) or {}
    let data = pyjson::loads_bytes(&cx.body)
        .ok()
        .filter(truthy)
        .unwrap_or_else(|| json!({}));
    let template = config
        .s("ai_prompt_template")
        .map_or(Json::Null, |t| json!(t));
    match jobs::enqueue(
        &cx.app.redis,
        "hookwise.run_llm_rca",
        vec![json!(config_id), data, template],
        Map::new(),
    )
    .await
    {
        Ok(id) => Ok(Resp::json(200, &json!({"task_id": id}))),
        Err(e) => {
            tracing::error!("dry_run_llm enqueue error: {e}");
            Ok(Resp::json(
                500,
                &json!({"status": "error", "rca": "Server error: OperationalError"}),
            ))
        }
    }
}

/// GET /endpoint/dry-run-llm/status/<task_id>
pub async fn dry_run_llm_status(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let (state, result) = jobs::result(&cx.app.redis, cx.view_arg("task_id")).await;
    match state.as_str() {
        "PENDING" | "STARTED" => Ok(Resp::json(200, &json!({"status": "pending"}))),
        "SUCCESS" => Ok(Resp::json(200, &result)),
        other => Ok(Resp::json(
            500,
            &json!({"status": "error", "rca": format!("Task failed: {other}")}),
        )),
    }
}

#[derive(Clone, Copy)]
enum Lookup {
    Boards,
    Priorities,
    Statuses,
    Types,
    Subtypes,
    Items,
}

/// `_get_cached_connectwise_list(cache_key)`: the cached text when it is a non-empty JSON list.
async fn cached_list(cx: &Ctx, key: &str) -> Result<Option<String>> {
    let mut r = cx.app.redis.clone();
    let raw: Option<Vec<u8>> = r.get(key).await?;
    let Some(raw) = raw.filter(|b| !b.is_empty()) else {
        return Ok(None);
    };
    let text = String::from_utf8(raw)
        .map_err(|e| Fail::Error(anyhow::anyhow!("UnicodeDecodeError: {e}")))?;
    Ok(match pyjson::loads(&text) {
        Ok(Json::Array(a)) if !a.is_empty() => Some(text),
        _ => None,
    })
}

async fn fetch(client: &cw::Client, what: Lookup, board: i64) -> Json {
    match what {
        Lookup::Boards => client.get_boards().await,
        Lookup::Priorities => client.get_priorities().await,
        Lookup::Statuses => client.get_board_statuses(board).await,
        Lookup::Types => client.get_board_types(board).await,
        Lookup::Subtypes => client.get_board_subtypes(board).await,
        Lookup::Items => client.get_board_items(board).await,
    }
}

async fn lookup(cx: &mut Ctx, key: String, ttl: u64, what: Lookup, board: i64) -> Result<Resp> {
    if let Some(text) = cached_list(cx, &key).await? {
        return Ok(Resp::new(200, "application/json", text));
    }
    let client = cw::Client::new(&cx.app.redis);
    let v = fetch(&client, what, board).await;
    if truthy(&v) {
        let mut r = cx.app.redis.clone();
        r.set_ex::<_, _, ()>(&key, pyjson::dumps(&v, pyjson::DUMPS), ttl)
            .await?;
    }
    Ok(Resp::json(200, &v))
}

async fn cw_lookup(cx: &mut Ctx, key: String, ttl: u64, what: Lookup) -> Result<Resp> {
    crate::auth_required!(cx);
    lookup(cx, key, ttl, what, 0).await
}

async fn board_lookup(cx: &mut Ctx, kind: &str, what: Lookup) -> Result<Resp> {
    crate::auth_required!(cx);
    let board_id = cx.view_arg("board_id").to_string();
    let key = format!("hookwise_cw_{kind}_{board_id}");
    if let Some(text) = cached_list(cx, &key).await? {
        return Ok(Resp::new(200, "application/json", text));
    }
    let id = crate::pyint::parse_int(&board_id)
        .ok_or_else(|| py_error("ValueError: invalid literal for int() with base 10"))?;
    lookup(cx, key, 3600, what, id as i64).await
}

/// GET /api/cw/companies
pub async fn get_cw_companies(cx: &mut Ctx) -> Result<Resp> {
    crate::auth_required!(cx);
    let search = cx
        .arg("search")
        .map(str::to_string)
        .filter(|s| !s.is_empty());
    let key = "hookwise_cw_companies_default";
    if search.is_none()
        && let Some(text) = cached_list(cx, key).await?
    {
        return Ok(Resp::new(200, "application/json", text));
    }
    let client = cw::Client::new(&cx.app.redis);
    let companies = client.get_companies(search.as_deref()).await;
    if search.is_none() && truthy(&companies) {
        let mut r = cx.app.redis.clone();
        r.set_ex::<_, _, ()>(key, pyjson::dumps(&companies, pyjson::DUMPS), 3600)
            .await?;
    }
    Ok(Resp::json(200, &companies))
}
