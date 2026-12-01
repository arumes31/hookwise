//! Safe ConnectWise Manage web links derived from deployment configuration (connectwise_urls.py).

use minijinja::value::{Value, ValueKind};

use crate::pyurl::{urlsplit, urlunsplit};

pub const DEFAULT_CW_URL: &str = "https://api-na.myconnectwise.net/v4_6_release/apis/3.0";
const RELEASE_PATH: &str = "/v4_6_release";
const TICKET_PATH: &str = "/services/system_io/Service/fv_sr100_request.rails";

fn web_base_url() -> String {
    let web = std::env::var("CW_WEB_URL").unwrap_or_default();
    let configured = if web.trim().is_empty() {
        std::env::var("CW_URL").unwrap_or_else(|_| DEFAULT_CW_URL.into())
    } else {
        web
    };
    let p = urlsplit(configured.trim());
    if !["http", "https"].contains(&p.scheme.as_str())
        || p.hostname().is_none()
        || p.username().is_some_and(|u| !u.is_empty())
        || p.password().is_some_and(|x| !x.is_empty())
        || !p.query.is_empty()
        || !p.fragment.is_empty()
    {
        return String::new();
    }
    let path = p.path.replace('\\', "/");
    let release = match path.to_lowercase().find(RELEASE_PATH) {
        Some(i) => path[..i + RELEASE_PATH.len()].to_string(),
        None => RELEASE_PATH.to_string(),
    };
    urlunsplit(&p.scheme, &p.netloc, &release, "", "")
}

/// `connectwise_ticket_url(ticket_id)` for any template value.
pub fn ticket_url(ticket: &Value) -> String {
    if ticket.kind() == ValueKind::Bool {
        return String::new();
    }
    ticket_url_str(&crate::templates::py_str(ticket))
}

pub fn ticket_url_str(raw: &str) -> String {
    let n = raw.trim();
    // str.isdecimal() on ASCII: digits only; int() > 0.
    if n.is_empty()
        || !n.chars().all(|c| c.is_ascii_digit())
        || n.len() > 20
        || n.trim_start_matches('0').is_empty()
    {
        return String::new();
    }
    let base = web_base_url();
    if base.is_empty() {
        return String::new();
    }
    format!("{base}{TICKET_PATH}?service_recid={n}")
}

pub fn ticket_url_template() -> String {
    let base = web_base_url();
    if base.is_empty() {
        String::new()
    } else {
        format!("{base}{TICKET_PATH}?service_recid={{ticket_id}}")
    }
}
