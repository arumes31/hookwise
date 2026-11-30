//! CIPP result formatting and the certificate-expiry exclude filter (utils.py).

use serde_json::{Map, Value as Json};

use super::{casefold, fnmatchcase, get, py_strip};
use crate::jsonpath::py_str;

pub const APP_CERTIFICATE_EXCLUDE_REDIS_KEY: &str = "hookwise_cipp_app_certificate_exclude_names";
const APP_CERTIFICATE_EXPIRY_COMMAND: &str = "Get-CIPPAlertAppCertificateExpiry";

const FIELD_LABELS: [(&str, &str); 31] = [
    ("Title", "Title"),
    ("Severity", "Severity"),
    ("Category", "Category"),
    ("ProductName", "Product"),
    ("DetectionSource", "Detection Source"),
    ("ServiceSource", "Service Source"),
    ("Classification", "Classification"),
    ("Determination", "Determination"),
    ("ThreatDisplayName", "Threat"),
    ("ThreatFamilyName", "Threat Family"),
    ("ActorDisplayName", "Threat Actor"),
    ("MitreTechniques", "MITRE Techniques"),
    ("AssignedTo", "Assigned To"),
    ("FirstActivityDateTime", "First Activity"),
    ("LastActivityDateTime", "Last Activity"),
    ("CreatedAt", "Created"),
    ("Description", "Description"),
    ("RecommendedActions", "Recommended Actions"),
    ("AlertId", "Alert ID"),
    ("IncidentId", "Incident ID"),
    ("AlertUrl", "Alert URL"),
    ("IncidentUrl", "Incident URL"),
    ("AppName", "Application Name"),
    ("DisplayName", "Application Name"),
    ("AppId", "Application ID"),
    ("SecretName", "Secret Name"),
    ("SecretID", "Secret ID"),
    ("Expires", "Expiration Date"),
    ("Type", "Application Type"),
    ("ServicePrincipalId", "Service Principal ID"),
    ("Tenant", "Tenant"),
];
const DEFENDER_SUMMARY_FIELDS: [&str; 13] = [
    "Title",
    "Severity",
    "Category",
    "ProductName",
    "DetectionSource",
    "ServiceSource",
    "Classification",
    "Determination",
    "ThreatDisplayName",
    "ThreatFamilyName",
    "ActorDisplayName",
    "MitreTechniques",
    "AssignedTo",
];
const DEFENDER_TIMESTAMP_FIELDS: [&str; 3] =
    ["FirstActivityDateTime", "LastActivityDateTime", "CreatedAt"];
const DEFENDER_REFERENCE_FIELDS: [&str; 4] = ["AlertId", "IncidentId", "AlertUrl", "IncidentUrl"];
const APPLICATION_FIELDS: [&str; 9] = [
    "AppName",
    "DisplayName",
    "AppId",
    "SecretName",
    "SecretID",
    "Type",
    "ServicePrincipalId",
    "Expires",
    "Tenant",
];

/// Python `str.splitlines()`.
pub fn splitlines(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\r' => {
                if chars.peek() == Some(&'\n') {
                    chars.next();
                }
                out.push(std::mem::take(&mut cur));
            }
            '\n' | '\x0b' | '\x0c' | '\x1c' | '\x1d' | '\x1e' | '\u{85}' | '\u{2028}'
            | '\u{2029}' => out.push(std::mem::take(&mut cur)),
            c => cur.push(c),
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// `parse_cipp_app_certificate_exclude_patterns(raw)`.
pub fn parse_exclude_patterns(raw: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for line in splitlines(raw) {
        let p = py_strip(&line);
        let n = casefold(&p);
        if !p.is_empty() && !seen.contains(&n) {
            out.push(p);
            seen.push(n);
        }
    }
    out
}

/// `filter_cipp_app_certificate_expiry_results(data, patterns)`: (data, excluded names).
pub fn filter_app_certificate_results(data: &Json, patterns: &[String]) -> (Json, Vec<String>) {
    let command = get(data, "TaskInfo")
        .filter(|t| t.is_object())
        .and_then(|t| get(t, "Command"));
    if command.and_then(Json::as_str) != Some(APP_CERTIFICATE_EXPIRY_COMMAND) {
        return (data.clone(), Vec::new());
    }
    let Some(Json::Array(results)) = get(data, "Results") else {
        return (data.clone(), Vec::new());
    };
    if patterns.is_empty() {
        return (data.clone(), Vec::new());
    }
    let normalized: Vec<String> = patterns.iter().map(|p| casefold(p)).collect();
    let mut included = Vec::new();
    let mut excluded = Vec::new();
    for item in results {
        let raw = item.as_object().and_then(|m| {
            m.get("DisplayName")
                .filter(|v| crate::jsonpath::truthy(v))
                .or_else(|| m.get("AppName"))
        });
        let name = match raw {
            Some(Json::Null) | None => String::new(),
            Some(v) => py_strip(&py_str(v)),
        };
        if !name.is_empty() && normalized.iter().any(|p| fnmatchcase(&casefold(&name), p)) {
            excluded.push(name);
        } else {
            included.push(item.clone());
        }
    }
    if excluded.is_empty() {
        return (data.clone(), Vec::new());
    }
    let mut filtered = data.as_object().cloned().unwrap_or_default();
    filtered.insert("Results".into(), Json::Array(included));
    (Json::Object(filtered), excluded)
}

fn normalize_escapes(s: &str) -> String {
    s.replace("\\r\\n", "\n")
        .replace("\\n", "\n")
        .replace("\\t", "\t")
}

fn has_value(v: &Json) -> bool {
    match v {
        Json::String(s) => !py_strip(&normalize_escapes(s)).is_empty(),
        Json::Array(a) => a.iter().any(has_value),
        Json::Object(m) => m.values().any(has_value),
        Json::Null => false,
        _ => true,
    }
}

fn pretty(v: &Json) -> String {
    crate::pyjson::dumps(
        v,
        crate::pyjson::Opts {
            ensure_ascii: false,
            indent: Some(2),
            ..crate::pyjson::DUMPS
        },
    )
}

fn format_value(v: &Json) -> String {
    match v {
        Json::String(s) => py_strip(&normalize_escapes(s)),
        Json::Array(a) => {
            let populated: Vec<Json> = a.iter().filter(|i| has_value(i)).cloned().collect();
            if populated.iter().all(|i| !i.is_object() && !i.is_array()) {
                populated.iter().map(py_str).collect::<Vec<_>>().join(", ")
            } else {
                pretty(&Json::Array(populated))
            }
        }
        Json::Object(_) => pretty(v),
        other => py_str(other),
    }
}

fn humanize_key(key: &str) -> String {
    if let Some((_, l)) = FIELD_LABELS.iter().find(|(k, _)| *k == key) {
        return l.to_string();
    }
    let cs: Vec<char> = key.chars().collect();
    let mut spaced = String::new();
    for (i, c) in cs.iter().enumerate() {
        if i > 0
            && c.is_ascii_uppercase()
            && (cs[i - 1].is_ascii_lowercase() || cs[i - 1].is_ascii_digit())
        {
            spaced.push(' ');
        }
        spaced.push(*c);
    }
    crate::views::ingest::title_case(&py_strip(&spaced.replace('_', " ")))
}

fn labeled(key: &str, v: &Json) -> Vec<String> {
    let f = format_value(v);
    let label = humanize_key(key);
    if f.contains('\n') {
        vec![format!("{label}:"), f]
    } else {
        vec![format!("{label}: {f}")]
    }
}

fn field_section(
    out: &mut Vec<String>,
    title: &str,
    item: &Map<String, Json>,
    fields: &[String],
    consumed: &mut Vec<String>,
) {
    let mut lines = Vec::new();
    for k in fields {
        consumed.push(k.clone());
        if let Some(v) = item.get(k).filter(|v| has_value(v)) {
            lines.extend(labeled(k, v));
        }
    }
    if !lines.is_empty() {
        if !out.is_empty() {
            out.push(String::new());
        }
        out.push(title.into());
        out.push(String::new());
        out.extend(lines);
    }
}

fn body_section(
    out: &mut Vec<String>,
    title: &str,
    item: &Map<String, Json>,
    key: &str,
    consumed: &mut Vec<String>,
    bullets: bool,
) {
    consumed.push(key.into());
    let Some(v) = item.get(key).filter(|v| has_value(v)) else {
        return;
    };
    let mut body = format_value(v);
    if bullets {
        let lines: Vec<String> = splitlines(&body)
            .iter()
            .map(|l| py_strip(l))
            .filter(|l| !l.is_empty())
            .collect();
        body = lines
            .iter()
            .map(|l| {
                if is_bullet(l) {
                    l.clone()
                } else {
                    format!("- {l}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
    }
    if !out.is_empty() {
        out.push(String::new());
    }
    out.push(title.into());
    out.push(String::new());
    out.push(body);
}

/// `re.match(r"^(?:[-*]|\d+[.)])\s", line)`.
fn is_bullet(l: &str) -> bool {
    let cs: Vec<char> = l.chars().collect();
    let ws = |c: Option<&char>| c.is_some_and(|c| super::py_isspace(*c));
    if matches!(cs.first(), Some('-' | '*')) {
        return ws(cs.get(1));
    }
    let digits = cs.iter().take_while(|c| c.is_ascii_digit()).count();
    digits > 0 && matches!(cs.get(digits), Some('.' | ')')) && ws(cs.get(digits + 1))
}

fn strs(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}

fn format_item(item: &Json, index: usize, command: &str) -> String {
    let is_app = command.contains("AppSecretExpiry") || command.contains("AppCertificateExpiry");
    let is_def = command.contains("Defender");
    let is_inc = is_def && command.contains("Incident");
    let title = if is_app {
        "APPLICATION"
    } else if is_inc {
        "INCIDENT"
    } else if is_def {
        "ALERT"
    } else {
        "RESULT"
    };
    let mut out = vec![format!("{title} {index}")];
    let Json::Object(m) = item else {
        if has_value(item) {
            out.push(String::new());
            out.push(format_value(item));
        }
        return out.join("\n");
    };
    let mut consumed: Vec<String> = Vec::new();
    if is_def {
        field_section(
            &mut out,
            "ALERT DETAILS",
            m,
            &strs(&DEFENDER_SUMMARY_FIELDS),
            &mut consumed,
        );
        field_section(
            &mut out,
            "TIMESTAMPS",
            m,
            &strs(&DEFENDER_TIMESTAMP_FIELDS),
            &mut consumed,
        );
        body_section(
            &mut out,
            "DESCRIPTION",
            m,
            "Description",
            &mut consumed,
            false,
        );
        body_section(
            &mut out,
            "RECOMMENDED ACTIONS",
            m,
            "RecommendedActions",
            &mut consumed,
            true,
        );
        field_section(
            &mut out,
            "REFERENCES",
            m,
            &strs(&DEFENDER_REFERENCE_FIELDS),
            &mut consumed,
        );
    } else if is_app {
        field_section(
            &mut out,
            "APPLICATION DETAILS",
            m,
            &strs(&APPLICATION_FIELDS),
            &mut consumed,
        );
    }
    let remaining: Vec<String> = m
        .iter()
        .filter(|(k, v)| !consumed.contains(k) && has_value(v))
        .map(|(k, _)| k.clone())
        .collect();
    if !remaining.is_empty() {
        field_section(&mut out, "DETAILS", m, &remaining, &mut consumed);
    }
    out.join("\n")
}

/// `format_cipp_results(data)`.
pub fn format_results(data: &Json) -> String {
    let results = get(data, "Results");
    if !results.is_some_and(has_value) {
        return "No alert results were returned.".into();
    }
    let results = results.expect("checked");
    let command = get(data, "TaskInfo")
        .filter(|t| t.is_object())
        .and_then(|t| get(t, "Command"))
        .map_or(String::new(), py_str);
    let items: Vec<Json> = match results {
        Json::Array(a) => a.clone(),
        other => vec![other.clone()],
    };
    items
        .iter()
        .enumerate()
        .map(|(i, it)| format_item(it, i + 1, &command))
        .filter(|b| !b.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn formats_defender_and_filters() {
        let d = json!({"TaskInfo": {"Command": "Get-CIPPAlertDefenderIncidents"}, "Results": [{"Title": "Bad", "RecommendedActions": "Do x\\n2. y", "IncidentId": 7, "customField_x": "z", "Empty": ""}]});
        assert_eq!(
            format_results(&d),
            "INCIDENT 1\n\nALERT DETAILS\n\nTitle: Bad\n\nRECOMMENDED ACTIONS\n\n- Do x\n2. y\n\nREFERENCES\n\nIncident ID: 7\n\nDETAILS\n\nCustom Field X: z"
        );
        let app = json!({"TaskInfo": {"Command": "Get-CIPPAlertAppCertificateExpiry"}, "Results": [{"DisplayName": "Old App"}, {"AppName": "Keep"}]});
        let (f, ex) =
            filter_app_certificate_results(&app, &parse_exclude_patterns("old *\n\nOLD *"));
        assert_eq!(ex, vec!["Old App".to_string()]);
        assert_eq!(f["Results"], json!([{"AppName": "Keep"}]));
    }
}
