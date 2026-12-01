//! Webhook processing services shared by the worker and the diagnostics views: CIPP formatting
//! and filtering (utils.py), configuration matching, CIPP Defender correlation, the LLM call and
//! `fnmatch.fnmatchcase`. Routing is `crate::routing`, maintenance windows `crate::forwarding`.

pub mod cipp;
pub mod configuration;
pub mod defender;

use serde_json::{Value as Json, json};

use crate::pystr::strip;

/// `dict.get(key, default)` on a JSON object.
pub fn get<'a>(v: &'a Json, k: &str) -> Option<&'a Json> {
    v.as_object().and_then(|m| m.get(k))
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
        Some(Json::String(s)) => Some(strip(s).to_string()),
        Some(_) => None,
    }
}

/// `fnmatch.fnmatchcase(name, pattern)`.
pub fn fnmatchcase(name: &str, pattern: &str) -> bool {
    type Class = (Vec<(char, char)>, bool, usize);
    fn class(p: &[char], i: usize) -> Option<Class> {
        // p[i] == '['; returns (ranges, negated, index after ']').
        let mut j = i + 1;
        let negated = p.get(j) == Some(&'!');
        if negated {
            j += 1;
        }
        let start = j;
        if p.get(j) == Some(&']') {
            j += 1;
        }
        while j < p.len() && p[j] != ']' {
            j += 1;
        }
        if j >= p.len() {
            return None;
        }
        let body = &p[start..j];
        let mut ranges = Vec::new();
        let mut k = 0;
        while k < body.len() {
            if k + 2 < body.len() && body[k + 1] == '-' {
                if body[k] <= body[k + 2] {
                    ranges.push((body[k], body[k + 2]));
                }
                k += 3;
            } else {
                ranges.push((body[k], body[k]));
                k += 1;
            }
        }
        Some((ranges, negated, j + 1))
    }
    fn go(n: &[char], p: &[char]) -> bool {
        let Some(&c) = p.first() else {
            return n.is_empty();
        };
        match c {
            '*' => (0..=n.len()).any(|k| go(&n[k..], &p[1..])),
            '?' => !n.is_empty() && go(&n[1..], &p[1..]),
            '[' => match class(p, 0) {
                Some((ranges, neg, next)) => {
                    let Some(&x) = n.first() else { return false };
                    let hit = ranges.iter().any(|(a, b)| *a <= x && x <= *b);
                    hit != neg && go(&n[1..], &p[next..])
                }
                None => n.first() == Some(&'[') && go(&n[1..], &p[1..]),
            },
            _ => n.first() == Some(&c) && go(&n[1..], &p[1..]),
        }
    }
    let n: Vec<char> = name.chars().collect();
    let mut p: Vec<char> = Vec::new();
    for c in pattern.chars() {
        // Consecutive stars are one star (fnmatch.translate), which also bounds the search.
        if c == '*' && p.last() == Some(&'*') {
            continue;
        }
        p.push(c);
    }
    go(&n, &p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::forwarding::is_in_maintenance;
    use crate::routing::resolve_monitor_name;
    use crate::views::tenantmap::normalize_tenant_match_value;

    #[test]
    fn helpers_match_python() {
        assert_eq!(
            resolve_monitor_name(&json!({"monitor": {"name": ""}, "title": null})),
            "None"
        );
        assert_eq!(resolve_monitor_name(&json!({"monitor": "fw-1"})), "fw-1");
        assert_eq!(resolve_monitor_name(&json!({"name": 5})), "5");
        assert_eq!(
            normalize_tenant_match_value(Some(" https://Contoso.COM./x ")),
            "contoso.com"
        );
        assert_eq!(
            normalize_tenant_match_value(Some("admin@Contoso.com.")),
            "contoso.com"
        );
        assert!(fnmatchcase("contoso.com", "*.com"));
        assert!(!fnmatchcase("contoso.org", "*.com"));
        assert!(fnmatchcase("a1", "a[0-9]"));
        let now = crate::views::history::fromisoformat("2026-11-30T12:00:00+00:00").unwrap();
        assert!(is_in_maintenance(
            Some(r#"[{"type": "daily", "start": "11:00", "end": "13:00"}]"#),
            now
        ));
        assert!(is_in_maintenance(
            Some(r#"[{"type": "daily", "start": "22:00", "end": "13:00"}]"#),
            now
        ));
        assert!(!is_in_maintenance(
            Some(r#"[{"type": "weekly", "days": ["Sun"], "start": "11:00", "end": "13:00"}]"#),
            now
        ));
        assert!(is_in_maintenance(
            Some(
                r#"[{"type": "once", "start": "2026-11-30T11:00:00Z", "end": "2026-11-30T13:00:00Z"}]"#
            ),
            now
        ));
    }

    #[test]
    fn fnmatchcase_matches_python_3_14() {
        // (name, pattern, fnmatch.fnmatchcase) from python:3.14.8.
        for (n, p, want) in [
            ("]", "[!]a]", false),
            ("b", "[!]a]", true),
            ("]", "[]a]", true),
            ("-", "[a-]", true),
            ("b", "[z-a]", false),
            ("d", "[!a-c]", true),
            ("axbyc", "a*b?c", true),
            ("[a", "[a", true),
            ("a", "[!]", false),
            ("!", "[!]", false),
            ("contoso.com", "*.contoso.com", false),
            ("\\", "[\\]", true),
            ("a-b", "a[-]b", true),
            ("ab", "a[]b", false),
            ("a]b", "a[]]b", true),
            ("d", "[a-c-e]", false),
            ("-", "[a-c-e]", true),
            ("e", "[a-c-e]", true),
            ("", "*", true),
            ("é", "?", true),
            ("A", "a", false),
        ] {
            assert_eq!(fnmatchcase(n, p), want, "{n:?} {p:?}");
        }
    }
}
