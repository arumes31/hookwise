//! werkzeug ProxyFix when `USE_PROXY=true`: trust `PROXY_FIX_COUNT` hops of X-Forwarded-*.

use crate::web::Ctx;

/// werkzeug `_get_real_value`: the value `trusted` hops from the right, if there are that many.
fn real_value(header: Option<&str>, trusted: usize) -> Option<String> {
    let header = header?;
    if trusted == 0 {
        return None;
    }
    let values: Vec<&str> = header.split(',').map(str::trim).collect();
    if values.len() >= trusted {
        Some(values[values.len() - trusted].to_string()).filter(|v| !v.is_empty())
    } else {
        None
    }
}

/// gunicorn, which served the Python app: a peer in `FORWARDED_ALLOW_IPS` (default
/// `127.0.0.1,::1`, `*` for all) sets the scheme with its secure_scheme_headers, even without
/// USE_PROXY. shortcut: contradictory scheme headers are a gunicorn 400 there; here the first
/// one wins. Upgrade if a deployment sends conflicting ones.
fn gunicorn_scheme(allow: &str, peer: &str, headers: &[(&str, &str)]) -> Option<&'static str> {
    if !peer_trusted(allow, peer) {
        return None;
    }
    headers.iter().find_map(|(name, value)| {
        let want = match name.to_ascii_lowercase().as_str() {
            "x-forwarded-protocol" => "ssl",
            "x-forwarded-proto" => "https",
            "x-forwarded-ssl" => "on",
            _ => return None,
        };
        Some(if value.trim() == want {
            "https"
        } else {
            "http"
        })
    })
}

/// Whether `peer` is in the comma-separated `allow` list (addresses or networks, `*` for all).
fn peer_trusted(allow: &str, peer: &str) -> bool {
    let allow: Vec<&str> = allow
        .split(',')
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .collect();
    allow.contains(&"*")
        || peer.parse().is_ok_and(|ip| {
            allow
                .iter()
                .any(|a| crate::netutil::ip_in_network(ip, a) == Some(true))
        })
}

/// Startup warning for the two proxy trust settings that are easy to get wrong.
pub fn warn_on_risky_trust() {
    if std::env::var("USE_PROXY").as_deref() != Ok("true") {
        return;
    }
    match std::env::var("FORWARDED_ALLOW_IPS") {
        Err(_) => tracing::warn!(
            "USE_PROXY=true without FORWARDED_ALLOW_IPS: X-Forwarded-* is trusted from every peer, so anyone who reaches the port directly can spoof the client address. Set FORWARDED_ALLOW_IPS to your proxy's address."
        ),
        Ok(allow) if only_loopback(&allow) => {
            tracing::warn!(
                "USE_PROXY=true with FORWARDED_ALLOW_IPS={allow}: only loopback peers are trusted, so a proxy in another container is ignored. Add its address or network."
            )
        }
        Ok(_) => {}
    }
}

/// Whether every entry is a loopback address or a network inside the loopback range.
fn only_loopback(allow: &str) -> bool {
    allow
        .split(',')
        .map(str::trim)
        .filter(|a| !a.is_empty())
        .all(|a| {
            let (host, prefix) = a.split_once('/').unwrap_or((a, ""));
            let min = match host.parse::<std::net::IpAddr>() {
                Ok(ip) if !ip.is_loopback() => return false,
                Ok(std::net::IpAddr::V4(_)) => 8,
                Ok(_) => 128,
                Err(_) => return host == "localhost",
            };
            prefix.is_empty() || prefix.parse::<u8>().is_ok_and(|p| p >= min)
        })
}

/// `raw`: the request's header lines before joining; gunicorn checks scheme headers per line.
pub fn apply(cx: &mut Ctx, raw: &axum::http::HeaderMap) {
    let explicit = std::env::var("FORWARDED_ALLOW_IPS").ok();
    let allow = explicit.clone().unwrap_or_else(|| "127.0.0.1,::1".into());
    let headers: Vec<(&str, &str)> = raw
        .iter()
        .filter_map(|(k, v)| Some((k.as_str(), v.to_str().ok()?)))
        .collect();
    if let Some(scheme) = gunicorn_scheme(&allow, &cx.remote_addr, &headers) {
        cx.scheme = scheme.into();
    }
    if std::env::var("USE_PROXY").as_deref() != Ok("true") {
        return;
    }
    // Set explicitly, FORWARDED_ALLOW_IPS also limits who may send X-Forwarded-*; unset keeps
    // ProxyFix's trust-every-peer behaviour for existing deployments.
    if explicit.is_some() && !peer_trusted(&allow, &cx.remote_addr) {
        return;
    }
    let n: usize = std::env::var("PROXY_FIX_COUNT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    if let Some(ip) = real_value(cx.header("x-forwarded-for"), n) {
        cx.remote_addr = ip;
    }
    if let Some(proto) = real_value(cx.header("x-forwarded-proto"), n) {
        cx.scheme = proto;
    }
    if let Some(host) = real_value(cx.header("x-forwarded-host"), n) {
        cx.host = host;
    }
    if let Some(port) = real_value(cx.header("x-forwarded-port"), n) {
        let host = cx.host.clone();
        let bare = if host.starts_with('[') {
            host.split_once(']')
                .map(|(h, _)| format!("{h}]"))
                .unwrap_or(host)
        } else {
            host.split(':').next().unwrap_or("").to_string()
        };
        cx.host = format!("{bare}:{port}");
    }
}

#[cfg(test)]
mod tests {
    use super::{gunicorn_scheme, peer_trusted, real_value};

    #[test]
    fn loopback_only_lists_are_recognised() {
        assert!(super::only_loopback("127.0.0.1, ::1"));
        assert!(super::only_loopback("127.0.0.1/32,127.0.0.0/8,::1/128"));
        assert!(!super::only_loopback("127.0.0.1,172.18.0.0/16"));
        assert!(!super::only_loopback("*"));
        assert!(!super::only_loopback("127.0.0.0/1"));
    }

    #[test]
    fn only_listed_peers_are_trusted() {
        assert!(peer_trusted("10.0.0.0/8, ::1", "10.1.2.3"));
        assert!(peer_trusted("*", "203.0.113.7"));
        assert!(!peer_trusted("10.0.0.0/8", "203.0.113.7"));
        assert!(!peer_trusted("10.0.0.0/8", ""));
    }

    #[test]
    fn trusted_hop_counts_across_repeated_header_lines() {
        // Two X-Forwarded-For lines as web::Ctx sees them: joined with "," like gunicorn.
        let joined = Some("203.0.113.7,10.0.0.1, 10.0.0.2");
        assert_eq!(real_value(joined, 1).as_deref(), Some("10.0.0.2"));
        assert_eq!(real_value(joined, 3).as_deref(), Some("203.0.113.7"));
        assert_eq!(real_value(joined, 4), None);
    }

    #[test]
    fn gunicorn_scheme_headers() {
        let d = "127.0.0.1,::1";
        let xfp = [("x-forwarded-proto", "https")];
        assert_eq!(gunicorn_scheme(d, "127.0.0.1", &xfp), Some("https"));
        assert_eq!(
            gunicorn_scheme(d, "::1", &[("x-forwarded-ssl", "on")]),
            Some("https")
        );
        assert_eq!(
            gunicorn_scheme(d, "127.0.0.1", &[("x-forwarded-proto", "HTTPS")]),
            Some("http")
        );
        assert_eq!(gunicorn_scheme(d, "10.0.0.2", &xfp), None);
        // Repeated lines are checked one by one (apply passes the unjoined headers).
        let twice = [
            ("x-forwarded-proto", "https"),
            ("x-forwarded-proto", "https"),
        ];
        assert_eq!(gunicorn_scheme(d, "127.0.0.1", &twice), Some("https"));
        let ssl = [("x-forwarded-protocol", "ssl")];
        assert_eq!(
            gunicorn_scheme("10.0.0.0/8", "10.0.0.2", &ssl),
            Some("https")
        );
        assert_eq!(gunicorn_scheme("*", "203.0.113.9", &xfp), Some("https"));
        assert_eq!(
            gunicorn_scheme(d, "127.0.0.1", &[("x-forwarded-host", "x")]),
            None
        );
    }
}
