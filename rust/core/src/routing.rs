//! Pure, resource-bounded mapping and routing decisions (services/routing.py), plus
//! `resolve_monitor_name` from utils.py. The one implementation behind forwarding, the worker,
//! the endpoint test/diagnostics views and the cutover regex check. Routing regexes run on
//! PCRE2 (ADR-005); PCRE2's match limit stands in for the 50 ms timeout.

use serde_json::{Map, Value as Json, json};

use crate::jsonpath;
use crate::pyjson::{py_str, truthy};
use crate::pystr::{split_ws, strip};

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

/// `resolve_monitor_name(data)` (utils.py).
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
    match cached_regex(pattern) {
        Some(re) => re.is_match(value.as_bytes()).unwrap_or(false),
        None => false,
    }
}

/// PCRE2's match and depth limits (ADR-005), standing in for the `regex` module's 50 ms
/// timeout. The crate has no builder option for them, so they go in as pattern start items,
/// after the pattern's own ones (the last setting wins, so a stored `(*LIMIT_MATCH=...)` cannot
/// raise them). Calibrated so `(a+)+$` on 100 000 characters gives up after ~15 ms (measured:
/// 14 ms, 18 ms with a stored limit), well inside the 50 ms timeout (`catastrophic_pattern_gives_up`).
const MATCH_LIMIT: u32 = 3_000_000;
const DEPTH_LIMIT: u32 = 10_000;
const CACHE_SIZE: usize = 64;

type Cached = std::sync::Arc<pcre2::bytes::Regex>;

/// Compiled routing regexes, most recently used first (`None`: does not compile).
static CACHE: std::sync::Mutex<Vec<(String, Option<Cached>)>> = std::sync::Mutex::new(Vec::new());

/// Our limits right after the pattern's leading `(*NAME)` / `(*NAME=digits)` start items.
fn with_limits(p: &str) -> String {
    let mut head = 0;
    while let Some(rest) = p[head..].strip_prefix("(*") {
        let len = rest
            .find(')')
            .filter(|&n| {
                let item = &rest[..n];
                // Backtracking verbs are pattern items, not start options.
                let verb = ["ACCEPT", "FAIL", "F", "COMMIT", "PRUNE", "SKIP", "THEN"];
                !verb.contains(&item)
                    && item
                        .bytes()
                        .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b"_=".contains(&b))
            })
            .map(|n| n + 3);
        match len {
            Some(n) => head += n,
            None => break,
        }
    }
    format!(
        "{}(*LIMIT_MATCH={MATCH_LIMIT})(*LIMIT_DEPTH={DEPTH_LIMIT}){}",
        &p[..head],
        &p[head..]
    )
}

fn cached_regex(pattern: &str) -> Option<Cached> {
    let mut cache = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(i) = cache.iter().position(|(p, _)| p == pattern) {
        let hit = cache.remove(i);
        let re = hit.1.clone();
        cache.insert(0, hit);
        return re;
    }
    let re = pcre2::bytes::RegexBuilder::new()
        .caseless(true)
        .utf(true)
        .ucp(true)
        .jit_if_available(true)
        .build(&with_limits(&pcre_pattern(pattern)))
        .ok()
        .map(std::sync::Arc::new);
    cache.truncate(CACHE_SIZE - 1);
    cache.insert(0, (pattern.to_string(), re.clone()));
    re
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

/// `apply_mapping(data, raw_mapping)`: field -> string, in `_OVERRIDABLE_FIELDS` order.
pub fn apply_mapping(data: &Json, raw_mapping: Option<&str>) -> Map<String, Json> {
    let mapping = json_object(raw_mapping);
    let mut mapped = Map::new();
    for field in OVERRIDABLE_FIELDS {
        let Some(Json::String(expression)) = mapping.get(*field) else {
            continue;
        };
        if !expression.contains(' ') {
            if let Some(v) = jsonpath::resolve(data, expression).filter(|v| !v.is_null()) {
                mapped.insert(field.to_string(), json!(py_str(v)));
            }
            continue;
        }
        // `_TOKEN_RE.findall` for `(\$\S+|[^\s]+)`: both alternatives are runs of non-whitespace.
        let tokens = split_ws(expression);
        if tokens.len() > MAX_MAPPING_EXPRESSION_TOKENS {
            continue;
        }
        let resolved: Vec<(String, bool)> = tokens
            .iter()
            .map(|t| {
                if t.starts_with('$') {
                    let v = jsonpath::resolve(data, t).filter(|v| !v.is_null());
                    (
                        v.map_or(String::new(), |v| strip(&py_str(v)).to_string()),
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
            mapped.insert(field.to_string(), json!(parts.join(" ")));
        }
    }
    mapped
}

const MAX_RULES: usize = 200;
pub const TOO_MANY_RULES: &str = "An endpoint can have at most 200 routing rules.";

/// Every rule costs a regex compilation and a match. Checked where rules are entered, not where they
/// are applied: skipping rules of a stored endpoint would route its alerts wrongly.
pub fn too_many_rules(raw_rules: Option<&str>) -> bool {
    json_list(raw_rules).len() > MAX_RULES
}

/// `apply_rules(data, raw_rules)`: (overrides, matched rules).
pub fn apply_rules(data: &Json, raw_rules: Option<&str>) -> (Map<String, Json>, Vec<Json>) {
    let mut overrides = Map::new();
    let mut matches = Vec::new();
    for rule in json_list(raw_rules) {
        let (Some(Json::String(path)), Some(Json::String(pattern))) =
            (rule.get("path"), rule.get("regex"))
        else {
            continue;
        };
        let value = jsonpath::resolve_str(data, path);
        if !routing_regex_matches(pattern, &value) {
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
    pub values: Map<String, Json>,
    pub matched_rules: Vec<Json>,
    pub steps: Vec<Json>,
}

/// `str(x or default)`.
fn or_default<'a>(v: &'a Option<String>, default: &'a str) -> &'a str {
    v.as_deref().filter(|s| !s.is_empty()).unwrap_or(default)
}

/// `{part.strip() for part in raw.split(",") if part.strip()}`.
fn csv_set(raw: &str) -> Vec<&str> {
    raw.split(',')
        .map(strip)
        .filter(|p| !p.is_empty())
        .collect()
}

/// `evaluate_routing(data, config)`.
pub fn evaluate_routing(data: &Json, config: &RoutingConfig) -> RoutingDecision {
    let mapped = apply_mapping(data, config.json_mapping.as_deref());
    let (overrides, matches) = apply_rules(data, config.routing_rules.as_deref());
    let mut values = mapped.clone();
    for (k, v) in overrides {
        values.insert(k, v);
    }
    let trigger_field = or_default(&config.trigger_field, "heartbeat.status").to_string();
    let actual = jsonpath::resolve_str(data, &trigger_field);
    let opens = csv_set(or_default(&config.open_value, "0"));
    let closes = csv_set(or_default(&config.close_value, "1"));
    let alert_type = if opens.contains(&actual.as_str()) {
        "DOWN"
    } else if closes.contains(&actual.as_str()) {
        "UP"
    } else {
        "GENERIC"
    };
    let action = match alert_type {
        "DOWN" => "create_ticket",
        "UP" => "close_ticket",
        _ => "add_note_or_skip",
    };
    let prefix = strip(or_default(&config.ticket_prefix, "Alert:"));
    let subject = match values.get("summary").filter(|v| truthy(v)) {
        Some(v) => py_str(v),
        None => resolve_monitor_name(data),
    };
    let summary = strip(&format!("{prefix} {subject}")).to_string();
    let steps = vec![
        json!({"step": "JSONPath Mapping", "resolved": mapped}),
        json!({"step": "Routing Rules", "matched": matches}),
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
    fn regex_like_python() {
        assert!(routing_regex_matches("^db-(?=prod)", "DB-production"));
        assert!(routing_regex_matches("^DB-(?=prod)", "db-prod"));
        assert!(!routing_regex_matches("^db-(?=prod)", "db-test"));
        assert!(routing_regex_matches("(?<=db)-", "db-prod"));
        assert!(!routing_regex_matches("(", "x"));
        assert!(routing_regex_matches("a\\Z", "a"));
        // Cached compile errors stay no match.
        assert!(!routing_regex_matches("(", "("));
    }

    #[test]
    fn catastrophic_pattern_gives_up() {
        use std::time::{Duration, Instant};
        let value = format!("{}b", "a".repeat(99_999));
        for pattern in ["(a+)+$", "(*LIMIT_MATCH=4000000000)(a+)+$", "(?:a|a)*$"] {
            let start = Instant::now();
            assert!(!routing_regex_matches(pattern, &value), "{pattern}");
            let took = start.elapsed();
            eprintln!("{pattern}: {took:?}");
            // The old limit ordering let a stored (*LIMIT_MATCH=...) raise it to the library default (~360 ms).
            assert!(took < Duration::from_millis(150), "{pattern}: {took:?}");
        }
        assert_eq!(
            with_limits("(*UCP)(*LIMIT_MATCH=9)(*SKIP)a"),
            "(*UCP)(*LIMIT_MATCH=9)(*LIMIT_MATCH=3000000)(*LIMIT_DEPTH=10000)(*SKIP)a"
        );
        assert!(routing_regex_matches("(*SKIP)a", "A"));
        // Ordinary patterns over long values still match.
        let text = format!(
            "{}error: disk full{}",
            "x".repeat(60_000),
            "y".repeat(39_000)
        );
        for _ in 0..2 {
            assert!(routing_regex_matches(".*ERROR:.*full", &text));
            assert!(routing_regex_matches("^x+error", &text));
        }
        assert!(!routing_regex_matches("a\\Z", "a\n"));
    }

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
        let (o, hits) = apply_rules(
            &d,
            Some(
                r#"[{"path": "$.m", "regex": "prod", "overrides": {"priority": 1}, "stop_processing": 1}, {"path": "$.m", "regex": "db"}]"#,
            ),
        );
        assert_eq!(o.get("priority"), Some(&json!(1)));
        assert_eq!(hits.len(), 1);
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
