//! services/routing.py: JSONPath mapping, regex routing rules and the trigger decision.
//! User regexes run on PCRE2 (ADR-005) with the original guards; PCRE2's match limit stands in
//! for the 50 ms timeout, and a compile error or an exhausted limit is "no match".

use serde_json::{Map, Value as Json, json};

use super::{py_split_ws, py_strip, resolve_monitor_name};
use crate::jsonpath::{self, py_str, truthy};

const OVERRIDABLE_FIELDS: [&str; 18] = [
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

/// `routing_regex_matches(pattern, value)`: case-insensitive search with resource bounds.
pub fn regex_matches(pattern: &str, value: &str) -> bool {
    crate::routing::routing_regex_matches(pattern, value)
}

fn json_object(raw: Option<&str>) -> Map<String, Json> {
    match raw.filter(|r| !r.is_empty()).map(crate::pyjson::loads) {
        Some(Ok(Json::Object(m))) => m,
        _ => Map::new(),
    }
}

fn json_list(raw: Option<&str>) -> Vec<Map<String, Json>> {
    match raw.filter(|r| !r.is_empty()).map(crate::pyjson::loads) {
        Some(Ok(Json::Array(a))) => a
            .into_iter()
            .filter_map(|v| {
                if let Json::Object(m) = v {
                    Some(m)
                } else {
                    None
                }
            })
            .collect(),
        _ => Vec::new(),
    }
}

/// `apply_mapping(data, raw_mapping)`.
pub fn apply_mapping(data: &Json, raw: Option<&str>) -> Map<String, Json> {
    let mapping = json_object(raw);
    let mut mapped = Map::new();
    for field in OVERRIDABLE_FIELDS {
        let Some(Json::String(expr)) = mapping.get(field) else {
            continue;
        };
        if !expr.contains(' ') {
            if let Some(v) = jsonpath::resolve(data, expr).filter(|v| !v.is_null()) {
                mapped.insert(field.into(), json!(py_str(v)));
            }
            continue;
        }
        let tokens = py_split_ws(expr);
        if tokens.len() > MAX_MAPPING_EXPRESSION_TOKENS {
            continue;
        }
        let resolved: Vec<(String, bool)> = tokens
            .iter()
            .map(|t| {
                if t.starts_with('$') {
                    (
                        jsonpath::resolve(data, t)
                            .filter(|v| !v.is_null())
                            .map_or(String::new(), |v| py_strip(&py_str(v))),
                        true,
                    )
                } else {
                    (t.to_string(), false)
                }
            })
            .collect();
        let total = resolved
            .iter()
            .filter(|(v, var)| *var && !v.is_empty())
            .count();
        if total == 0 {
            continue;
        }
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
            mapped.insert(field.into(), json!(parts.join(" ")));
        }
    }
    mapped
}

/// `apply_rules(data, raw_rules)`: (overrides, matched rules).
pub fn apply_rules(data: &Json, raw: Option<&str>) -> (Map<String, Json>, Vec<Json>) {
    let mut overrides = Map::new();
    let mut matches = Vec::new();
    for rule in json_list(raw) {
        let (Some(Json::String(path)), Some(Json::String(pattern))) =
            (rule.get("path"), rule.get("regex"))
        else {
            continue;
        };
        let value = jsonpath::resolve_str(data, path);
        if !regex_matches(pattern, &value) {
            continue;
        }
        let rule_overrides = match rule.get("overrides") {
            Some(Json::Object(m)) => m.clone(),
            _ => Map::new(),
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

/// The endpoint settings routing reads (`config.to_dict()` keys).
#[derive(Default, Clone)]
pub struct RoutingConfig {
    pub json_mapping: Option<String>,
    pub routing_rules: Option<String>,
    pub trigger_field: Option<String>,
    pub open_value: Option<String>,
    pub close_value: Option<String>,
    pub ticket_prefix: String,
}

pub struct Decision {
    pub alert_type: &'static str,
    pub action: &'static str,
    pub summary: String,
    pub values: Map<String, Json>,
    pub matched_rules: Vec<Json>,
    pub steps: Vec<Json>,
}

fn csv_set(raw: Option<&str>, default: &str) -> Vec<String> {
    let s = raw.filter(|s| !s.is_empty()).unwrap_or(default);
    s.split(',')
        .map(py_strip)
        .filter(|p| !p.is_empty())
        .collect()
}

/// `evaluate_routing(data, config)`.
pub fn evaluate(data: &Json, config: &RoutingConfig) -> Decision {
    let mapped = apply_mapping(data, config.json_mapping.as_deref());
    let (overrides, matches) = apply_rules(data, config.routing_rules.as_deref());
    let mut values = mapped.clone();
    for (k, v) in overrides {
        values.insert(k, v);
    }
    let trigger_field = config
        .trigger_field
        .clone()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "heartbeat.status".into());
    let actual = jsonpath::resolve_str(data, &trigger_field);
    let opens = csv_set(config.open_value.as_deref(), "0");
    let closes = csv_set(config.close_value.as_deref(), "1");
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
    let prefix = py_strip(if config.ticket_prefix.is_empty() {
        "Alert:"
    } else {
        &config.ticket_prefix
    });
    let subject = values
        .get("summary")
        .filter(|v| truthy(v))
        .map_or_else(|| resolve_monitor_name(data), py_str);
    let summary = py_strip(&format!("{prefix} {subject}"));
    let steps = vec![
        json!({"step": "JSONPath Mapping", "resolved": mapped}),
        json!({"step": "Routing Rules", "matched": matches}),
        json!({"step": "Trigger Evaluation", "trigger_field": trigger_field, "actual_value": actual, "alert_type": alert_type}),
    ];
    Decision {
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
    fn mapping_templates_and_rules() {
        let d = json!({"a": {"b": "x"}, "n": null, "m": "db-prod"});
        let m = apply_mapping(
            &d,
            Some(
                r#"{"summary": "Host $.a.b down $.missing", "description": "lit only", "item": "$.n", "priority": "$.a"}"#,
            ),
        );
        assert_eq!(m.get("summary"), Some(&json!("Host x down")));
        assert_eq!(m.get("priority"), Some(&json!("{'b': 'x'}")));
        assert!(!m.contains_key("description") && !m.contains_key("item"));
        assert!(regex_matches("^DB-(?=prod)", "db-prod"));
        assert!(regex_matches("(?<=db)-", "db-prod"));
        assert!(!regex_matches("(", "x"));
        let (o, hits) = apply_rules(
            &d,
            Some(
                r#"[{"path": "$.m", "regex": "prod", "overrides": {"priority": 1}, "stop_processing": 1}, {"path": "$.m", "regex": "db"}]"#,
            ),
        );
        assert_eq!(o.get("priority"), Some(&json!(1)));
        assert_eq!(hits.len(), 1);
    }
}
