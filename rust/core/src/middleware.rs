//! before_request steps from `_register_request_handlers`: FORCE_HTTPS, maintenance mode;
//! plus Basic credentials parsing and Flask-WTF's HTTPS referrer check.

use base64::Engine;
use redis::AsyncCommands;
use serde_json::json;

use crate::pyurl::{urlsplit, urlunsplit};
use crate::web::{Ctx, Resp, Result, render_page};

/// `_trusted_https_redirect_url`.
fn trusted_https_redirect_url(cx: &Ctx) -> Option<String> {
    let origin = urlsplit(std::env::var("HTTPS_ORIGIN").unwrap_or_default().trim());
    if origin.scheme != "https"
        || origin.hostname().is_none()
        || origin.username().is_some()
        || origin.password().is_some()
    {
        return None;
    }
    if !(origin.path.is_empty() || origin.path == "/")
        || !origin.query.is_empty()
        || !origin.fragment.is_empty()
    {
        return None;
    }
    // request.full_path: path + "?" + query (always with the "?").
    let full_path = format!("{}?{}", cx.path, cx.raw_query).replace('\\', "");
    let requested = urlsplit(&full_path);
    if !requested.scheme.is_empty() || !requested.netloc.is_empty() {
        return None;
    }
    let host = urlsplit(&format!("//{}", cx.host)).hostname();
    if host != origin.hostname() {
        return None;
    }
    Some(urlunsplit(
        "https",
        &origin.netloc,
        &requested.path,
        &requested.query,
        "",
    ))
}

pub fn force_https(cx: &Ctx) -> Option<Resp> {
    if std::env::var("FORCE_HTTPS").as_deref() != Ok("true") || cx.scheme == "https" {
        return None;
    }
    match trusted_https_redirect_url(cx) {
        Some(url) => Some(Resp::redirect(&url, 301)),
        None => {
            tracing::warn!("Rejected HTTPS redirect for an untrusted or unconfigured host");
            Some(Resp::json(
                400,
                &json!({"status": "error", "message": "HTTPS redirect is not configured"}),
            ))
        }
    }
}

/// `check_maintenance`.
pub async fn check_maintenance(cx: &mut Ctx) -> Result<Option<Resp>> {
    let p = cx.path.as_str();
    if p.starts_with("/static/")
        || p.starts_with("/admin")
        || p.starts_with("/health")
        || p == "/login"
        || p == "/logout"
        || p.starts_with("/auth/entra/")
    {
        return Ok(None);
    }
    let mut r = cx.app.redis.clone();
    let mode: Option<Vec<u8>> = r.get("hookwise_maintenance_mode").await?;
    if mode.as_deref() != Some(b"true") {
        return Ok(None);
    }
    if p.starts_with("/w/") {
        return Ok(Some(Resp::json(
            503,
            &json!({"status": "error", "message": "Service under maintenance"}),
        )));
    }
    let rid = minijinja::Value::from(cx.request_id.clone());
    Ok(Some(
        render_page(cx, 503, "maintenance.html", vec![("request_id", rid)]).await?,
    ))
}

/// werkzeug `request.authorization` for the Basic scheme: (username, password).
pub fn basic_credentials(cx: &Ctx) -> Option<(String, String)> {
    parse_basic(cx.header("authorization")?)
}

/// werkzeug `Authorization.from_header`: `partition(" ")`, strict base64, UTF-8 (else None),
/// then `partition(":")` (no colon: the whole text is the username, the password is empty).
fn parse_basic(h: &str) -> Option<(String, String)> {
    if h.is_empty() {
        return None;
    }
    let (scheme, rest) = h.split_once(' ').unwrap_or((h, ""));
    if !scheme.eq_ignore_ascii_case("basic") {
        return None;
    }
    // b64decode(validate=True): padding required, non-zero trailing bits accepted.
    const B64: base64::engine::GeneralPurpose = base64::engine::GeneralPurpose::new(
        &base64::alphabet::STANDARD,
        base64::engine::GeneralPurposeConfig::new().with_decode_allow_trailing_bits(true),
    );
    let raw = B64.decode(rest.trim_matches([' ', '\t'])).ok()?;
    let text = String::from_utf8(raw).ok()?;
    let (u, p) = text.split_once(':').unwrap_or((&text, ""));
    Some((u.to_string(), p.to_string()))
}

/// Flask-WTF `WTF_CSRF_SSL_STRICT`: on HTTPS the Referer must be same-origin.
pub fn csrf_referrer_error(cx: &Ctx) -> Option<&'static str> {
    let Some(referrer) = cx.header("referer").filter(|r| !r.is_empty()) else {
        return Some("The referrer header is missing.");
    };
    let a = urlsplit(referrer);
    let b = urlsplit(&format!("https://{}/", cx.host));
    let port = |s: &crate::pyurl::Split| s.port().ok().flatten();
    if a.scheme == b.scheme && a.hostname() == b.hostname() && port(&a) == port(&b) {
        None
    } else {
        Some("The referrer does not match the host.")
    }
}

#[cfg(test)]
mod tests {
    use super::parse_basic;

    #[test]
    fn basic_auth_like_werkzeug_3_1_9() {
        let p = |h| parse_basic(h).map(|(u, p)| format!("{u}|{p}"));
        // Probed with werkzeug 3.1.9 Authorization.from_header.
        assert_eq!(p("Basic").as_deref(), Some("|"));
        assert_eq!(p("Basic ").as_deref(), Some("|"));
        assert_eq!(p("Basic dXNlcg==").as_deref(), Some("user|"));
        assert_eq!(p("basic  dXNlcjpwdzpx").as_deref(), Some("user|pw:q"));
        assert_eq!(p("Basic //79"), None); // not UTF-8
        assert_eq!(p("Basic dXNlcjpwdw"), None); // padding missing
        assert_eq!(p("Bearer dXNlcjpwdw=="), None);
        assert_eq!(p(""), None);
    }
}
