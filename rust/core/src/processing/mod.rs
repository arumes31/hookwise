//! Webhook processing services shared by the worker and the diagnostics views:
//! routing (services/routing.py), CIPP formatting and filtering (utils.py), configuration
//! matching, CIPP Defender correlation, stale-monitor rules, maintenance windows, the LLM call.

pub mod cipp;
pub mod configuration;
pub mod defender;
pub mod routing;

use chrono::{DateTime, Datelike, NaiveTime, Utc};
use serde_json::{Value as Json, json};

use crate::jsonpath::py_str;

/// Python `str.isspace()` for one character.
pub fn py_isspace(c: char) -> bool {
    matches!(c, '\t'..='\r' | '\x1c'..='\x1f' | ' ' | '\u{85}' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
}

/// Python `str.strip()`.
pub fn py_strip(s: &str) -> String {
    s.trim_matches(py_isspace).to_string()
}

/// Python `str.split()` (no argument).
pub fn py_split_ws(s: &str) -> Vec<&str> {
    s.split(py_isspace).filter(|t| !t.is_empty()).collect()
}

/// Python `str.casefold()` (lowercase plus the common full foldings).
pub fn casefold(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            'ß' => "ss".chars().collect::<Vec<_>>(),
            'ς' => vec!['σ'],
            c => c.to_lowercase().collect(),
        })
        .collect()
}

/// `dict.get(key, default)` on a JSON object.
pub fn get<'a>(v: &'a Json, k: &str) -> Option<&'a Json> {
    v.as_object().and_then(|m| m.get(k))
}

/// `resolve_monitor_name(data)`.
pub fn resolve_monitor_name(data: &Json) -> String {
    match get(data, "monitor") {
        Some(Json::Object(m)) => {
            if let Some(n) = m.get("name").filter(|n| crate::jsonpath::truthy(n)) {
                return py_str(n);
            }
        }
        Some(Json::String(s)) if !s.is_empty() => return s.clone(),
        _ => {}
    }
    match get(data, "title") {
        Some(t) => py_str(t),
        None => get(data, "name").map_or_else(|| "Unknown Source".to_string(), py_str),
    }
}

/// `is_in_maintenance(config)` for the stored `maintenance_windows` JSON.
pub fn is_in_maintenance(raw: Option<&str>) -> bool {
    is_in_maintenance_at(raw, Utc::now())
}

pub fn is_in_maintenance_at(raw: Option<&str>, now: DateTime<Utc>) -> bool {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else {
        return false;
    };
    let Ok(windows) = crate::pyjson::loads(raw) else {
        return false;
    };
    // Python iterates whatever json.loads returned; an error in one window ends the scan.
    let items: Vec<Json> = match windows {
        Json::Array(a) => a,
        Json::Object(m) => m.keys().map(|k| json!(k)).collect(),
        Json::String(s) => s.chars().map(|c| json!(c.to_string())).collect(),
        _ => return false,
    };
    for w in &items {
        match window_active(w, now) {
            Some(true) => return true,
            Some(false) => {}
            None => return false,
        }
    }
    false
}

/// `_is_window_active`; None where Python raises (logged, scan ends).
fn window_active(w: &Json, now: DateTime<Utc>) -> Option<bool> {
    let m = w.as_object()?;
    let w_type = m.get("type").cloned().unwrap_or(json!("once"));
    let start = m.get("start").filter(|v| crate::jsonpath::truthy(v));
    let end = m.get("end").filter(|v| crate::jsonpath::truthy(v));
    let (Some(start), Some(end)) = (start, end) else {
        return Some(false);
    };
    match w_type.as_str() {
        Some("once") => Some(once_window(start, end, now)),
        Some(t @ ("daily" | "weekly")) => recurring_window(m, t, start, end, now),
        _ => Some(false),
    }
}

/// `datetime.fromisoformat` for the forms the maintenance editor stores.
pub fn parse_iso(s: &str) -> Option<DateTime<Utc>> {
    let s = s.replace('Z', "+00:00");
    if let Ok(t) = DateTime::parse_from_rfc3339(&s.replacen(' ', "T", 1)) {
        return Some(t.with_timezone(&Utc));
    }
    for f in [
        "%Y-%m-%dT%H:%M:%S%.f%:z",
        "%Y-%m-%dT%H:%M%:z",
        "%Y-%m-%d %H:%M:%S%.f%:z",
        "%Y-%m-%d %H:%M%:z",
    ] {
        if let Ok(t) = DateTime::parse_from_str(&s, f) {
            return Some(t.with_timezone(&Utc));
        }
    }
    None
}

fn once_window(start: &Json, end: &Json, now: DateTime<Utc>) -> bool {
    let (Some(s), Some(e)) = (start.as_str(), end.as_str()) else {
        return false;
    };
    match (parse_iso(s), parse_iso(e)) {
        (Some(a), Some(b)) => a <= now && now <= b,
        // Naive values cannot be compared with an aware now: TypeError -> False.
        _ => false,
    }
}

fn recurring_window(
    m: &serde_json::Map<String, Json>,
    t: &str,
    start: &Json,
    end: &Json,
    now: DateTime<Utc>,
) -> Option<bool> {
    if t == "weekly" {
        let day = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]
            [now.weekday().num_days_from_monday() as usize];
        let listed = match m.get("days") {
            None => false,
            Some(Json::Array(a)) => a.iter().any(|d| d.as_str() == Some(day)),
            Some(Json::String(s)) => s.contains(day),
            Some(Json::Object(o)) => o.contains_key(day),
            // `in` on a number or None raises TypeError (not caught here: the scan ends).
            Some(_) => return None,
        };
        if !listed {
            return Some(false);
        }
    }
    let (Some(s), Some(e)) = (start.as_str(), end.as_str()) else {
        return Some(false);
    };
    let hm = |x: &str| -> Option<(u32, u32)> {
        let parts: Vec<&str> = x.split(':').collect();
        if parts.len() != 2 {
            return None;
        }
        let h = crate::pyint::parse_int(parts[0])?;
        let mi = crate::pyint::parse_int(parts[1])?;
        (0..24).contains(&h).then_some(())?;
        (0..60).contains(&mi).then_some(())?;
        Some((h as u32, mi as u32))
    };
    let (Some((sh, sm)), Some((eh, em))) = (hm(s), hm(e)) else {
        return Some(false);
    };
    let now_t = now.time();
    let st = NaiveTime::from_hms_opt(sh, sm, 0)?;
    let et = NaiveTime::from_hms_opt(eh, em, 0)?;
    Some(if st < et {
        st <= now_t && now_t <= et
    } else {
        now_t >= st || now_t <= et
    })
}

/// `call_llm(prompt, system_prompt)`: the stripped response text, None on any failure.
pub async fn call_llm(prompt: &str, system_prompt: Option<&str>) -> Option<String> {
    let system = system_prompt.unwrap_or("You are a helpful assistant specialized in ConnectWise ticketing and alert analysis. Be concise and return only the requested value.");
    let host = std::env::var("OLLAMA_HOST").unwrap_or_else(|_| "http://hookwise-llm:11434".into());
    let model = std::env::var("AI_MODEL").unwrap_or_else(|_| "qwen3.5:4b".into());
    let int_env = |k: &str, d: &str| -> Option<i128> {
        crate::pyint::parse_int(&std::env::var(k).unwrap_or_else(|_| d.into()))
    };
    let (Some(ctx), Some(predict), Some(timeout)) = (
        int_env("LLM_CONTEXT_LENGTH", "4096"),
        int_env("LLM_MAX_TOKENS", "512"),
        int_env("LLM_TIMEOUT", "900"),
    ) else {
        // int() raised before the try block: the exception propagates in Python.
        return None;
    };
    let mut body = serde_json::Map::new();
    body.insert("model".into(), json!(model));
    body.insert("prompt".into(), json!(prompt));
    body.insert("system".into(), json!(system));
    body.insert("stream".into(), json!(false));
    body.insert(
        "options".into(),
        json!({"num_ctx": ctx as i64, "num_predict": predict as i64, "temperature": 0.1}),
    );
    if model.to_lowercase().starts_with("qwen3.5") {
        let think = std::env::var("LLM_THINK")
            .unwrap_or_else(|_| "false".into())
            .trim()
            .to_lowercase();
        body.insert(
            "think".into(),
            json!(["1", "true", "yes", "on"].contains(&think.as_str())),
        );
    }
    // requests' timeout=N: N to connect and N per socket read, not for the whole response.
    let timeout = std::time::Duration::from_secs(timeout.max(0) as u64);
    let client = reqwest::Client::builder()
        .connect_timeout(timeout)
        .read_timeout(timeout)
        .build()
        .ok()?;
    let call = async {
        let res = client
            .post(format!("{host}/api/generate"))
            .header("Content-Type", "application/json")
            .body(crate::pyjson::dumps(
                &Json::Object(body),
                crate::pyjson::DUMPS,
            ))
            .send()
            .await;
        match res {
            Ok(r) if r.status().as_u16() < 400 => r.text().await.ok(),
            Ok(r) => {
                tracing::error!("Error calling LLM: HTTP {}", r.status());
                None
            }
            Err(e) => {
                tracing::error!("Error calling LLM: {e}");
                None
            }
        }
    };
    // The task's soft limit raises inside requests.post; call_llm's `except Exception` logs it.
    let Some(text) = crate::worker::soft_limited(call).await else {
        tracing::error!("Error calling LLM: SoftTimeLimitExceeded()");
        return None;
    };
    let v: Json = crate::pyjson::loads(&text?).ok()?;
    // `.get("response", "").strip()`: a non-string response raises (logged, None).
    match v.as_object()?.get("response") {
        None => Some(String::new()),
        Some(Json::String(s)) => Some(py_strip(s)),
        Some(_) => None,
    }
}

/// `normalize_tenant_match_value(value)` (services/tenant_mappings.py).
pub fn normalize_tenant(value: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let normalized = py_strip(&value.nfkc().collect::<String>());
    if normalized.is_empty() {
        return String::new();
    }
    let mut n = normalized.clone();
    if n.contains("://") {
        if let Some(h) = crate::pyurl::urlsplit(&n).hostname() {
            n = h;
        }
    } else if n.matches('@').count() == 1 && !n.chars().any(py_isspace) {
        let (local, domain) = n.rsplit_once('@').expect("one @");
        if !local.is_empty() && !domain.is_empty() && !domain.contains(['/', '?', '#']) {
            n = domain.to_string();
        }
    }
    casefold(n.trim_end_matches('.'))
}

/// `fnmatch.fnmatchcase(name, pattern)`.
pub fn fnmatchcase(name: &str, pattern: &str) -> bool {
    let n: Vec<char> = name.chars().collect();
    let p: Vec<char> = pattern.chars().collect();
    fn rec(n: &[char], p: &[char]) -> bool {
        match p.first() {
            None => n.is_empty(),
            Some('*') => (0..=n.len()).any(|i| rec(&n[i..], &p[1..])),
            Some('?') => !n.is_empty() && rec(&n[1..], &p[1..]),
            Some('[') => {
                // A character class; an unterminated '[' is a literal.
                let Some(close) = p.iter().skip(2).position(|c| *c == ']').map(|i| i + 2) else {
                    return n.first() == Some(&'[') && rec(&n[1..], &p[1..]);
                };
                let Some(&c) = n.first() else { return false };
                let mut class = &p[1..close];
                let negate = class.first() == Some(&'!');
                if negate {
                    class = &class[1..];
                }
                let mut hit = false;
                let mut i = 0;
                while i < class.len() {
                    if i + 2 < class.len() && class[i + 1] == '-' {
                        hit |= class[i] <= c && c <= class[i + 2];
                        i += 3;
                    } else {
                        hit |= class[i] == c;
                        i += 1;
                    }
                }
                hit != negate && rec(&n[1..], &p[close + 1..])
            }
            Some(&ch) => n.first() == Some(&ch) && rec(&n[1..], &p[1..]),
        }
    }
    rec(&n, &p)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_match_python() {
        assert_eq!(
            resolve_monitor_name(&json!({"monitor": {"name": ""}, "title": null})),
            "None"
        );
        assert_eq!(resolve_monitor_name(&json!({"monitor": "fw-1"})), "fw-1");
        assert_eq!(resolve_monitor_name(&json!({"name": 5})), "5");
        assert_eq!(normalize_tenant(" https://Contoso.COM./x "), "contoso.com");
        assert_eq!(normalize_tenant("admin@Contoso.com."), "contoso.com");
        assert!(fnmatchcase("contoso.com", "*.com"));
        assert!(!fnmatchcase("contoso.org", "*.com"));
        assert!(fnmatchcase("a1", "a[0-9]"));
        let now = parse_iso("2026-11-30T12:00:00+00:00").unwrap();
        assert!(is_in_maintenance_at(
            Some(r#"[{"type": "daily", "start": "11:00", "end": "13:00"}]"#),
            now
        ));
        assert!(is_in_maintenance_at(
            Some(r#"[{"type": "daily", "start": "22:00", "end": "13:00"}]"#),
            now
        ));
        assert!(!is_in_maintenance_at(
            Some(r#"[{"type": "weekly", "days": ["Sun"], "start": "11:00", "end": "13:00"}]"#),
            now
        ));
        assert!(is_in_maintenance_at(
            Some(
                r#"[{"type": "once", "start": "2026-11-30T11:00:00Z", "end": "2026-11-30T13:00:00Z"}]"#
            ),
            now
        ));
    }
}
