//! services/cipp_defender.py: CIPP Defender incident correlation and per-incident state.

use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, Utc};
use indexmap::IndexSet;
use serde_json::{Map, Value as Json, json};
use sha2::{Digest, Sha256};

use super::get;
use crate::db::Cell;
use crate::pyjson::{py_str, truthy};
use crate::pystr::{casefold, isspace, split_ws, strip};
use crate::worker::orm::{self, Session};

const DEFAULT_BASELINE_HOURS: i64 = 48;
const MAX_BASELINE_HOURS: i64 = 24 * 30;
const INCIDENT_ID_FIELDS: [&str; 4] = ["IncidentId", "IncidentID", "incidentId", "incident_id"];
const ALERT_ID_FIELDS: [&str; 4] = ["AlertId", "AlertID", "alertId", "alert_id"];
const CREATED_FIELDS: [&str; 4] = [
    "CreatedAt",
    "CreatedDateTime",
    "Created",
    "FirstActivityDateTime",
];

#[derive(Debug, Clone)]
pub struct Incident {
    pub incident_key: String,
    pub display_id: String,
    pub data: Json,
    pub payload_hash: String,
    pub alert_ids: Vec<String>,
    pub new_alert_ids: Vec<String>,
    pub actionable: bool,
    pub ticket_id: Option<i64>,
}

pub struct Delta {
    pub tenant_key: String,
    pub incidents: Vec<Incident>,
}

impl Delta {
    pub fn actionable_count(&self) -> usize {
        self.incidents.iter().filter(|i| i.actionable).count()
    }
}

fn baseline_hours() -> i64 {
    let raw = std::env::var("CIPP_DEFENDER_BASELINE_HOURS")
        .or_else(|_| std::env::var("CIPP_DEFENDER_BUNDLE_HOURS"))
        .unwrap_or_else(|_| DEFAULT_BASELINE_HOURS.to_string());
    crate::pyint::parse_int(&raw).map_or(DEFAULT_BASELINE_HOURS, |v| {
        v.clamp(1, MAX_BASELINE_HOURS as i128) as i64
    })
}

pub fn is_incident_payload(data: &Json) -> bool {
    let command = match get(data, "TaskInfo") {
        Some(t @ Json::Object(_)) => get(t, "Command").map_or(String::new(), py_str),
        _ => String::new(),
    };
    let n = casefold(&command);
    n.contains("defender")
        && n.contains("incident")
        && matches!(get(data, "Results"), Some(Json::Array(_)))
}

fn task_info(data: &Json) -> Json {
    match get(data, "TaskInfo") {
        Some(t @ Json::Object(_)) => t.clone(),
        _ => json!({}),
    }
}

fn first_result(data: &Json) -> Json {
    match get(data, "Results") {
        Some(Json::Array(a)) => a
            .iter()
            .find(|i| i.is_object())
            .cloned()
            .unwrap_or(json!({})),
        _ => json!({}),
    }
}

fn tenant_key(data: &Json) -> String {
    let ti = task_info(data);
    let fr = first_result(data);
    let cands = [
        get(data, "TenantId"),
        get(data, "tenantId"),
        get(&ti, "TenantId"),
        get(&ti, "tenantId"),
        get(data, "Tenant"),
        get(data, "tenant"),
        get(&ti, "Tenant"),
        get(&ti, "tenant"),
        get(&fr, "TenantId"),
        get(&fr, "Tenant"),
    ];
    let v = cands
        .iter()
        .flatten()
        .filter(|c| !c.is_null())
        .map(|c| strip(&py_str(c)).to_string())
        .find(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into());
    casefold(&v).chars().take(255).collect()
}

fn field_value(item: &Json, fields: &[&str]) -> Option<String> {
    fields
        .iter()
        .filter_map(|f| get(item, f))
        .filter(|v| !v.is_null())
        .map(|v| strip(&py_str(v)).to_string())
        .find(|s| !s.is_empty())
}

/// `re.search(r"/incident2?/([^/?#]+)", url, re.IGNORECASE).group(1)`: leftmost match; under
/// IGNORECASE `i` also matches `İ` and `ı` (no other letter of the pattern has a non-ASCII fold).
fn incident_url_id(url: &str) -> Option<String> {
    let cs: Vec<char> = url.chars().collect();
    let ci = |c: char, lit: char| {
        c.eq_ignore_ascii_case(&lit) || (lit == 'i' && matches!(c, '\u{130}' | '\u{131}'))
    };
    for start in 0..cs.len() {
        if cs[start] != '/' {
            continue;
        }
        let word = "incident";
        let hit = word
            .chars()
            .enumerate()
            .all(|(k, l)| cs.get(start + 1 + k).is_some_and(|&c| ci(c, l)));
        if !hit {
            continue;
        }
        let mut j = start + 1 + word.len();
        if cs.get(j) == Some(&'2') && cs.get(j + 1) == Some(&'/') {
            j += 1;
        }
        if cs.get(j) != Some(&'/') {
            continue;
        }
        let id: String = cs[j + 1..]
            .iter()
            .take_while(|c| !matches!(c, '/' | '?' | '#'))
            .collect();
        if !id.is_empty() {
            return Some(id);
        }
    }
    None
}

fn incident_key(item: &Json) -> String {
    if let Some(id) = field_value(item, &INCIDENT_ID_FIELDS) {
        return format!("id:{id}").chars().take(255).collect();
    }
    for f in ["IncidentUrl", "incidentUrl", "Incident URL"] {
        if let Some(url) = get(item, f).filter(|u| truthy(u))
            && let Some(id) = incident_url_id(&py_str(url))
        {
            return format!("url:{id}").chars().take(255).collect();
        }
    }
    let name = ["IncidentName", "Title"]
        .iter()
        .filter_map(|k| get(item, k))
        .find(|v| truthy(v))
        .cloned()
        .unwrap_or_else(|| get(item, "Name").cloned().unwrap_or(Json::Null));
    let created = field_value(item, &CREATED_FIELDS).map_or(Json::Null, Json::String);
    let fallback = json!({"created": created, "name": name});
    let text = crate::pyjson::dumps(
        &fallback,
        crate::pyjson::Opts {
            sort_keys: true,
            ..crate::pyjson::DUMPS
        },
    );
    format!("hash:{}", hex::encode(Sha256::digest(text.as_bytes())))
}

fn display_id(key: &str) -> String {
    let (kind, value) = key.split_once(':').unwrap_or((key, ""));
    if kind == "hash" {
        return value.chars().take(12).collect();
    }
    if value.is_empty() {
        key.chars().take(24).collect()
    } else {
        value.to_string()
    }
}

fn collect_alert_ids(v: &Json, out: &mut IndexSet<String>) {
    match v {
        Json::Object(m) => {
            if let Some(id) = field_value(v, &ALERT_ID_FIELDS) {
                out.insert(id);
            }
            for n in m.values() {
                if n.is_object() || n.is_array() {
                    collect_alert_ids(n, out);
                }
            }
        }
        Json::Array(a) => a.iter().for_each(|n| collect_alert_ids(n, out)),
        _ => {}
    }
}

fn sorted_dumps(v: &Json) -> String {
    crate::pyjson::dumps(
        v,
        crate::pyjson::Opts {
            sort_keys: true,
            ..crate::pyjson::DUMPS
        },
    )
}

fn canonicalize(v: &Json) -> Json {
    match v {
        Json::Object(m) => {
            let mut keys: Vec<&String> = m.keys().collect();
            keys.sort();
            Json::Object(
                keys.into_iter()
                    .map(|k| (k.clone(), canonicalize(&m[k])))
                    .collect::<Map<_, _>>(),
            )
        }
        Json::Array(a) => {
            let mut n: Vec<Json> = a.iter().map(canonicalize).collect();
            n.sort_by_key(sorted_dumps);
            Json::Array(n)
        }
        other => other.clone(),
    }
}

fn payload_hash(items: &[Json]) -> String {
    let o = crate::pyjson::Opts {
        sort_keys: true,
        ensure_ascii: false,
        item_sep: ",",
        key_sep: ":",
        indent: None,
    };
    let mut c: Vec<String> = items
        .iter()
        .map(|i| crate::pyjson::dumps(&canonicalize(i), o))
        .collect();
    c.sort();
    hex::encode(Sha256::digest(c.join("\n").as_bytes()))
}

/// `datetime.fromisoformat` for the ISO forms CIPP sends; naive values count as UTC.
pub fn parse_created(raw: &str) -> Option<DateTime<Utc>> {
    let mut s = strip(raw).replace('Z', "+00:00");
    // Trim fraction digits beyond six before an offset.
    if let Some(dot) = s.find('.') {
        let digits = s[dot + 1..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .count();
        let rest = &s[dot + 1 + digits..];
        if digits > 6
            && rest.len() == 6
            && (rest.starts_with('+') || rest.starts_with('-'))
            && rest.as_bytes()[3] == b':'
        {
            s = format!("{}{}", &s[..dot + 7], rest);
        }
    }
    let t = s.replacen(' ', "T", 1);
    for f in [
        "%Y-%m-%dT%H:%M:%S%.f%:z",
        "%Y-%m-%dT%H:%M%:z",
        "%Y-%m-%dT%H%:z",
    ] {
        if let Ok(d) = DateTime::parse_from_str(&t, f) {
            return Some(d.with_timezone(&Utc));
        }
    }
    for f in ["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%dT%H:%M", "%Y-%m-%dT%H"] {
        if let Ok(d) = NaiveDateTime::parse_from_str(&t, f) {
            return Some(d.and_utc());
        }
    }
    NaiveDate::parse_from_str(&t, "%Y-%m-%d")
        .ok()
        .map(|d| d.and_hms_opt(0, 0, 0).expect("midnight").and_utc())
}

/// `prepare_defender_incident_delta(config_id, data)`.
pub async fn prepare(
    db: &sqlx::PgPool,
    config_id: &str,
    data: &Json,
) -> anyhow::Result<Option<Delta>> {
    if !is_incident_payload(data) {
        return Ok(None);
    }
    let now = Utc::now();
    let tenant = tenant_key(data);
    let raw: Vec<Json> = match get(data, "Results") {
        Some(Json::Array(a)) => a.iter().filter(|i| i.is_object()).cloned().collect(),
        _ => vec![],
    };
    let mut grouped: Vec<(String, Vec<Json>)> = Vec::new();
    for item in raw {
        let k = incident_key(&item);
        match grouped.iter_mut().find(|(g, _)| *g == k) {
            Some((_, v)) => v.push(item),
            None => grouped.push((k, vec![item])),
        }
    }
    let initial: Option<String> = sqlx::query_scalar("SELECT id FROM cipp_defender_incident_state WHERE config_id = $1 AND tenant_key = $2 LIMIT 1").bind(config_id).bind(&tenant).fetch_optional(db).await?;
    let keys: Vec<String> = grouped.iter().map(|(k, _)| k.clone()).collect();
    let existing = if keys.is_empty() {
        vec![]
    } else {
        crate::db::all(db, sqlx::query("SELECT * FROM cipp_defender_incident_state WHERE config_id = $1 AND tenant_key = $2 AND incident_key = ANY($3)").bind(config_id).bind(&tenant).bind(&keys)).await?
    };
    let cutoff = now - Duration::hours(baseline_hours());
    let mut incidents = Vec::new();
    for (key, items) in grouped {
        let hash = payload_hash(&items);
        let ex = existing.iter().find(|r| r.s("incident_key") == Some(&key));
        // Sets: one incident can carry as many ids as fit into a request.
        let mut current = IndexSet::new();
        for i in &items {
            collect_alert_ids(i, &mut current);
        }
        let previous: IndexSet<String> = ex
            .and_then(|r| crate::pyjson::loads(r.s("seen_alert_ids").unwrap_or("[]")).ok())
            .and_then(|v| v.as_array().cloned())
            .map(|a| a.iter().map(py_str).collect())
            .unwrap_or_default();
        let legacy = ex.is_some_and(|r| r.get("bundle_key").truthy());
        let new_ids: Vec<String> = current
            .iter()
            .filter(|c| !previous.contains(*c))
            .cloned()
            .collect();
        let changed = ex.is_none()
            || legacy
            || ex.and_then(|r| r.s("payload_hash")) != Some(hash.as_str())
            || !new_ids.is_empty();
        let created: Vec<DateTime<Utc>> = items
            .iter()
            .filter_map(|i| field_value(i, &CREATED_FIELDS))
            .filter_map(|s| parse_created(&s))
            .collect();
        let historical =
            initial.is_none() && ex.is_none() && created.iter().max().is_some_and(|m| *m < cutoff);
        let mut incident_data = data.as_object().cloned().unwrap_or_default();
        incident_data.insert("Results".into(), Json::Array(items));
        let mut all: Vec<String> = previous.iter().chain(current.iter()).cloned().collect();
        all.sort();
        all.dedup();
        let mut new_sorted = new_ids;
        new_sorted.sort();
        new_sorted.dedup();
        incidents.push(Incident {
            display_id: display_id(&key),
            incident_key: key,
            data: Json::Object(incident_data),
            payload_hash: hash,
            alert_ids: all,
            new_alert_ids: new_sorted,
            actionable: changed && !historical,
            ticket_id: if legacy || ex.is_none() {
                None
            } else {
                ex.and_then(|r| r.i("ticket_id"))
            },
        });
    }
    Ok(Some(Delta {
        tenant_key: tenant,
        incidents,
    }))
}

/// `persist_defender_incident(...)`: staged in the session, written by its next commit.
pub async fn persist(
    s: &mut Session,
    config_id: &str,
    tenant_key: &str,
    inc: &Incident,
    ticket_id: Option<i64>,
) -> anyhow::Result<()> {
    let now = orm::now();
    let seen = crate::pyjson::dumps(&json!(inc.alert_ids), crate::pyjson::DUMPS);
    let q = sqlx::query("SELECT * FROM cipp_defender_incident_state WHERE config_id = $1 AND tenant_key = $2 AND incident_key = $3")
        .bind(config_id.to_string())
        .bind(tenant_key.to_string())
        .bind(inc.incident_key.clone());
    let h = match s.load("cipp_defender_incident_state", q).await? {
        Some(h) => {
            s.set(h, "last_seen_at", now.clone());
            h
        }
        None => s.add(
            "cipp_defender_incident_state",
            vec![
                ("id", orm::s(&crate::models::new_id())),
                ("config_id", orm::s(config_id)),
                ("tenant_key", orm::s(tenant_key)),
                ("incident_key", orm::s(&inc.incident_key)),
                ("payload_hash", orm::s(&inc.payload_hash)),
                ("seen_alert_ids", orm::s(&seen)),
                ("ticket_id", Cell::Null),
                ("bundle_key", Cell::Null),
                ("first_seen_at", now.clone()),
                ("last_seen_at", now.clone()),
                ("last_changed_at", now.clone()),
            ],
        ),
    };
    if inc.actionable {
        s.set(h, "payload_hash", orm::s(&inc.payload_hash));
        s.set(h, "seen_alert_ids", orm::s(&seen));
        s.set(h, "ticket_id", orm::opt_i(ticket_id));
        s.set(h, "bundle_key", Cell::Null);
        s.set(h, "last_changed_at", now);
    }
    Ok(())
}

/// `defender_incident_summary(tenant_key, incident)`.
pub fn summary(tenant_key: &str, inc: &Incident) -> String {
    let limit = 99usize;
    let fr = first_result(&inc.data);
    let ti = task_info(&inc.data);
    let tk = json!(tenant_key);
    let cands = [
        get(&inc.data, "Tenant"),
        get(&inc.data, "tenant"),
        get(&inc.data, "TenantName"),
        get(&ti, "Tenant"),
        get(&ti, "tenant"),
        get(&ti, "TenantName"),
        get(&fr, "Tenant"),
        get(&fr, "TenantName"),
        Some(&tk),
    ];
    let tenant = cands
        .iter()
        .flatten()
        .filter(|c| truthy(c) && !strip(&py_str(c)).is_empty())
        .map(|c| strip(&split_ws(&py_str(c)).join(" ")).to_string())
        .next()
        .unwrap_or_else(|| "unknown".into());
    let prefix = "CIPP Defender: ";
    let suffix = format!(" #{}", inc.display_id.chars().take(24).collect::<String>());
    let tenant_limit =
        30usize.min(limit.saturating_sub(prefix.chars().count() + suffix.chars().count()));
    let t: String = tenant.chars().take(tenant_limit).collect();
    format!("{prefix}{}{suffix}", t.trim_end_matches(isspace))
        .chars()
        .take(limit)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn incident_url_like_python_re() {
        let id = |s: &str| incident_url_id(s);
        assert_eq!(id("https://x/Incident2/abc?x"), Some("abc".into()));
        assert_eq!(id("https://x/INCIDENT/42#t"), Some("42".into()));
        // Leftmost match wins, whichever spelling.
        assert_eq!(id("/incident/a/incident2/b"), Some("a".into()));
        // Empty id at one place: the search goes on.
        assert_eq!(id("/incident//incident2/z"), Some("z".into()));
        assert_eq!(id("/incident2x/q"), None);
        // Lowercasing changes the length here (U+0130 -> 2 chars); used to slice off a boundary.
        assert_eq!(id("\u{130}\u{130}/\u{130}ncident/7"), Some("7".into()));
        assert_eq!(id("/\u{131}NCIDENT/8"), Some("8".into()));
    }

    #[test]
    fn keys_and_hashes() {
        assert_eq!(incident_key(&json!({"IncidentId": 42})), "id:42");
        assert_eq!(
            incident_key(
                &json!({"IncidentUrl": "https://security.microsoft.com/incident2/123/overview?x=1"})
            ),
            "url:123"
        );
        assert_eq!(display_id("hash:0123456789abcdef"), "0123456789ab");
        assert!(parse_created("2026-11-30T10:00:00.1234567Z").is_some());
        let inc = Incident {
            incident_key: "id:42".into(),
            display_id: "42".into(),
            data: json!({"Tenant": "Contoso  Ltd"}),
            payload_hash: String::new(),
            alert_ids: vec![],
            new_alert_ids: vec![],
            actionable: true,
            ticket_id: None,
        };
        assert_eq!(summary("x", &inc), "CIPP Defender: Contoso Ltd #42");
    }
}
