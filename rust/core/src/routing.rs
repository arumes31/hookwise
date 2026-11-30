//! Pure, resource-bounded mapping and routing decisions (services/routing.py), plus the
//! utils.py helpers it needs (`resolve_monitor_name`, Python `str()` of JSON values).
//! Routing regexes run on PCRE2 (ADR-005).

use indexmap::IndexMap;
use serde_json::{Value as Json, json};

use crate::jsonpath;

const OVERRIDABLE_FIELDS: &[&str] = &[
    "summary",
    "description",
    "customer_id",
    "ticket_type",
    "subtype",
    "item",
    "priority",
    "board",
    "status",
    "severity",
    "impact",
    "configuration_id",
    "configuration_device_id",
    "configuration_serial",
    "configuration_mac",
    "configuration_tag",
    "configuration_ip",
    "configuration_name",
];
pub const MAX_MAPPING_EXPRESSION_TOKENS: usize = 256;

/// Python `repr()` of a value `json.loads` produced.
pub fn py_repr(v: &Json) -> String {
    match v {
        Json::String(s) => crate::pyrepr::repr_str(s),
        Json::Array(a) => format!("[{}]", a.iter().map(py_repr).collect::<Vec<_>>().join(", ")),
        Json::Object(m) => format!(
            "{{{}}}",
            m.iter()
                .map(|(k, v)| format!("{}: {}", crate::pyrepr::repr_str(k), py_repr(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
        other => py_str(other),
    }
}

/// Python `str()` of a value `json.loads` produced.
pub fn py_str(v: &Json) -> String {
    match v {
        Json::Null => "None".into(),
        Json::Bool(true) => "True".into(),
        Json::Bool(false) => "False".into(),
        Json::Number(n) => {
            let text = crate::pyjson::number(n);
            match text.as_str() {
                "Infinity" => "inf".into(),
                "-Infinity" => "-inf".into(),
                "NaN" => "nan".into(),
                _ => text,
            }
        }
        Json::String(s) => s.clone(),
        other => py_repr(other),
    }
}

/// Python truthiness of a JSON value.
pub fn truthy(v: &Json) -> bool {
    match v {
        Json::Number(n) => n.as_f64().is_some_and(|f| f != 0.0),
        other => crate::rbac::truthy(other),
    }
}

/// Python `str.strip()` (Unicode whitespace, including the \x1c-\x1f separators).
pub fn py_strip(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
}

/// `resolve_monitor_name(data)`.
pub fn resolve_monitor_name(data: &Json) -> String {
    match data.get("monitor") {
        Some(Json::Object(m)) => {
            if let Some(name) = m.get("name").filter(|n| truthy(n)) {
                return py_str(name);
            }
        }
        Some(Json::String(s)) if !s.is_empty() => return s.clone(),
        _ => {}
    }
    match data.get("title") {
        Some(t) => py_str(t),
        None => data
            .get("name")
            .map_or_else(|| "Unknown Source".into(), py_str),
    }
}

/// Python's `\Z` is PCRE2's `\z`; everything else in the supported syntax means the same.
fn pcre_pattern(p: &str) -> String {
    let mut out = String::with_capacity(p.len());
    let mut chars = p.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('Z') => out.push_str("\\z"),
                Some(n) => {
                    out.push('\\');
                    out.push(n);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Whether a stored pattern compiles under PCRE2 the way routing compiles it (cutover check, ADR-005).
pub fn regex_compile_error(pattern: &str) -> Option<String> {
    pcre2::bytes::RegexBuilder::new()
        .caseless(true)
        .utf(true)
        .ucp(true)
        .build(&pcre_pattern(pattern))
        .err()
        .map(|e| e.to_string())
}

/// `routing_regex_matches`: IGNORECASE search with PCRE2's match limit standing in for the
/// 50 ms timeout (ADR-005); compile errors and limit hits are no match.
pub fn routing_regex_matches(pattern: &str, value: &str) -> bool {
    if pattern.chars().count() > 1_000 || value.chars().count() > 100_000 {
        return false;
    }
    let re = pcre2::bytes::RegexBuilder::new()
        .caseless(true)
        .utf(true)
        .ucp(true)
        .jit_if_available(true)
        .build(&pcre_pattern(pattern));
    match re {
        Ok(re) => re.is_match(value.as_bytes()).unwrap_or(false),
        Err(_) => false,
    }
}

fn json_object(raw: Option<&str>) -> serde_json::Map<String, Json> {
    match raw
        .filter(|r| !r.is_empty())
        .and_then(|r| crate::pyjson::loads(r).ok())
    {
        Some(Json::Object(m)) => m,
        _ => serde_json::Map::new(),
    }
}

fn json_list(raw: Option<&str>) -> Vec<serde_json::Map<String, Json>> {
    match raw
        .filter(|r| !r.is_empty())
        .and_then(|r| crate::pyjson::loads(r).ok())
    {
        Some(Json::Array(a)) => a
            .into_iter()
            .filter_map(|i| {
                if let Json::Object(m) = i {
                    Some(m)
                } else {
                    None
                }
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// `_TOKEN_RE.findall` for `(\$\S+|[^\s]+)`: both alternatives are runs of non-whitespace
/// (Python `\s`: Unicode whitespace plus \x1c-\x1f).
fn tokens(s: &str) -> Vec<&str> {
    s.split(|c: char| c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c))
        .filter(|t| !t.is_empty())
        .collect()
}

/// `apply_mapping(data, raw_mapping)`.
pub fn apply_mapping(data: &Json, raw_mapping: Option<&str>) -> IndexMap<String, String> {
    let mapping = json_object(raw_mapping);
    let mut mapped = IndexMap::new();
    for field in OVERRIDABLE_FIELDS {
        let Some(Json::String(expression)) = mapping.get(*field) else {
            continue;
        };
        if !expression.contains(' ') {
            if let Some(v) = jsonpath::resolve(data, expression).filter(|v| !v.is_null()) {
                mapped.insert(field.to_string(), py_str(v));
            }
            continue;
        }
        let tokens = tokens(expression);
        if tokens.len() > MAX_MAPPING_EXPRESSION_TOKENS {
            continue;
        }
        let resolved: Vec<(String, bool)> = tokens
            .iter()
            .map(|t| {
                if t.starts_with('$') {
                    let v = jsonpath::resolve(data, t).filter(|v| !v.is_null());
                    (
                        v.map_or(String::new(), |v| py_strip(&py_str(v)).to_string()),
                        true,
                    )
                } else {
                    (t.to_string(), false)
                }
            })
            .collect();
        if !resolved.iter().any(|(v, var)| *var && !v.is_empty()) {
            continue;
        }
        let total = resolved
            .iter()
            .filter(|(v, var)| *var && !v.is_empty())
            .count();
        let mut before = 0;
        let mut parts: Vec<&str> = Vec::new();
        for (v, var) in &resolved {
            if *var {
                if !v.is_empty() {
                    parts.push(v);
                    before += 1;
                }
                continue;
            }
            if before > 0 || total - before > 0 {
                parts.push(v);
            }
        }
        if !parts.is_empty() {
            mapped.insert(field.to_string(), parts.join(" "));
        }
    }
    mapped
}

/// `apply_rules(data, raw_rules)`: (overrides, matched rules).
pub fn apply_rules(
    data: &Json,
    raw_rules: Option<&str>,
) -> (serde_json::Map<String, Json>, Vec<Json>) {
    let mut overrides = serde_json::Map::new();
    let mut matches = Vec::new();
    for rule in json_list(raw_rules) {
        let (Some(Json::String(path)), Some(Json::String(pattern))) =
            (rule.get("path"), rule.get("regex"))
        else {
            continue;
        };
        let value = jsonpath::resolve(data, path).map_or_else(|| "None".to_string(), py_str);
        if !routing_regex_matches(pattern, &value) {
            continue;
        }
        let rule_overrides = match rule.get("overrides") {
            Some(Json::Object(m)) => m.clone(),
            _ => serde_json::Map::new(),
        };
        for (k, v) in &rule_overrides {
            overrides.insert(k.clone(), v.clone());
        }
        matches.push(json!({"path": path, "regex": pattern, "overrides": rule_overrides}));
        if rule.get("stop_processing").is_some_and(truthy) {
            break;
        }
    }
    (overrides, matches)
}

/// The webhook_config columns `evaluate_routing` reads from `config.to_dict()`.
#[derive(Debug, Clone, Default)]
pub struct RoutingConfig {
    pub json_mapping: Option<String>,
    pub routing_rules: Option<String>,
    pub trigger_field: Option<String>,
    pub open_value: Option<String>,
    pub close_value: Option<String>,
    pub ticket_prefix: Option<String>,
}

#[derive(Debug, Clone)]
pub struct RoutingDecision {
    pub alert_type: &'static str,
    pub action: &'static str,
    pub summary: String,
    pub values: serde_json::Map<String, Json>,
    pub matched_rules: Vec<Json>,
    pub steps: Vec<Json>,
}

fn non_empty(v: &Option<String>) -> Option<&str> {
    v.as_deref().filter(|s| !s.is_empty())
}

/// `evaluate_routing(data, config)`.
pub fn evaluate_routing(data: &Json, config: &RoutingConfig) -> RoutingDecision {
    let mapped = apply_mapping(data, config.json_mapping.as_deref());
    let (overrides, matches) = apply_rules(data, config.routing_rules.as_deref());
    let mut values: serde_json::Map<String, Json> = mapped
        .iter()
        .map(|(k, v)| (k.clone(), Json::String(v.clone())))
        .collect();
    for (k, v) in overrides {
        values.insert(k, v);
    }
    let trigger_field = non_empty(&config.trigger_field)
        .unwrap_or("heartbeat.status")
        .to_string();
    let actual = jsonpath::resolve(data, &trigger_field).map_or_else(|| "None".to_string(), py_str);
    let set = |raw: &str| -> Vec<String> {
        raw.split(',')
            .map(|p| py_strip(p).to_string())
            .filter(|p| !p.is_empty())
            .collect()
    };
    let opens = set(non_empty(&config.open_value).unwrap_or("0"));
    let closes = set(non_empty(&config.close_value).unwrap_or("1"));
    let alert_type = if opens.contains(&actual) {
        "DOWN"
    } else if closes.contains(&actual) {
        "UP"
    } else {
        "GENERIC"
    };
    let action = match alert_type {
        "DOWN" => "create_ticket",
        "UP" => "close_ticket",
        _ => "add_note_or_skip",
    };
    let prefix = py_strip(non_empty(&config.ticket_prefix).unwrap_or("Alert:")).to_string();
    let subject = match values.get("summary").filter(|v| truthy(v)) {
        Some(v) => py_str(v),
        None => resolve_monitor_name(data),
    };
    let summary = py_strip(&format!("{prefix} {subject}")).to_string();
    let resolved: serde_json::Map<String, Json> = mapped
        .into_iter()
        .map(|(k, v)| (k, Json::String(v)))
        .collect();
    let steps = vec![
        json!({"step": "JSONPath Mapping", "resolved": resolved}),
        json!({"step": "Routing Rules", "matched": matches.clone()}),
        json!({"step": "Trigger Evaluation", "trigger_field": trigger_field, "actual_value": actual, "alert_type": alert_type}),
    ];
    RoutingDecision {
        alert_type,
        action,
        summary,
        values,
        matched_rules: matches,
        steps,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_str_and_regex() {
        let v =
            crate::pyjson::loads(r#"{"a": [1, 1.50, true, null, "it's"], "b": 1E400}"#).unwrap();
        assert_eq!(py_str(&v["a"]), "[1, 1.5, True, None, \"it's\"]");
        assert_eq!(py_str(&v["b"]), "inf");
        assert_eq!(
            py_str(&v),
            "{'a': [1, 1.5, True, None, \"it's\"], 'b': inf}"
        );
        assert!(routing_regex_matches("^db-(?=prod)", "DB-production"));
        assert!(!routing_regex_matches("^db-(?=prod)", "db-test"));
        assert!(!routing_regex_matches("(", "x"));
        assert!(routing_regex_matches("a\\Z", "a"));
        assert!(!routing_regex_matches("a\\Z", "a\n"));
    }

    #[test]
    fn routing_decision() {
        let data =
            json!({"heartbeat": {"status": 0}, "monitor": {"name": "db-prod-1"}, "host": " h1 "});
        let cfg = RoutingConfig {
            json_mapping: Some(r#"{"summary": "Host $.host down $.missing", "customer_id": "$.monitor.name"}"#.into()),
            routing_rules: Some(r#"[{"path": "$.monitor.name", "regex": "^DB-", "overrides": {"drop": true}, "stop_processing": true}, {"path": "$.x", "regex": "None", "overrides": {"y": 1}}]"#.into()),
            ..Default::default()
        };
        let d = evaluate_routing(&data, &cfg);
        assert_eq!(d.alert_type, "DOWN");
        assert_eq!(d.values.get("summary"), Some(&json!("Host h1 down")));
        assert_eq!(d.values.get("customer_id"), Some(&json!("db-prod-1")));
        assert_eq!(d.values.get("drop"), Some(&json!(true)));
        assert!(d.values.get("y").is_none());
        assert_eq!(d.summary, "Alert: Host h1 down");
        assert_eq!(resolve_monitor_name(&json!({"title": 5})), "5");
        assert_eq!(
            resolve_monitor_name(&json!({"monitor": ""})),
            "Unknown Source"
        );
    }
}
