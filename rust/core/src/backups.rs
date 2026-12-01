//! Configuration backup and restore (services/backups.py), plus the parts of
//! services/customer_webhooks.py a restore runs (target, format and filter setters).
//!
//! File format: one Fernet token of `hookwise-config-backup\n` + `json.dumps(doc,
//! separators=(",", ":"), sort_keys=True)`. Restore also takes plaintext JSON (a list = legacy v1).
//!
//! shortcut: the customer-webhook validators and setters are private copies here; dedupe them with
//! the forwarding port once it lands.

use std::net::IpAddr;

use indexmap::IndexMap;
use serde_json::{Map, Value as Json, json};
use sqlx::PgConnection;

use crate::db::{self, Rec};
use crate::models::{new_id, now_naive};
use crate::pystr::strip;
use crate::{crypto, pyint, pyjson, pyurl, templates};

pub const BACKUP_FORMAT: &str = "hookwise-config";
pub const BACKUP_VERSION: i64 = 2;
pub const BACKUP_PURPOSE_PREFIX: &[u8] = b"hookwise-config-backup\n";
pub const MAX_BACKUP_BYTES: usize = 5 * 1024 * 1024;
const MAX_CONFIGS: usize = 10_000;
const MAX_TARGETS: usize = 10;
const SEVERITY_LEVELS: [&str; 5] = ["informational", "low", "medium", "high", "critical"];

/// Column types of the restored tables, for binding JSON values the way psycopg2 + Postgres coerce them.
#[derive(Clone, Copy, PartialEq)]
enum Col {
    Text,
    Int,
    Bool,
}

/// CONFIG_FIELDS with their column types.
const CONFIG_FIELDS: &[(&str, Col)] = &[
    ("name", Col::Text),
    ("notify_failure_threshold", Col::Int),
    ("notify_window_minutes", Col::Int),
    ("customer_id_default", Col::Text),
    ("board", Col::Text),
    ("status", Col::Text),
    ("close_status", Col::Text),
    ("ticket_type", Col::Text),
    ("subtype", Col::Text),
    ("item", Col::Text),
    ("priority", Col::Text),
    ("trigger_field", Col::Text),
    ("open_value", Col::Text),
    ("close_value", Col::Text),
    ("ticket_prefix", Col::Text),
    ("description_template", Col::Text),
    ("summary_remove_strings", Col::Text),
    ("json_mapping", Col::Text),
    ("routing_rules", Col::Text),
    ("maintenance_windows", Col::Text),
    ("trusted_ips", Col::Text),
    ("bearer_token", Col::Text),
    ("hmac_secret", Col::Text),
    ("bearer_auth_enabled", Col::Bool),
    ("allow_unauthenticated", Col::Bool),
    ("rate_limit_per_minute", Col::Int),
    ("retry_enabled", Col::Bool),
    ("connectwise_delivery_enabled", Col::Bool),
    ("forwarding_enabled", Col::Bool),
    ("retry_max_attempts", Col::Int),
    ("retry_base_delay_seconds", Col::Int),
    ("retry_max_delay_seconds", Col::Int),
    ("is_enabled", Col::Bool),
    ("is_pinned", Col::Bool),
    ("is_draft", Col::Bool),
    ("display_order", Col::Int),
    ("ai_rca_enabled", Col::Bool),
    ("ai_prompt_template", Col::Text),
    ("global_routing_enabled", Col::Bool),
    ("auto_link_configuration_enabled", Col::Bool),
    ("timeout_alerts_enabled", Col::Bool),
    ("timeout_hours", Col::Int),
];

const CUSTOMER_WEBHOOK_FIELDS: &[&str] = &[
    "status_path",
    "severity_path",
    "minimum_severity",
    "payload_format",
    "pagerduty_routing_key",
    "comment",
    "name",
    "config_id",
    "company_id",
    "target_url",
    "additional_urls",
    "score_path",
    "minimum_score",
    "bearer_token",
    "signing_secret",
    "is_enabled",
];

const INT_BOUNDS: &[(&str, i128, i128)] = &[
    ("rate_limit_per_minute", 1, 10_000),
    ("retry_max_attempts", 0, 20),
    ("retry_base_delay_seconds", 1, 3_600),
    ("retry_max_delay_seconds", 1, 86_400),
    ("timeout_hours", 0, 8_760),
    ("display_order", 0, 1_000_000),
];

const PREFERENCE_FIELDS: &[(&str, Col)] = &[
    ("dashboard_layout", Col::Text),
    ("hidden_kpis", Col::Text),
    ("dashboard_compact_mode", Col::Bool),
    ("dashboard_refresh_interval", Col::Int),
    ("timezone", Col::Text),
    ("activity_buffer_size", Col::Int),
    ("browser_notifications_enabled", Col::Bool),
    ("sound_notifications_enabled", Col::Bool),
];

/// BackupValidationError (400) versus anything else (500).
#[derive(Debug)]
pub enum RestoreErr {
    Invalid(String),
    Other(anyhow::Error),
}

impl<E: Into<anyhow::Error>> From<E> for RestoreErr {
    fn from(e: E) -> Self {
        RestoreErr::Other(e.into())
    }
}

type R<T> = std::result::Result<T, RestoreErr>;

fn invalid<T>(msg: &str) -> R<T> {
    Err(RestoreErr::Invalid(msg.to_string()))
}

/// Python `len()` of a str.
fn plen(s: &str) -> usize {
    s.chars().count()
}

/// A JSON value as a template value (numbers as int/float: arbitrary_precision serialises them as maps).
fn to_value(v: &Json) -> minijinja::Value {
    use minijinja::Value;
    match v {
        Json::Null => Value::from(()),
        Json::Bool(b) => Value::from(*b),
        Json::Number(n) => n
            .as_i64()
            .map(Value::from)
            .or_else(|| n.as_u64().map(Value::from))
            .unwrap_or_else(|| Value::from(n.as_f64().unwrap_or(f64::NAN))),
        Json::String(s) => Value::from(s.clone()),
        Json::Array(a) => Value::from(a.iter().map(to_value).collect::<Vec<_>>()),
        Json::Object(o) => Value::from_iter(o.iter().map(|(k, v)| (k.clone(), to_value(v)))),
    }
}

/// Python `str()` of a JSON value.
pub fn py_str(v: &Json) -> String {
    match v {
        Json::String(s) => s.clone(),
        other => templates::py_str(&to_value(other)),
    }
}

// ---------------------------------------------------------------------------------------------
// Export
// ---------------------------------------------------------------------------------------------

fn config_columns() -> String {
    CONFIG_FIELDS
        .iter()
        .map(|(f, _)| *f)
        .collect::<Vec<_>>()
        .join(", ")
}

/// The backup document (`export_backup` before encryption).
pub async fn export_document(db: &sqlx::PgPool) -> anyhow::Result<Json> {
    let mut configs = Vec::new();
    for row in db::all(
        db,
        sqlx::query(&format!(
            "SELECT id, {} FROM webhook_config ORDER BY webhook_config.id",
            config_columns()
        )),
    )
    .await?
    {
        let mut record = Map::new();
        record.insert("id".into(), row.get("id").to_json());
        for (field, _) in CONFIG_FIELDS {
            record.insert((*field).into(), row.get(field).to_json());
        }
        let tags = db::all(
            db,
            sqlx::query("SELECT endpoint_tag.name FROM endpoint_tag, endpoint_tag_association WHERE $1 = endpoint_tag_association.config_id AND endpoint_tag.id = endpoint_tag_association.tag_id")
                .bind(row.id()),
        )
        .await?;
        record.insert(
            "tags".into(),
            Json::Array(tags.iter().map(|t| t.get("name").to_json()).collect()),
        );
        configs.push(Json::Object(record));
    }
    let mut mappings = Vec::new();
    for row in db::all(db, sqlx::query("SELECT id, mapping_group_id, tenant_value, company_id, description, created_at FROM global_mapping ORDER BY global_mapping.id")).await? {
        anyhow::ensure!(!row.get("created_at").is_null(), "'NoneType' object has no attribute 'isoformat'");
        let mut m = Map::new();
        for k in ["id", "mapping_group_id", "tenant_value", "company_id", "description", "created_at"] {
            m.insert(k.into(), row.get(k).to_json());
        }
        mappings.push(Json::Object(m));
    }
    let mut hooks = Vec::new();
    let cols = CUSTOMER_WEBHOOK_FIELDS.join(", ");
    for row in db::all(
        db,
        sqlx::query(&format!(
            "SELECT id, {cols} FROM customer_webhook ORDER BY customer_webhook.id"
        )),
    )
    .await?
    {
        let mut m = Map::new();
        m.insert("id".into(), row.get("id").to_json());
        for f in CUSTOMER_WEBHOOK_FIELDS {
            m.insert((*f).into(), row.get(f).to_json());
        }
        hooks.push(Json::Object(m));
    }
    let mut preferences = Vec::new();
    let pcols = PREFERENCE_FIELDS
        .iter()
        .map(|(f, _)| format!("user_preference.{f}"))
        .collect::<Vec<_>>()
        .join(", ");
    for row in db::all(db, sqlx::query(&format!("SELECT \"user\".username, {pcols} FROM user_preference JOIN \"user\" ON \"user\".id = user_preference.user_id ORDER BY \"user\".username"))).await? {
        let mut m = Map::new();
        m.insert("username".into(), row.get("username").to_json());
        for (f, _) in PREFERENCE_FIELDS {
            m.insert((*f).into(), row.get(f).to_json());
        }
        preferences.push(Json::Object(m));
    }
    Ok(json!({
        "format": BACKUP_FORMAT,
        "version": BACKUP_VERSION,
        "generated_at": templates::isoformat(&now_naive(), true, 'T'),
        "configs": configs,
        "global_mappings": mappings,
        "customer_webhooks": hooks,
        "preferences": preferences,
    }))
}

/// The plaintext inside the token: purpose prefix + sorted compact JSON (ensure_ascii).
pub fn backup_plaintext(doc: &Json) -> Vec<u8> {
    let mut out = BACKUP_PURPOSE_PREFIX.to_vec();
    out.extend(
        pyjson::dumps(
            doc,
            pyjson::Opts {
                sort_keys: true,
                ..pyjson::COMPACT
            },
        )
        .into_bytes(),
    );
    out
}

pub async fn export_backup(db: &sqlx::PgPool) -> anyhow::Result<Vec<u8>> {
    let doc = export_document(db).await?;
    Ok(crypto::fernet()?
        .encrypt(&backup_plaintext(&doc))
        .into_bytes())
}

// ---------------------------------------------------------------------------------------------
// Parse
// ---------------------------------------------------------------------------------------------

/// `base64.urlsafe_b64decode` is lenient: characters outside the alphabet are skipped and `+/`
/// count as `-_`. Return the canonical token Python would have decoded.
fn canonical_token(raw: &[u8]) -> Option<String> {
    use base64::Engine;
    let cleaned: String = raw
        .iter()
        .filter_map(|&b| match b {
            b'+' => Some('-'),
            b'/' => Some('_'),
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' => Some(b as char),
            _ => None,
        })
        .collect();
    let bytes = base64::engine::general_purpose::URL_SAFE_NO_PAD
        .decode(cleaned.as_bytes())
        .ok()?;
    Some(base64::engine::general_purpose::URL_SAFE.encode(bytes))
}

fn decrypt_with(f: &fernet::Fernet, raw: &[u8]) -> Option<Vec<u8>> {
    f.decrypt(&canonical_token(raw)?).ok()
}

/// `parse_backup`.
pub fn parse_backup_with(f: &fernet::Fernet, raw: &[u8]) -> R<Map<String, Json>> {
    if raw.is_empty() || raw.len() > MAX_BACKUP_BYTES {
        return invalid("Backup is empty or exceeds 5 MiB");
    }
    let auth_failed =
        || RestoreErr::Invalid("Backup authentication or JSON validation failed".into());
    // bytes.lstrip(): space, \t, \n, \r, \x0b, \x0c.
    let start = raw
        .iter()
        .position(|b| !matches!(b, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c))
        .unwrap_or(raw.len());
    let trimmed = &raw[start..];
    let document = if trimmed.starts_with(b"[") || trimmed.starts_with(b"{") {
        let text = std::str::from_utf8(raw).map_err(|_| auth_failed())?;
        let decoded = pyjson::loads(text).map_err(|_| auth_failed())?;
        if decoded.is_array() {
            json!({"format": "legacy", "version": 1, "configs": decoded})
        } else {
            decoded
        }
    } else {
        let plain = decrypt_with(f, raw).ok_or_else(auth_failed)?;
        let plain = plain.strip_prefix(BACKUP_PURPOSE_PREFIX).unwrap_or(&plain);
        let text = std::str::from_utf8(plain).map_err(|_| auth_failed())?;
        pyjson::loads(text).map_err(|_| auth_failed())?
    };
    let Json::Object(document) = document else {
        return invalid("Backup root must be an object");
    };
    match document.get("version") {
        // `version not in {1, 2}` hashes the value: a list or dict is a TypeError, not a validation error.
        Some(Json::Array(_) | Json::Object(_)) => {
            return Err(RestoreErr::Other(anyhow::anyhow!("unhashable type")));
        }
        v if !version_matches(v) => return invalid("Unsupported backup version"),
        _ => {}
    }
    match document.get("configs") {
        Some(Json::Array(a)) if a.len() <= MAX_CONFIGS => {}
        _ => return invalid("Backup contains an invalid configuration list"),
    }
    Ok(document)
}

/// `value in (1, BACKUP_VERSION)` with Python equality (True == 1, 2.0 == 2).
fn version_matches(v: Option<&Json>) -> bool {
    match v {
        Some(Json::Bool(b)) => *b,
        Some(Json::Number(n)) => n.as_f64().is_some_and(|f| f == 1.0 || f == 2.0),
        _ => false,
    }
}

pub fn parse_backup(raw: &[u8]) -> R<Map<String, Json>> {
    parse_backup_with(crypto::fernet()?, raw)
}

// ---------------------------------------------------------------------------------------------
// Restore
// ---------------------------------------------------------------------------------------------

fn valid_restored_id(v: &Json, maximum: usize) -> bool {
    v.as_str().is_some_and(|s| {
        (1..=maximum).contains(&plen(s))
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    })
}

/// `_credential_from_other_purpose`.
fn credential_from_other_purpose(plaintext: &str) -> bool {
    if plaintext.as_bytes().starts_with(BACKUP_PURPOSE_PREFIX) {
        return true;
    }
    let stripped = plaintext.trim_start_matches(crate::pystr::isspace);
    if !(stripped.starts_with('{') || stripped.starts_with('[')) {
        return false;
    }
    let Ok(document) = pyjson::loads(stripped) else {
        return false;
    };
    match &document {
        Json::Array(items) => {
            !items.is_empty()
                && items
                    .iter()
                    .all(|i| i.as_object().is_some_and(|o| o.contains_key("id")))
        }
        Json::Object(o) => {
            version_matches(o.get("version")) && o.get("configs").is_some_and(Json::is_array)
        }
        _ => false,
    }
}

fn decrypt(value: &str) -> R<String> {
    crypto::decrypt_string(value).map_err(|_| RestoreErr::Invalid("decrypt".into()))
}

/// `_restored_credential` (a ValueError becomes the caller's validation message).
fn restored_credential(v: &Json) -> std::result::Result<String, ()> {
    let s = v.as_str().ok_or(())?;
    let plain = crypto::decrypt_string(s).map_err(|_| ())?;
    if plen(&plain) > 2048 || plain.contains(['\r', '\n']) || credential_from_other_purpose(&plain)
    {
        return Err(());
    }
    Ok(plain)
}

/// `_bounded`.
fn bounded(field: &str, v: &Json) -> R<i64> {
    let (_, lo, hi) = INT_BOUNDS
        .iter()
        .find(|(f, _, _)| *f == field)
        .copied()
        .unwrap_or((field, 0, 0));
    let parsed: Option<i128> = match v {
        Json::Bool(_) => None,
        Json::Number(n) => n
            .as_i64()
            .map(i128::from)
            .or_else(|| n.as_u64().map(i128::from))
            .or_else(|| {
                n.as_f64()
                    .filter(|f| f.is_finite())
                    .map(|f| f.trunc() as i128)
            })
            .or_else(|| n.to_string().parse::<i128>().ok()),
        Json::String(s) => pyint::parse_int(s),
        _ => None,
    };
    let Some(p) = parsed else {
        return invalid(&format!("{field} must be an integer"));
    };
    if !(lo..=hi).contains(&p) {
        return invalid(&format!("{field} is outside supported bounds"));
    }
    Ok(p as i64)
}

/// A JSON value bound to a typed column, coerced as psycopg2's literal + Postgres assignment would.
enum Bound {
    Text(Option<String>),
    Int(Option<i64>),
    Float(Option<f64>),
    Bool(Option<bool>),
    Ts(chrono::NaiveDateTime),
}

fn coerce(col: Col, field: &str, v: &Json) -> R<Bound> {
    let bad = || {
        RestoreErr::Other(anyhow::anyhow!(
            "{field}: value cannot be stored in its column"
        ))
    };
    Ok(match (col, v) {
        (Col::Text, Json::Null) => Bound::Text(None),
        (Col::Int, Json::Null) => Bound::Int(None),
        (Col::Bool, Json::Null) => Bound::Bool(None),
        (Col::Text, Json::String(s)) => Bound::Text(Some(s.clone())),
        (Col::Text, Json::Bool(b)) => Bound::Text(Some(b.to_string())),
        (Col::Text, Json::Number(n)) => Bound::Text(Some(if n.is_i64() || n.is_u64() {
            n.to_string()
        } else {
            pyjson::float_repr(n.as_f64().ok_or_else(bad)?)
        })),
        (Col::Int, Json::Number(n)) => {
            let i = match n.as_i64() {
                Some(i) => i,
                None => n
                    .as_f64()
                    .filter(|f| f.is_finite() && f.abs() < 2.2e9)
                    .ok_or_else(bad)?
                    .round() as i64,
            };
            i32::try_from(i).map_err(|_| bad())?;
            Bound::Int(Some(i))
        }
        (Col::Int, Json::String(s)) => {
            Bound::Int(Some(s.trim().parse::<i32>().map_err(|_| bad())?.into()))
        }
        (Col::Bool, Json::Bool(b)) => Bound::Bool(Some(*b)),
        (Col::Bool, Json::String(s)) => {
            Bound::Bool(Some(match s.trim().to_ascii_lowercase().as_str() {
                "t" | "true" | "y" | "yes" | "on" | "1" => true,
                "f" | "false" | "n" | "no" | "off" | "0" => false,
                _ => return Err(bad()),
            }))
        }
        _ => return Err(bad()),
    })
}

fn bind<'q>(q: db::Query<'q>, b: Bound) -> db::Query<'q> {
    match b {
        Bound::Text(v) => q.bind(v),
        Bound::Int(v) => q.bind(v.map(|i| i as i32)),
        Bound::Float(v) => q.bind(v),
        Bound::Bool(v) => q.bind(v),
        Bound::Ts(v) => q.bind(v),
    }
}

/// INSERT or UPDATE with dynamically chosen columns.
async fn write_row(
    tx: &mut PgConnection,
    table: &str,
    key: (&str, &str),
    insert: bool,
    cols: Vec<(String, Bound)>,
) -> R<()> {
    if cols.is_empty() && !insert {
        return Ok(());
    }
    let sql = if insert {
        let names: Vec<String> = std::iter::once(key.0.to_string())
            .chain(cols.iter().map(|(c, _)| c.clone()))
            .collect();
        let marks: Vec<String> = (1..=names.len()).map(|i| format!("${i}")).collect();
        format!(
            "INSERT INTO {table} ({}) VALUES ({})",
            names.join(", "),
            marks.join(", ")
        )
    } else {
        let sets: Vec<String> = cols
            .iter()
            .enumerate()
            .map(|(i, (c, _))| format!("{c} = ${}", i + 2))
            .collect();
        // SQLAlchemy writes a row (and its onupdate timestamp) only when a value changed.
        let changed: Vec<String> = cols
            .iter()
            .enumerate()
            .filter(|(_, (c, _))| c != "updated_at")
            .map(|(i, (c, _))| format!("{c} IS DISTINCT FROM ${}", i + 2))
            .collect();
        let only_if = if changed.is_empty() {
            String::new()
        } else {
            format!(" AND ({})", changed.join(" OR "))
        };
        format!(
            "UPDATE {table} SET {} WHERE {} = $1{only_if}",
            sets.join(", "),
            key.0
        )
    };
    let mut q = sqlx::query(&sql).bind(key.1.to_string());
    for (_, b) in cols {
        q = bind(q, b);
    }
    q.execute(&mut *tx).await?;
    Ok(())
}

fn col_type(field: &str) -> Col {
    CONFIG_FIELDS
        .iter()
        .find(|(f, _)| *f == field)
        .map_or(Col::Text, |(_, c)| *c)
}

/// Python-side defaults a new WebhookConfig row gets (models.py); notify_window_minutes is the server's.
fn new_config_defaults() -> anyhow::Result<IndexMap<String, Json>> {
    let token = crypto::encrypt_string(&crate::user_sessions::token_urlsafe(32))?;
    let mut d = IndexMap::new();
    for (k, v) in [
        ("bearer_token", json!(token)),
        ("trigger_field", json!("heartbeat.status")),
        ("open_value", json!("0")),
        ("close_value", json!("1")),
        ("allow_unauthenticated", json!(false)),
        ("is_enabled", json!(true)),
        ("is_pinned", json!(false)),
        ("is_draft", json!(false)),
        ("display_order", json!(0)),
        ("ai_rca_enabled", json!(false)),
        ("global_routing_enabled", json!(false)),
        ("config_health_status", json!("OK")),
        ("bearer_auth_enabled", json!(true)),
        ("rate_limit_per_minute", json!(60)),
        ("retry_enabled", json!(true)),
        ("connectwise_delivery_enabled", json!(true)),
        ("forwarding_enabled", json!(true)),
        ("retry_max_attempts", json!(5)),
        ("retry_base_delay_seconds", json!(1)),
        ("retry_max_delay_seconds", json!(300)),
        ("timeout_alerts_enabled", json!(false)),
        ("timeout_hours", json!(24)),
    ] {
        d.insert(k.to_string(), v);
    }
    Ok(d)
}

fn truthy(v: Option<&Json>) -> bool {
    v.is_some_and(crate::rbac::truthy)
}

/// `restore_backup` inside one transaction; the caller commits.
pub async fn restore_backup(
    tx: &mut PgConnection,
    document: &Map<String, Json>,
) -> R<(usize, bool)> {
    let configs = document["configs"].as_array().cloned().unwrap_or_default();
    let allowed: Vec<&str> = CONFIG_FIELDS
        .iter()
        .map(|(f, _)| *f)
        .chain(["id", "tags"])
        .collect();
    let mut ids: Vec<String> = Vec::new();
    for record in &configs {
        let Some(rec) = record.as_object().filter(|r| {
            r.get("id")
                .and_then(Json::as_str)
                .is_some_and(|s| !s.is_empty())
        }) else {
            return invalid("Every configuration requires a non-empty string id");
        };
        if !valid_restored_id(&rec["id"], 64) {
            return invalid("Configuration ids may only contain letters, digits, '-' and '_'");
        }
        if rec.keys().any(|k| !allowed.contains(&k.as_str())) {
            return invalid("Configuration contains unsupported fields");
        }
        for field in ["bearer_token", "hmac_secret"] {
            if let Some(Json::String(stored)) = rec.get(field)
                && !stored.is_empty()
                && let Ok(plain) = crypto::decrypt_string(stored)
                && credential_from_other_purpose(&plain)
            {
                return invalid("Configuration credentials are invalid");
            }
        }
        if !rec
            .get("name")
            .and_then(Json::as_str)
            .is_some_and(|n| (1..=100).contains(&plen(n)))
        {
            return invalid("Every configuration requires a valid name");
        }
        if CONFIG_FIELDS
            .iter()
            .any(|(f, c)| *c == Col::Bool && rec.get(*f).is_some_and(|v| !v.is_boolean()))
        {
            return invalid("Configuration boolean fields must contain JSON booleans");
        }
        ids.push(rec["id"].as_str().unwrap_or_default().to_string());
    }
    let unique: std::collections::HashSet<&String> = ids.iter().collect();
    if unique.len() != ids.len() {
        return invalid("Backup contains duplicate configuration ids");
    }

    let cols = config_columns();
    let mut existing: IndexMap<String, Rec> = IndexMap::new();
    if !ids.is_empty() {
        for row in db::all(
            &mut *tx,
            sqlx::query(&format!(
                "SELECT id, {cols} FROM webhook_config WHERE webhook_config.id = ANY($1)"
            ))
            .bind(&ids),
        )
        .await?
        {
            existing.insert(row.id(), row);
        }
    }
    for record in &configs {
        let rec = record.as_object().cloned().unwrap_or_default();
        let id = rec["id"].as_str().unwrap_or_default().to_string();
        let is_new = !existing.contains_key(&id);
        // The attribute state after the assignments: the row's values, or the new object's.
        let mut state: IndexMap<String, Json> = match existing.get(&id) {
            Some(row) => CONFIG_FIELDS
                .iter()
                .map(|(f, _)| (f.to_string(), row.get(f).to_json()))
                .collect(),
            None => IndexMap::from([("name".to_string(), rec["name"].clone())]),
        };
        let mut assigned: IndexMap<String, Json> = IndexMap::new();
        let auto_link = rec
            .get("auto_link_configuration_enabled")
            .cloned()
            .unwrap_or(json!(false));
        assigned.insert("auto_link_configuration_enabled".into(), auto_link);
        for (field, _) in CONFIG_FIELDS {
            let Some(raw) = rec.get(*field) else { continue };
            let mut value = if INT_BOUNDS.iter().any(|(f, _, _)| f == field) {
                json!(bounded(field, raw)?)
            } else {
                raw.clone()
            };
            if value.as_str().is_some_and(|s| plen(s) > 100_000) {
                return invalid(&format!("{field} exceeds the maximum length"));
            }
            // @validates("bearer_token", "hmac_secret"): stored encrypted.
            if matches!(*field, "bearer_token" | "hmac_secret") && crate::rbac::truthy(&value) {
                // A non-string reaches `value.encode()` in ensure_encrypted: AttributeError.
                let s = value.as_str().ok_or_else(|| {
                    RestoreErr::Other(anyhow::anyhow!("{field} must be a string"))
                })?;
                value = json!(crypto::ensure_encrypted(s)?);
            }
            assigned.insert(field.to_string(), value);
        }
        for (k, v) in &assigned {
            state.insert(k.clone(), v.clone());
        }
        let tags = rec.get("tags").cloned().unwrap_or(json!([]));
        let tag_names: Vec<String> = match &tags {
            Json::Array(a)
                if a.len() <= 12 && a.iter().all(|t| t.as_str().is_some_and(|s| plen(s) <= 64)) =>
            {
                a.iter()
                    .filter_map(|t| t.as_str().map(str::to_string))
                    .collect()
            }
            _ => return invalid("Configuration tags are invalid"),
        };
        let base_delay = int_or(state.get("retry_base_delay_seconds"), 1);
        let max_delay = int_or(state.get("retry_max_delay_seconds"), 300);
        if max_delay < base_delay {
            return invalid("retry_max_delay_seconds must be at least retry_base_delay_seconds");
        }
        let bearer_enabled = state.get("bearer_auth_enabled") != Some(&Json::Bool(false));
        if !bearer_enabled
            && !truthy(state.get("hmac_secret"))
            && !truthy(state.get("allow_unauthenticated"))
        {
            return invalid(&format!(
                "Endpoint {} has no approved authentication mode",
                py_str(state.get("name").unwrap_or(&Json::Null))
            ));
        }

        let mut write: Vec<(String, Bound)> = Vec::new();
        if is_new {
            let mut values = new_config_defaults()?;
            values.insert("name".into(), rec["name"].clone());
            for (k, v) in assigned {
                values.insert(k, v);
            }
            for (k, v) in values {
                let col = if k == "config_health_status" {
                    Col::Text
                } else {
                    col_type(&k)
                };
                write.push((k.clone(), coerce(col, &k, &v)?));
            }
            write.push(("created_at".into(), Bound::Ts(now_naive())));
            write_row(tx, "webhook_config", ("id", &id), true, write).await?;
        } else {
            for (k, v) in assigned {
                write.push((k.clone(), coerce(col_type(&k), &k, &v)?));
            }
            write_row(tx, "webhook_config", ("id", &id), false, write).await?;
        }
        if !tag_names.is_empty() {
            let known = db::all(
                &mut *tx,
                sqlx::query("SELECT id, name FROM endpoint_tag WHERE endpoint_tag.name = ANY($1)")
                    .bind(&tag_names),
            )
            .await?;
            let mut tag_ids = Vec::new();
            for name in &tag_names {
                match known.iter().find(|t| t.s("name") == Some(name.as_str())) {
                    Some(t) => tag_ids.push(t.id()),
                    None => {
                        let tid = new_id();
                        sqlx::query(
                            "INSERT INTO endpoint_tag (id, name, created_at) VALUES ($1, $2, $3)",
                        )
                        .bind(&tid)
                        .bind(name)
                        .bind(now_naive())
                        .execute(&mut *tx)
                        .await?;
                        tag_ids.push(tid);
                    }
                }
            }
            sqlx::query("DELETE FROM endpoint_tag_association WHERE config_id = $1")
                .bind(&id)
                .execute(&mut *tx)
                .await?;
            for tid in tag_ids {
                sqlx::query(
                    "INSERT INTO endpoint_tag_association (config_id, tag_id) VALUES ($1, $2)",
                )
                .bind(&id)
                .bind(tid)
                .execute(&mut *tx)
                .await?;
            }
        }
    }

    let mappings = document
        .get("global_mappings")
        .cloned()
        .unwrap_or(json!([]));
    let Json::Array(mappings) = mappings else {
        return invalid("Global mappings are invalid");
    };
    if mappings.len() > MAX_CONFIGS {
        return invalid("Global mappings are invalid");
    }
    for mapping in &mappings {
        let Some(m) = mapping.as_object() else {
            return invalid("Global mapping must be an object");
        };
        let Some(tenant) = m
            .get("tenant_value")
            .and_then(Json::as_str)
            .filter(|t| (1..=255).contains(&plen(t)))
        else {
            return invalid("Global mapping tenant is invalid");
        };
        let Some(company) = m
            .get("company_id")
            .and_then(Json::as_str)
            .filter(|c| (1..=50).contains(&plen(c)))
        else {
            return invalid("Global mapping company is invalid");
        };
        let row = db::one(
            &mut *tx,
            sqlx::query(
                "SELECT id FROM global_mapping WHERE global_mapping.tenant_value = $1 LIMIT 1",
            )
            .bind(tenant),
        )
        .await?;
        let group = match m.get("mapping_group_id") {
            None | Some(Json::Null) => None,
            Some(Json::String(g)) if (1..=36).contains(&plen(g)) => Some(g.clone()),
            _ => return invalid("Global mapping group id is invalid"),
        };
        let description = m
            .get("description")
            .filter(|d| crate::rbac::truthy(d))
            .map(py_str)
            .unwrap_or_default();
        let description: String = description.chars().take(255).collect();
        let description = Some(description).filter(|d| !d.is_empty());
        match row {
            Some(r) => {
                // SQLAlchemy emits the UPDATE (and the onupdate timestamp) only when a value changed.
                sqlx::query("UPDATE global_mapping SET mapping_group_id = $2, company_id = $3, description = $4, updated_at = $5 WHERE id = $1 AND (mapping_group_id IS DISTINCT FROM $2 OR company_id IS DISTINCT FROM $3 OR description IS DISTINCT FROM $4)")
                    .bind(r.id())
                    .bind(&group)
                    .bind(company)
                    .bind(&description)
                    .bind(now_naive())
                    .execute(&mut *tx)
                    .await?;
            }
            None => {
                sqlx::query("INSERT INTO global_mapping (id, mapping_group_id, tenant_value, company_id, description, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, $7)")
                    .bind(new_id())
                    .bind(&group)
                    .bind(tenant)
                    .bind(company)
                    .bind(&description)
                    .bind(now_naive())
                    .bind(now_naive())
                    .execute(&mut *tx)
                    .await?;
            }
        }
    }

    let preferences = document.get("preferences").cloned().unwrap_or(json!([]));
    let Json::Array(preferences) = preferences else {
        return invalid("User preferences are invalid");
    };
    if preferences.len() > MAX_CONFIGS {
        return invalid("User preferences are invalid");
    }
    for record in &preferences {
        let Some(p) = record
            .as_object()
            .filter(|p| p.get("username").is_some_and(Json::is_string))
        else {
            return invalid("User preference owner is invalid");
        };
        let username = p["username"].as_str().unwrap_or_default();
        let Some(user) = db::one(
            &mut *tx,
            sqlx::query("SELECT id FROM \"user\" WHERE \"user\".username = $1 LIMIT 1")
                .bind(username),
        )
        .await?
        else {
            continue;
        };
        let pref = db::one(
            &mut *tx,
            sqlx::query(
                "SELECT id FROM user_preference WHERE user_preference.user_id = $1 LIMIT 1",
            )
            .bind(user.id()),
        )
        .await?;
        let mut cols: Vec<(String, Bound)> = Vec::new();
        for (field, col) in PREFERENCE_FIELDS {
            if let Some(v) = p.get(*field) {
                cols.push((field.to_string(), coerce(*col, field, v)?));
            }
        }
        match pref {
            Some(row) => {
                if !cols.is_empty() {
                    cols.push(("updated_at".into(), Bound::Ts(now_naive())));
                    write_row(tx, "user_preference", ("id", &row.id()), false, cols).await?;
                }
            }
            None => {
                let mut values: IndexMap<String, Bound> = IndexMap::new();
                values.insert("user_id".into(), Bound::Text(Some(user.id())));
                for (k, v) in [
                    ("dashboard_compact_mode", false),
                    ("browser_notifications_enabled", false),
                    ("sound_notifications_enabled", false),
                ] {
                    values.insert(k.into(), Bound::Bool(Some(v)));
                }
                values.insert("dashboard_refresh_interval".into(), Bound::Int(Some(30)));
                values.insert("activity_buffer_size".into(), Bound::Int(Some(200)));
                for (k, v) in cols {
                    values.insert(k, v);
                }
                values.insert("created_at".into(), Bound::Ts(now_naive()));
                values.insert("updated_at".into(), Bound::Ts(now_naive()));
                write_row(
                    tx,
                    "user_preference",
                    ("id", &new_id()),
                    true,
                    values.into_iter().collect(),
                )
                .await?;
            }
        }
    }
    restore_customer_webhooks(
        tx,
        document
            .get("customer_webhooks")
            .cloned()
            .unwrap_or(json!([])),
    )
    .await?;
    Ok((configs.len(), !mappings.is_empty()))
}

/// `int(config.x or default)` on the attribute state.
fn int_or(v: Option<&Json>, default: i64) -> i64 {
    match v {
        Some(j) if crate::rbac::truthy(j) => j.as_i64().unwrap_or(default),
        _ => default,
    }
}

// ---------------------------------------------------------------------------------------------
// Customer webhooks (services/customer_webhooks.py, the restore path)
// ---------------------------------------------------------------------------------------------

/// `ipaddress.ip_address(host)` and its `is_global` / `is_multicast` / `is_site_local`.
fn public_address(host: &str) -> Option<bool> {
    let addr: IpAddr = host.parse().ok()?;
    let inn = |r: &str| crate::netutil::ip_in_network(addr, r).unwrap_or(false);
    let global = match addr {
        IpAddr::V4(_) => {
            let private = [
                "0.0.0.0/8",
                "10.0.0.0/8",
                "127.0.0.0/8",
                "169.254.0.0/16",
                "172.16.0.0/12",
                "192.0.0.0/24",
                "192.0.0.170/31",
                "192.0.2.0/24",
                "192.168.0.0/16",
                "198.18.0.0/15",
                "198.51.100.0/24",
                "203.0.113.0/24",
                "240.0.0.0/4",
                "255.255.255.255/32",
            ]
            .iter()
            .any(|r| inn(r))
                && !inn("192.0.0.9/32")
                && !inn("192.0.0.10/32");
            !inn("100.64.0.0/10") && !private
        }
        IpAddr::V6(v6) => {
            if let Some(v4) = v6.to_ipv4_mapped() {
                return public_address(&v4.to_string());
            }
            let private = [
                "::1/128",
                "::/128",
                "::ffff:0:0/96",
                "64:ff9b:1::/48",
                "100::/64",
                "2001::/23",
                "2001:db8::/32",
                "2002::/16",
                "3fff::/20",
                "fc00::/7",
                "fe80::/10",
            ]
            .iter()
            .any(|r| inn(r))
                && ![
                    "2001:1::1/128",
                    "2001:1::2/128",
                    "2001:3::/32",
                    "2001:4:112::/48",
                    "2001:20::/28",
                    "2001:30::/28",
                ]
                .iter()
                .any(|r| inn(r));
            !private
        }
    };
    let multicast = inn("224.0.0.0/4") || inn("ff00::/8");
    Some(global && !multicast && !inn("fec0::/10"))
}

fn bad_url(url: &str) -> bool {
    url.chars().any(|c| (c as u32) < 33 || c as u32 == 127)
}

/// `validate_target_url`.
fn validate_target_url(url: &str) -> std::result::Result<(), ()> {
    let p = pyurl::urlsplit(url);
    let valid = p.scheme == "https"
        && p.hostname().is_some()
        && p.username().is_none_or(str::is_empty)
        && p.password().is_none_or(str::is_empty)
        && matches!(p.port(), Ok(None | Some(443)))
        && p.fragment.is_empty()
        && plen(url) <= 2048
        && !bad_url(url);
    if !valid {
        return Err(());
    }
    match public_address(&p.hostname().unwrap_or_default()) {
        Some(false) => Err(()),
        _ => Ok(()),
    }
}

fn validate_target_urls(urls: &[Json]) -> std::result::Result<Vec<String>, ()> {
    if !(1..=MAX_TARGETS).contains(&urls.len()) || urls.iter().any(|u| !u.is_string()) {
        return Err(());
    }
    let urls: Vec<String> = urls
        .iter()
        .filter_map(|u| u.as_str().map(str::to_string))
        .collect();
    let unique: std::collections::HashSet<&String> = urls.iter().collect();
    if unique.len() != urls.len() {
        return Err(());
    }
    for u in &urls {
        validate_target_url(u)?;
    }
    Ok(urls)
}

/// `destination_urls` over (target_url, additional_urls) as stored (ciphertext or plaintext).
fn destination_urls(
    target_url: Option<&str>,
    additional_urls: Option<&str>,
) -> std::result::Result<Vec<String>, ()> {
    let enc = |s: &str| crypto::ensure_encrypted(s).map_err(|_| ());
    let additional = match additional_urls.filter(|s| !s.is_empty()) {
        Some(a) => {
            pyjson::loads(&crypto::decrypt_string(&enc(a)?).map_err(|_| ())?).map_err(|_| ())?
        }
        None => json!([]),
    };
    let Json::Array(additional) = additional else {
        return Err(());
    };
    let target = match target_url.filter(|s| !s.is_empty()) {
        Some(t) => crypto::decrypt_string(&enc(t)?).map_err(|_| ())?,
        None => String::new(),
    };
    let mut urls = vec![Json::String(target)];
    urls.extend(additional);
    validate_target_urls(&urls)
}

fn validate_score_path(path: &str) -> std::result::Result<(), ()> {
    if plen(path) > 200 {
        return Err(());
    }
    // \$(?:\.[A-Za-z_][A-Za-z0-9_]*|\[(?:\*|[0-9]{1,5})\])+ with a final field name.
    let b = path.as_bytes();
    if b.first() != Some(&b'$') || b.len() == 1 {
        return Err(());
    }
    let mut i = 1;
    let mut last_field = false;
    while i < b.len() {
        match b[i] {
            b'.' => {
                i += 1;
                if !b
                    .get(i)
                    .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
                {
                    return Err(());
                }
                while b
                    .get(i)
                    .is_some_and(|c| c.is_ascii_alphanumeric() || *c == b'_')
                {
                    i += 1;
                }
                last_field = true;
            }
            b'[' => {
                let end = path[i..].find(']').ok_or(())? + i;
                let inner = &path[i + 1..end];
                if !(inner == "*"
                    || (1..=5).contains(&inner.len()) && inner.bytes().all(|c| c.is_ascii_digit()))
                {
                    return Err(());
                }
                i = end + 1;
                last_field = false;
            }
            _ => return Err(()),
        }
    }
    if last_field { Ok(()) } else { Err(()) }
}

fn numeric_score(v: &Json) -> Option<f64> {
    let n = match v {
        Json::Number(n) => n.as_f64()?,
        Json::String(s) => pyint::parse_float(s)?,
        _ => return None,
    };
    (n.is_finite() && n >= 0.0).then_some(n)
}

fn validate_severity_filter(
    path: &Json,
    minimum: &Json,
) -> std::result::Result<(String, String), ()> {
    let (Some(path), Some(minimum)) = (path.as_str(), minimum.as_str()) else {
        return Err(());
    };
    let m = strip(minimum).to_lowercase();
    let m = if m == "info" {
        "informational".to_string()
    } else {
        m
    };
    if !SEVERITY_LEVELS.contains(&m.as_str()) {
        return Err(());
    }
    let path = strip(path).to_string();
    if !path.is_empty() {
        validate_score_path(&path)?;
    }
    Ok((path, m))
}

fn validate_status_filter(path: &Json) -> std::result::Result<String, ()> {
    let path = strip(path.as_str().ok_or(())?).to_string();
    if !path.is_empty() {
        validate_score_path(&path)?;
    }
    Ok(path)
}

fn validate_pagerduty_url(url: &str) -> std::result::Result<(), ()> {
    let p = pyurl::urlsplit(url);
    let host = p.hostname().unwrap_or_default();
    let ok = p.scheme == "https"
        && (host == "events.pagerduty.com" || host == "events.eu.pagerduty.com")
        && matches!(p.port(), Ok(None | Some(443)))
        && p.path == "/v2/enqueue"
        && p.username().is_none_or(str::is_empty)
        && p.password().is_none_or(str::is_empty)
        && p.query.is_empty()
        && p.fragment.is_empty()
        && !url.contains(['?', '#'])
        && !bad_url(url);
    if ok { Ok(()) } else { Err(()) }
}

fn routing_key_ok(k: &str) -> bool {
    k.len() == 32 && k.bytes().all(|c| c.is_ascii_alphanumeric())
}

/// The hook row while the setters run (attribute state, stored values encrypted).
#[derive(Default)]
struct Hook {
    target_url: Option<String>,
    additional_urls: Option<String>,
    bearer_token: Option<String>,
    signing_secret: Option<String>,
    pagerduty_routing_key: Option<String>,
    payload_format: Option<String>,
    severity_path: Option<String>,
    minimum_severity: Option<String>,
    status_path: Option<String>,
    destination_generation: Option<i64>,
}

async fn cancel_pending(tx: &mut PgConnection, hook_id: &str, exists: bool) -> R<()> {
    if exists {
        sqlx::query("UPDATE customer_webhook_delivery SET status = 'cancelled', payload = '{}', completed_at = $2 WHERE customer_webhook_delivery.webhook_id = $1 AND customer_webhook_delivery.status IN ('pending', 'sending')")
            .bind(hook_id)
            .bind(now_naive())
            .execute(&mut *tx)
            .await?;
    }
    Ok(())
}

fn opt_decrypt(v: &Option<String>) -> R<Option<String>> {
    match v.as_deref().filter(|s| !s.is_empty()) {
        Some(s) => Ok(Some(decrypt(s)?)),
        None => Ok(None),
    }
}

fn enc_opt(v: Option<&str>) -> R<Option<String>> {
    Ok(match v.filter(|s| !s.is_empty()) {
        Some(s) => Some(crypto::ensure_encrypted(s)?),
        None => v.map(str::to_string),
    })
}

async fn restore_customer_webhooks(tx: &mut PgConnection, records: Json) -> R<()> {
    let Json::Array(records) = records else {
        return invalid("Customer webhooks are invalid");
    };
    if records.len() > MAX_CONFIGS {
        return invalid("Customer webhooks are invalid");
    }
    let mut seen: Vec<String> = Vec::new();
    for record in records {
        let Json::Object(given) = record else {
            return invalid("Customer webhook fields are invalid");
        };
        let mut r: Map<String, Json> = Map::new();
        for (k, v) in [
            ("comment", Json::Null),
            ("additional_urls", Json::Null),
            ("payload_format", json!("hookwise")),
            ("pagerduty_routing_key", Json::Null),
            ("severity_path", json!("")),
            ("minimum_severity", json!("high")),
            ("status_path", json!("")),
        ] {
            r.insert(k.into(), v);
        }
        for (k, v) in given {
            r.insert(k, v);
        }
        let expected: std::collections::BTreeSet<&str> = CUSTOMER_WEBHOOK_FIELDS
            .iter()
            .copied()
            .chain(["id"])
            .collect();
        if r.keys()
            .map(String::as_str)
            .collect::<std::collections::BTreeSet<_>>()
            != expected
        {
            return invalid("Customer webhook fields are invalid");
        }
        if !r["comment"].is_null() && !r["comment"].as_str().is_some_and(|c| plen(c) <= 2000) {
            return invalid("Customer webhook comment is invalid");
        }
        for (field, maximum) in [
            ("id", 36),
            ("config_id", 64),
            ("company_id", 50),
            ("name", 100),
        ] {
            if !r[field]
                .as_str()
                .is_some_and(|s| (1..=maximum).contains(&plen(strip(s))))
            {
                return invalid(&format!("Customer webhook {field} is invalid"));
            }
        }
        if !valid_restored_id(&r["id"], 36) || !valid_restored_id(&r["config_id"], 64) {
            return invalid("Customer webhook ids may only contain letters, digits, '-' and '_'");
        }
        let id = r["id"].as_str().unwrap_or_default().to_string();
        if seen.contains(&id) {
            return invalid("Duplicate customer webhook id");
        }
        seen.push(id.clone());
        let config_id = r["config_id"].as_str().unwrap_or_default().to_string();
        if db::one(
            &mut *tx,
            sqlx::query("SELECT id FROM webhook_config WHERE id = $1").bind(&config_id),
        )
        .await?
        .is_none()
        {
            return invalid("Customer webhook source does not exist");
        }
        let Some(min_score) =
            numeric_score(&r["minimum_score"]).filter(|_| r["is_enabled"].is_boolean())
        else {
            return invalid("Customer webhook threshold or state is invalid");
        };
        let checked = (|| -> std::result::Result<(Vec<String>, String, String, String), ()> {
            let (Some(score_path), Some(target)) =
                (r["score_path"].as_str(), r["target_url"].as_str())
            else {
                return Err(());
            };
            if !score_path.is_empty() {
                validate_score_path(score_path)?;
            }
            let (sev_path, sev_min) =
                validate_severity_filter(&r["severity_path"], &r["minimum_severity"])?;
            let status_path = validate_status_filter(&r["status_path"])?;
            if !r["additional_urls"].is_null() && !r["additional_urls"].is_string() {
                return Err(());
            }
            let urls = destination_urls(Some(target), r["additional_urls"].as_str())?;
            for field in ["bearer_token", "signing_secret", "pagerduty_routing_key"] {
                if !r[field].is_null() {
                    restored_credential(&r[field])?;
                }
            }
            Ok((urls, sev_path, sev_min, status_path))
        })();
        let Ok((urls, sev_path, sev_min, status_path)) = checked else {
            return invalid("Customer webhook target, path or credentials are invalid");
        };
        let row = db::one(
            &mut *tx,
            sqlx::query("SELECT id, company_id, config_id, target_url, additional_urls, bearer_token, signing_secret, pagerduty_routing_key, payload_format, severity_path, minimum_severity, status_path, destination_generation FROM customer_webhook WHERE customer_webhook.id = $1 LIMIT 1 FOR UPDATE")
                .bind(&id),
        )
        .await?;
        if let Some(row) = &row
            && (row.s("company_id") != r["company_id"].as_str()
                || row.s("config_id") != Some(config_id.as_str()))
        {
            return invalid("Existing customer webhook source and customer cannot change");
        }
        let exists = row.is_some();
        let mut h = match &row {
            Some(row) => Hook {
                target_url: row.s("target_url").map(str::to_string),
                additional_urls: row.s("additional_urls").map(str::to_string),
                bearer_token: row.s("bearer_token").map(str::to_string),
                signing_secret: row.s("signing_secret").map(str::to_string),
                pagerduty_routing_key: row.s("pagerduty_routing_key").map(str::to_string),
                payload_format: row.s("payload_format").map(str::to_string),
                severity_path: row.s("severity_path").map(str::to_string),
                minimum_severity: row.s("minimum_severity").map(str::to_string),
                status_path: row.s("status_path").map(str::to_string),
                destination_generation: row.i("destination_generation"),
            },
            None => Hook::default(),
        };

        // set_destination(hook, urls, credentials)
        let mut creds: IndexMap<&str, Option<String>> = IndexMap::new();
        for field in ["bearer_token", "signing_secret", "pagerduty_routing_key"] {
            let v = r[field].as_str().filter(|s| !s.is_empty());
            creds.insert(
                field,
                match v {
                    Some(s) => Some(crypto::ensure_encrypted(s)?),
                    None => None,
                },
            );
        }
        let has_target = h.target_url.as_deref().is_some_and(|s| !s.is_empty());
        let changed = has_target
            && destination_urls(h.target_url.as_deref(), h.additional_urls.as_deref())
                .map_err(|_| RestoreErr::Other(anyhow::anyhow!("stored destination is invalid")))?
                != urls;
        let old_key = opt_decrypt(&h.pagerduty_routing_key)?;
        let submitted_key = opt_decrypt(&creds["pagerduty_routing_key"])?;
        let key_changed = has_target && old_key != submitted_key;
        if changed {
            for field in ["bearer_token", "signing_secret", "pagerduty_routing_key"] {
                let old = match field {
                    "bearer_token" => h.bearer_token.take(),
                    "signing_secret" => h.signing_secret.take(),
                    _ => h.pagerduty_routing_key.take(),
                };
                if let (Some(old), Some(new)) = (
                    old.as_deref().filter(|s| !s.is_empty()),
                    creds[field].clone(),
                ) && decrypt(old)? == decrypt(&new)?
                {
                    creds.insert(field, None);
                }
            }
        }
        if changed || key_changed {
            h.destination_generation = Some(h.destination_generation.unwrap_or(1) + 1);
            cancel_pending(tx, &id, exists).await?;
        }
        h.target_url = enc_opt(Some(&urls[0]))?;
        h.additional_urls = if urls.len() > 1 {
            enc_opt(Some(&pyjson::dumps(&json!(urls[1..]), pyjson::DUMPS)))?
        } else {
            None
        };
        h.bearer_token = creds["bearer_token"].clone();
        h.signing_secret = creds["signing_secret"].clone();
        h.pagerduty_routing_key = creds["pagerduty_routing_key"].clone();

        // set_payload_format(hook, payload_format)
        let format_err =
            || RestoreErr::Invalid("Customer webhook format or PagerDuty key is invalid".into());
        let payload_format = r["payload_format"]
            .as_str()
            .filter(|f| *f == "hookwise" || *f == "pagerduty")
            .ok_or_else(format_err)?
            .to_string();
        let mut key = h.pagerduty_routing_key.clone();
        if payload_format == "pagerduty" {
            let dest = destination_urls(h.target_url.as_deref(), h.additional_urls.as_deref())
                .map_err(|_| format_err())?;
            for u in &dest {
                validate_pagerduty_url(u).map_err(|_| format_err())?;
            }
            let Some(k) = key.as_deref().filter(|k| !k.is_empty()) else {
                return Err(format_err());
            };
            if !routing_key_ok(&decrypt(k).map_err(|_| format_err())?) {
                return Err(format_err());
            }
        } else {
            key = None;
        }
        let old_format = h
            .payload_format
            .clone()
            .filter(|f| !f.is_empty())
            .unwrap_or_else(|| "hookwise".into());
        let old_key = opt_decrypt(&h.pagerduty_routing_key)?;
        let new_key = opt_decrypt(&key)?;
        if old_format != payload_format || old_key != new_key {
            h.destination_generation =
                Some(h.destination_generation.filter(|g| *g != 0).unwrap_or(1) + 1);
            cancel_pending(tx, &id, exists).await?;
        }
        h.payload_format = Some(payload_format);
        h.pagerduty_routing_key = key;

        // set_severity_filter / set_status_filter
        let current = (
            h.severity_path.clone().unwrap_or_default(),
            h.minimum_severity
                .clone()
                .filter(|m| !m.is_empty())
                .unwrap_or_else(|| "high".into()),
        );
        if current != (sev_path.clone(), sev_min.clone()) {
            h.destination_generation =
                Some(h.destination_generation.filter(|g| *g != 0).unwrap_or(1) + 1);
            cancel_pending(tx, &id, exists).await?;
        }
        h.severity_path = Some(sev_path);
        h.minimum_severity = Some(sev_min);
        if h.status_path.clone().unwrap_or_default() != status_path {
            h.destination_generation =
                Some(h.destination_generation.filter(|g| *g != 0).unwrap_or(1) + 1);
            cancel_pending(tx, &id, exists).await?;
        }
        h.status_path = Some(status_path);

        let cols: Vec<(String, Bound)> = vec![
            ("target_url".into(), Bound::Text(h.target_url)),
            ("additional_urls".into(), Bound::Text(h.additional_urls)),
            ("bearer_token".into(), Bound::Text(h.bearer_token)),
            ("signing_secret".into(), Bound::Text(h.signing_secret)),
            (
                "pagerduty_routing_key".into(),
                Bound::Text(h.pagerduty_routing_key),
            ),
            ("payload_format".into(), Bound::Text(h.payload_format)),
            ("severity_path".into(), Bound::Text(h.severity_path)),
            ("minimum_severity".into(), Bound::Text(h.minimum_severity)),
            ("status_path".into(), Bound::Text(h.status_path)),
            (
                "destination_generation".into(),
                Bound::Int(Some(h.destination_generation.unwrap_or(1))),
            ),
            (
                "name".into(),
                Bound::Text(r["name"].as_str().map(str::to_string)),
            ),
            (
                "comment".into(),
                Bound::Text(r["comment"].as_str().map(str::to_string)),
            ),
            ("config_id".into(), Bound::Text(Some(config_id.clone()))),
            (
                "company_id".into(),
                Bound::Text(r["company_id"].as_str().map(str::to_string)),
            ),
            (
                "score_path".into(),
                Bound::Text(r["score_path"].as_str().map(str::to_string)),
            ),
            ("minimum_score".into(), Bound::Float(Some(min_score))),
            ("is_enabled".into(), Bound::Bool(r["is_enabled"].as_bool())),
        ];
        let mut cols = cols;
        if !exists {
            cols.push(("created_at".into(), Bound::Ts(now_naive())));
        }
        write_row(tx, "customer_webhook", ("id", &id), !exists, cols).await?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// rust/harness/test.env: a test-only key, also used to make the Python fixture.
    const KEY: &str = "Vd1u5n0dYc9c0b9zHq8m2tM1kq3iYp4x7l7s9oGm8aE=";

    #[test]
    fn python_backup_parses_and_round_trips() {
        let f = fernet::Fernet::new(KEY).expect("key");
        let token = include_bytes!("../tests/fixtures/python-backup.hwbackup");
        let python_json = include_str!("../tests/fixtures/python-backup.json");
        let doc = parse_backup_with(&f, token).unwrap_or_else(|e| panic!("{e:?}"));
        assert_eq!(doc["version"], json!(2));
        // Re-serialising the parsed document gives Python's exact bytes.
        let plain = backup_plaintext(&Json::Object(doc.clone()));
        assert_eq!(
            &plain[BACKUP_PURPOSE_PREFIX.len()..],
            python_json.as_bytes()
        );
        // A Rust-made token parses back to the same document (and Python's Fernet reads it).
        let rust_token = f.encrypt(&plain);
        assert_eq!(
            parse_backup_with(&f, rust_token.as_bytes()).ok(),
            Some(doc.clone())
        );
        // Python's urlsafe_b64decode skips stray whitespace.
        let mut padded = token.to_vec();
        padded.extend(b"\r\n");
        assert!(parse_backup_with(&f, &padded).is_ok());
    }

    #[test]
    fn parse_rules() {
        let f = fernet::Fernet::new(KEY).expect("key");
        let err = |raw: &[u8]| match parse_backup_with(&f, raw) {
            Err(RestoreErr::Invalid(m)) => m,
            Err(RestoreErr::Other(e)) => format!("other: {e}"),
            Ok(_) => "ok".into(),
        };
        assert_eq!(err(b""), "Backup is empty or exceeds 5 MiB");
        assert_eq!(err(b"[]"), "ok");
        assert_eq!(err(b"  {\"version\": true, \"configs\": []}"), "ok");
        assert_eq!(err(b"{\"version\": 2.0, \"configs\": []}"), "ok");
        assert_eq!(
            err(b"{\"version\": 3, \"configs\": []}"),
            "Unsupported backup version"
        );
        assert!(err(b"{\"version\": [], \"configs\": []}").starts_with("other"));
        assert_eq!(
            err(b"{\"version\": 1}"),
            "Backup contains an invalid configuration list"
        );
        assert_eq!(
            err(b"\"x\""),
            "Backup authentication or JSON validation failed"
        );
        assert_eq!(
            err(b"{bad"),
            "Backup authentication or JSON validation failed"
        );
        let bare = f.encrypt(b"[{\"id\": \"a\", \"name\": \"n\"}]");
        // Bare JSON inside a token is not converted from the legacy list form.
        assert_eq!(err(bare.as_bytes()), "Backup root must be an object");
    }

    #[test]
    fn helpers_match_python() {
        assert!(validate_score_path("$.score").is_ok());
        assert!(validate_score_path("$.Results[*].Score").is_ok());
        assert!(validate_score_path("$.a[1]").is_err());
        assert!(validate_score_path("$").is_err());
        assert!(validate_score_path("$..a").is_err());
        assert!(validate_target_url("https://hooks.example.com/x").is_ok());
        assert!(validate_target_url("https://10.0.0.1/x").is_err());
        assert!(validate_target_url("https://8.8.8.8/x").is_ok());
        assert!(validate_target_url("http://hooks.example.com/x").is_err());
        assert!(validate_target_url("https://u:p@hooks.example.com/x").is_err());
        assert!(validate_target_url("https://hooks.example.com:8443/x").is_err());
        assert!(credential_from_other_purpose("hookwise-config-backup\n{}"));
        assert!(credential_from_other_purpose(
            " {\"version\": 1, \"configs\": []}"
        ));
        assert!(!credential_from_other_purpose("{\"a\": 1}"));
        assert!(!credential_from_other_purpose("[]"));
        assert_eq!(numeric_score(&json!(" 5 ")), Some(5.0));
        assert_eq!(numeric_score(&json!(true)), None);
        assert_eq!(numeric_score(&json!(-1)), None);
        assert_eq!(bounded("timeout_hours", &json!("12")).ok(), Some(12));
        assert_eq!(bounded("timeout_hours", &json!(12.9)).ok(), Some(12));
        assert!(matches!(
            bounded("timeout_hours", &json!(true)),
            Err(RestoreErr::Invalid(_))
        ));
    }
}
