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

pub fn apply(cx: &mut Ctx) {
    if std::env::var("USE_PROXY").as_deref() != Ok("true") {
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
