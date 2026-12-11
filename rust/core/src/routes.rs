//! werkzeug routing over Flask's url_map (route_table.rs), `url_for`, and the endpoint dispatch.

use axum::http::Method;

use crate::route_table::ROUTES;
use crate::web::{Ctx, Fail, Resp, Result, quote, urlencode};

#[derive(Debug, Clone, Copy, PartialEq)]
enum Part {
    Static(&'static str),
    Default(&'static str),
    Int(&'static str),
    Path(&'static str),
}

fn parse_rule(rule: &'static str) -> Vec<Part> {
    rule.trim_start_matches('/')
        .split('/')
        .map(|seg| {
            if let Some(inner) = seg.strip_prefix('<').and_then(|s| s.strip_suffix('>')) {
                match inner.split_once(':') {
                    Some(("int", name)) => Part::Int(name),
                    Some(("path", name)) => Part::Path(name),
                    Some((_, name)) => Part::Default(name),
                    None => Part::Default(inner),
                }
            } else {
                Part::Static(seg)
            }
        })
        .collect()
}

/// Match `segments` against `parts`; on success the view args and a weight (lower wins).
type Args = Vec<(String, String)>;

fn match_parts(parts: &[Part], segments: &[&str]) -> Option<(Args, Vec<u8>)> {
    let mut args = Vec::new();
    let mut weight = Vec::new();
    let mut i = 0;
    for (pi, part) in parts.iter().enumerate() {
        match part {
            Part::Static(s) => {
                if segments.get(i)? != s {
                    return None;
                }
                weight.push(0);
                i += 1;
            }
            Part::Default(name) => {
                let seg = segments.get(i)?;
                if seg.is_empty() {
                    return None;
                }
                args.push((name.to_string(), seg.to_string()));
                weight.push(1);
                i += 1;
            }
            Part::Int(name) => {
                let seg = segments.get(i)?;
                if seg.is_empty() || !seg.chars().all(|c| c.is_ascii_digit()) {
                    return None;
                }
                // werkzeug IntegerConverter: fixed_digits=0, no leading-zero normalisation needed here.
                let v: u64 = seg.parse().ok()?;
                args.push((name.to_string(), v.to_string()));
                weight.push(1);
                i += 1;
            }
            Part::Path(name) => {
                if pi != parts.len() - 1 {
                    return None;
                }
                let rest = segments.get(i..)?.join("/");
                // PathConverter regex `[^/].*?`
                if rest.is_empty() || rest.starts_with('/') {
                    return None;
                }
                args.push((name.to_string(), rest));
                weight.push(2);
                i = segments.len();
            }
        }
    }
    (i == segments.len()).then_some((args, weight))
}

pub enum Match {
    Found {
        endpoint: &'static str,
        args: Vec<(String, String)>,
    },
    MethodNotAllowed(Vec<String>),
    /// Flask's automatic OPTIONS answer for the rule werkzeug matched (before_request handlers
    /// see its endpoint).
    Options {
        endpoint: &'static str,
        args: Vec<(String, String)>,
        allowed: Vec<String>,
    },
    /// werkzeug merge_slashes: the merged path, quoted, to redirect to (308).
    Redirect(String),
    NotFound,
}

fn allowed_methods(methods: &str) -> Vec<&str> {
    methods.split(',').collect()
}

/// werkzeug `StateMachineMatcher.match` (leading slashes dropped by `MapAdapter.match`): the
/// path as it is, then with repeated slashes merged; a merged match for this method redirects,
/// any rule that matched only by path makes it a 405.
pub fn match_route(method: &Method, path: &str) -> Match {
    let path = format!("/{}", path.trim_start_matches('/'));
    let mut allowed: Vec<String> = Vec::new();
    if let Some(m) = match_exact(method, &path, &mut allowed) {
        return m;
    }
    let mut merged = path.clone();
    while merged.contains("//") {
        merged = merged.replace("//", "/");
    }
    if merged != path && match_exact(method, &merged, &mut allowed).is_some() {
        return Match::Redirect(quote(&merged, "!$&'()*+,/:;=@"));
    }
    if allowed.is_empty() {
        return Match::NotFound;
    }
    allowed.sort();
    allowed.dedup();
    Match::MethodNotAllowed(allowed)
}

/// One matching attempt: Found/Options, or None with the methods of path-only matches added.
fn match_exact(method: &Method, path: &str, allowed: &mut Vec<String>) -> Option<Match> {
    let segments: Vec<&str> = path.trim_start_matches('/').split('/').collect();
    let mut hits: Vec<(&'static str, &'static str, Args, Vec<u8>)> = Vec::new();
    for (endpoint, rule, methods) in ROUTES {
        if let Some((args, weight)) = match_parts(&parse_rule(rule), &segments) {
            hits.push((endpoint, methods, args, weight));
        }
    }
    hits.sort_by(|a, b| a.3.cmp(&b.3));
    let m = method.as_str();
    let want = if m == "HEAD" { "GET" } else { m };
    if let Some(hit) = hits.iter().find(|h| allowed_methods(h.1).contains(&want)) {
        return Some(Match::Found {
            endpoint: hit.0,
            args: hit.2.clone(),
        });
    }
    let mut methods: Vec<String> = Vec::new();
    for h in &hits {
        for x in allowed_methods(h.1) {
            methods.push(x.to_string());
            if x == "GET" {
                methods.push("HEAD".into());
            }
        }
    }
    if hits.is_empty() {
        return None;
    }
    methods.push("OPTIONS".into());
    if m == "OPTIONS" {
        // Every rule provides automatic OPTIONS, so werkzeug matches the best one.
        methods.sort();
        methods.dedup();
        let hit = &hits[0];
        return Some(Match::Options {
            endpoint: hit.0,
            args: hit.2.clone(),
            allowed: methods,
        });
    }
    allowed.extend(methods);
    None
}

/// Flask `url_for(endpoint, **values)`: rule arguments fill the path, the rest is the query.
pub fn url_for(endpoint: &str, values: &[(String, String)]) -> std::result::Result<String, String> {
    let endpoint = endpoint
        .strip_prefix('.')
        .map_or(endpoint.to_string(), |e| format!("main.{e}"));
    for (ep, rule, _) in ROUTES {
        if *ep != endpoint {
            continue;
        }
        let parts = parse_rule(rule);
        let names: Vec<&str> = parts
            .iter()
            .filter_map(|p| match p {
                Part::Default(n) | Part::Int(n) | Part::Path(n) => Some(*n),
                Part::Static(_) => None,
            })
            .collect();
        if !names.iter().all(|n| values.iter().any(|(k, _)| k == n)) {
            continue;
        }
        let get = |n: &str| {
            values
                .iter()
                .find(|(k, _)| k == n)
                .map(|(_, v)| v.clone())
                .unwrap_or_default()
        };
        let mut path = String::new();
        for p in &parts {
            path.push('/');
            match p {
                Part::Static(s) => path.push_str(s),
                Part::Default(n) | Part::Int(n) | Part::Path(n) => {
                    path.push_str(&quote(&get(n), "!$&'()*+,/:;=@"))
                }
            }
        }
        if path.is_empty() {
            path.push('/');
        }
        let query: Vec<(String, String)> = values
            .iter()
            .filter(|(k, _)| !names.contains(&k.as_str()))
            .cloned()
            .collect();
        if !query.is_empty() {
            path.push('?');
            path.push_str(&urlencode(&query));
        }
        return Ok(path);
    }
    Err(format!("Could not build url for endpoint {endpoint:?}"))
}

pub fn url(endpoint: &str, values: &[(&str, &str)]) -> String {
    let owned: Vec<(String, String)> = values
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    url_for(endpoint, &owned).unwrap_or_default()
}

/// Views Flask-WTF does not protect (`@csrf.exempt`).
pub fn csrf_exempt(endpoint: &str) -> bool {
    // main.mcp: Bearer token only, never a cookie.
    matches!(
        endpoint,
        "main.dynamic_webhook" | "main.debug_process" | "main.mcp"
    )
}

/// Views exempt from the default rate limits (`@limiter.exempt`).
pub fn limiter_exempt(endpoint: &str) -> bool {
    matches!(
        endpoint,
        "main.readyz" | "main.health" | "main.health_services"
    )
}

/// Endpoint name (from `route_table.rs`) to view; module views answer through `views::dispatch`.
pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Result<Resp> {
    match endpoint {
        "main.health" => crate::health::health(cx).await,
        "main.readyz" => crate::health::readyz(cx).await,
        "main.login" => crate::auth::login(cx).await,
        "main.logout" => crate::auth::logout(cx).await,
        "main.setup_2fa" => crate::auth::setup_2fa(cx).await,
        "main.disable_2fa" => crate::auth::disable_2fa(cx).await,
        "main.account_settings" => crate::auth::account_settings(cx).await,
        "main.change_own_password" => crate::auth::change_own_password(cx).await,
        "main.revoke_own_session" => crate::auth::revoke_own_session(cx).await,
        "main.revoke_other_own_sessions" => crate::auth::revoke_other_own_sessions(cx).await,
        "main.mcp" => crate::mcp::handle(cx).await,
        "main.mcp_settings" => crate::api_tokens::settings_view(cx).await,
        "main.create_api_token" => crate::api_tokens::create_view(cx).await,
        "main.revoke_api_token" => crate::api_tokens::revoke_view(cx).await,
        _ => match crate::views::dispatch(endpoint, cx).await {
            Some(r) => r,
            None => Err(Fail::Error(anyhow::anyhow!("{endpoint} is not ported yet"))),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn routing_like_werkzeug() {
        assert!(matches!(
            match_route(&Method::GET, "/health"),
            Match::Found {
                endpoint: "main.health",
                ..
            }
        ));
        assert!(matches!(
            match_route(&Method::GET, "/"),
            Match::Found {
                endpoint: "main.index",
                ..
            }
        ));
        assert!(matches!(
            match_route(&Method::GET, "/history/"),
            Match::NotFound
        ));
        assert!(matches!(
            match_route(&Method::GET, "/logout"),
            Match::MethodNotAllowed(_)
        ));
        match match_route(&Method::GET, "/static/css/style.css") {
            Match::Found { endpoint, args } => {
                assert_eq!(endpoint, "static");
                assert_eq!(
                    args,
                    vec![("filename".to_string(), "css/style.css".to_string())]
                );
            }
            _ => panic!("static"),
        }
        // A static segment beats a converter: /endpoint/new is not edit/<id>.
        assert!(matches!(
            match_route(&Method::GET, "/customer-webhooks/new"),
            Match::Found {
                endpoint: "main.new_customer_webhook",
                ..
            }
        ));
    }

    #[test]
    fn merged_slashes_like_werkzeug_3_1_9() {
        let redirect = |m: Method, p: &str| match match_route(&m, p) {
            Match::Redirect(to) => to,
            _ => panic!("{m} {p}: no redirect"),
        };
        // Probed against Flask 3.1 / werkzeug 3.1.9 (test_client with PATH_INFO overrides).
        assert_eq!(
            redirect(Method::GET, "/static//css/a b.css"),
            "/static/css/a%20b.css"
        );
        assert_eq!(redirect(Method::HEAD, "///static//x"), "/static/x");
        assert_eq!(redirect(Method::OPTIONS, "/static//x"), "/static/x");
        assert_eq!(
            redirect(Method::POST, "/history//delete-all"),
            "/history/delete-all"
        );
        assert!(matches!(
            match_route(&Method::GET, "/history//delete-all"),
            Match::MethodNotAllowed(_)
        ));
        assert!(matches!(
            match_route(&Method::GET, "/health//"),
            Match::NotFound
        ));
        // Leading slashes are dropped before matching: no redirect.
        assert!(matches!(
            match_route(&Method::GET, "//health"),
            Match::Found {
                endpoint: "main.health",
                ..
            }
        ));
        // The merged path matches only by path: 405, not a redirect.
        assert!(matches!(
            match_route(&Method::POST, "/static//x"),
            Match::MethodNotAllowed(_)
        ));
        assert!(matches!(
            match_route(&Method::GET, "/nope//x"),
            Match::NotFound
        ));
        // <path:> never starts with "/".
        assert!(matches!(
            match_route(&Method::GET, "/static/a//b"),
            Match::Found {
                endpoint: "static",
                ..
            }
        ));
    }

    #[test]
    fn automatic_options_keeps_the_endpoint() {
        match match_route(&Method::OPTIONS, "/logout") {
            Match::Options {
                endpoint, allowed, ..
            } => {
                assert_eq!(endpoint, "main.logout");
                assert!(allowed.contains(&"OPTIONS".to_string()));
            }
            _ => panic!("OPTIONS /logout"),
        }
        assert!(matches!(
            match_route(&Method::OPTIONS, "/nope"),
            Match::NotFound
        ));
    }

    #[test]
    fn url_for_builds_paths_and_queries() {
        assert_eq!(url("main.login", &[]), "/login");
        assert_eq!(
            url("static", &[("filename", "css/a b.css"), ("v", "abc")]),
            "/static/css/a%20b.css?v=abc"
        );
        assert_eq!(
            url("main.history", &[("status", "dlq"), ("search", "req 1")]),
            "/history?status=dlq&search=req+1"
        );
        assert_eq!(
            url("main.replay_webhook", &[("log_id", "5")]),
            "/history/replay/5"
        );
    }
}
