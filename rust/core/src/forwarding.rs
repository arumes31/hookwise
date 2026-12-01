//! Forwarding (customer webhooks) service: validation, evaluation, payload building, staging at
//! ingest, signed pinned-DNS delivery and history (services/customer_webhooks.py), plus the
//! PagerDuty Events v2 adapter (services/pagerduty_events.py).

use std::collections::HashSet;
use std::net::IpAddr;
use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, NaiveDate, NaiveDateTime, NaiveTime, Utc};
use hmac::{Hmac, Mac};
use serde_json::{Map, Value as Json, json};
use sha2::{Digest, Sha256};
use sqlx::PgConnection;

use crate::crypto::{decrypt_string, ensure_encrypted};
use crate::db::{self, Rec};
use crate::models::{new_id, now_naive};
use crate::pyjson::{self, Opts};
use crate::routing::{self, py_str, py_strip, truthy};
use crate::{jsonpath, pyurl};

pub const MAX_ATTEMPTS: i64 = 5;
pub const MAX_TARGETS: usize = 10;
pub const SEVERITY_LEVELS: [&str; 5] = ["informational", "low", "medium", "high", "critical"];
pub const OPEN_INCIDENT_STATUSES: [&str; 3] = ["active", "inprogress", "awaitingaction"];
pub const CLOSED_INCIDENT_STATUSES: [&str; 2] = ["resolved", "redirected"];
pub const TERMINAL_STATUSES: [&str; 3] = ["delivered", "failed", "cancelled"];

/// `json.dumps(x, ensure_ascii=False, separators=(",", ":"))`.
pub const WIRE: Opts = Opts {
    sort_keys: false,
    ensure_ascii: false,
    item_sep: ",",
    key_sep: ":",
    indent: None,
};
/// `json.dumps(x, ensure_ascii=False, indent=2)`.
pub const PRETTY: Opts = Opts {
    sort_keys: false,
    ensure_ascii: false,
    item_sep: ", ",
    key_sep: ": ",
    indent: Some(2),
};
const CANONICAL: Opts = Opts {
    sort_keys: true,
    ensure_ascii: false,
    item_sep: ",",
    key_sep: ":",
    indent: None,
};

/// An error the Python code raises: `ValueError(msg)` (shown to users) or anything else.
#[derive(Debug)]
pub enum FwError {
    Value(String),
    Other(anyhow::Error),
}

impl<E: Into<anyhow::Error>> From<E> for FwError {
    fn from(e: E) -> Self {
        FwError::Other(e.into())
    }
}

pub type FwResult<T> = std::result::Result<T, FwError>;

fn verr<T>(msg: &str) -> FwResult<T> {
    Err(FwError::Value(msg.to_string()))
}

/// `decrypt_string`: every failure is a ValueError.
fn decrypt(token: &str) -> FwResult<String> {
    decrypt_string(token)
        .map_err(|_| FwError::Value("Encrypted secret could not be decrypted".into()))
}

// ---------------------------------------------------------------------------------------------
// URLs and addresses
// ---------------------------------------------------------------------------------------------

/// `urlsplit(url)` plus the ValueErrors Python raises while splitting or reading `.port`.
#[derive(Debug, Clone)]
pub struct Url {
    pub split: pyurl::Split,
    pub hostname: Option<String>,
    pub port: Option<u32>,
    pub username: Option<String>,
    pub password: Option<String>,
}

pub(crate) fn checked_urlsplit(url: &str) -> Result<pyurl::Split, ()> {
    let s = pyurl::urlsplit(url);
    let n = &s.netloc;
    if n.contains('[') != n.contains(']') {
        return Err(());
    }
    // _check_bracketed_host: the bracketed part must be an IPv6 address (or IPvFuture).
    if let Some((_, rest)) = n.split_once('[') {
        let host = rest.split_once(']').map_or(rest, |(h, _)| h);
        let ok = match host.strip_prefix('v') {
            // \Av[a-fA-F0-9]+\..+\z
            Some(f) => f.split_once('.').is_some_and(|(hexd, tail)| {
                !hexd.is_empty()
                    && hexd.chars().all(|c| c.is_ascii_hexdigit())
                    && !tail.is_empty()
                    && !tail.contains('\n')
            }),
            None => host
                .split('%')
                .next()
                .unwrap_or("")
                .parse::<std::net::Ipv6Addr>()
                .is_ok(),
        };
        if !ok {
            return Err(());
        }
    }
    // _checknetloc: NFKC must not introduce URL delimiters.
    if !n.is_ascii() {
        use unicode_normalization::UnicodeNormalization;
        let stripped: String = n
            .chars()
            .filter(|c| !matches!(c, '@' | ':' | '#' | '?'))
            .collect();
        let normalized: String = stripped.nfkc().collect();
        if normalized != stripped && normalized.contains(['/', '?', '#', '@', ':']) {
            return Err(());
        }
    }
    Ok(s)
}

/// `urlsplit(url)` with `.hostname`, `.port` (raising), `.username`, `.password`.
pub(crate) fn parse_url(url: &str) -> Result<Url, ()> {
    let split = checked_urlsplit(url)?;
    let (userinfo, hostinfo) = match split.netloc.rsplit_once('@') {
        Some((u, h)) => (Some(u.to_string()), h.to_string()),
        None => (None, split.netloc.clone()),
    };
    let (username, password) = match &userinfo {
        Some(u) => match u.split_once(':') {
            Some((n, p)) => (Some(n.to_string()), Some(p.to_string())),
            None => (Some(u.clone()), None),
        },
        None => (None, None),
    };
    let (host, port) = if let Some((_, bracketed)) = hostinfo.split_once('[') {
        let (h, rest) = bracketed.split_once(']').unwrap_or((bracketed, ""));
        (
            h.to_string(),
            rest.split_once(':').map_or("", |(_, p)| p).to_string(),
        )
    } else {
        let (h, p) = hostinfo.split_once(':').unwrap_or((&hostinfo, ""));
        (h.to_string(), p.to_string())
    };
    let port = if port.is_empty() {
        None
    } else if port.chars().all(|c| c.is_ascii_digit()) {
        let n: u64 = port.parse().map_err(|_| ())?;
        if n > 65535 {
            return Err(());
        }
        Some(n as u32)
    } else {
        return Err(());
    };
    let hostname = if host.is_empty() {
        None
    } else {
        Some(host.to_lowercase())
    };
    Ok(Url {
        split,
        hostname,
        port,
        username,
        password,
    })
}

/// `urlsplit(url).hostname`, None where urlsplit raises too.
pub fn hostname(url: &str) -> Option<String> {
    checked_urlsplit(url).ok().and_then(|s| s.hostname())
}

fn net_contains(ip: IpAddr, net: &str) -> bool {
    crate::netutil::ip_in_network(ip, net).unwrap_or(false)
}

const V4_PRIVATE: &[&str] = &[
    "0.0.0.0/8",
    "10.0.0.0/8",
    "127.0.0.0/8",
    "169.254.0.0/16",
    "172.16.0.0/12",
    "192.0.0.0/24",
    "192.0.0.170/31",
    "192.0.2.0/24",
    "192.168.0.0/16",
    "198.18.0.0/15",
    "198.51.100.0/24",
    "203.0.113.0/24",
    "240.0.0.0/4",
    "255.255.255.255/32",
];
const V4_PRIVATE_EXCEPTIONS: &[&str] = &["192.0.0.9/32", "192.0.0.10/32"];
const V6_PRIVATE: &[&str] = &[
    "::1/128",
    "::/128",
    "::ffff:0:0/96",
    "64:ff9b:1::/48",
    "100::/64",
    "2001::/23",
    "2001:db8::/32",
    "2002::/16",
    "3fff::/20",
    "fc00::/7",
    "fe80::/10",
];
const V6_PRIVATE_EXCEPTIONS: &[&str] = &[
    "2001:1::1/128",
    "2001:1::2/128",
    "2001:3::/32",
    "2001:4:112::/48",
    "2001:20::/28",
    "2001:30::/28",
];

fn v4_public(ip: std::net::Ipv4Addr) -> bool {
    let a = IpAddr::V4(ip);
    let private = V4_PRIVATE.iter().any(|n| net_contains(a, n))
        && !V4_PRIVATE_EXCEPTIONS.iter().any(|n| net_contains(a, n));
    let global = !net_contains(a, "100.64.0.0/10") && !private;
    global && !net_contains(a, "224.0.0.0/4")
}

/// `_public_address(value)`: Err where `ipaddress.ip_address` raises (not an address).
pub(crate) fn public_address(value: &str) -> Result<bool, ()> {
    if let Ok(v4) = value.parse::<std::net::Ipv4Addr>() {
        return Ok(v4_public(v4));
    }
    // Python accepts a zone id ("fe80::1%eth0"); it does not change the classification.
    let (addr, zone) = value
        .split_once('%')
        .map_or((value, None), |(a, z)| (a, Some(z)));
    if zone == Some("") || addr.contains('%') {
        return Err(());
    }
    let v6: std::net::Ipv6Addr = addr.parse().map_err(|_| ())?;
    if let Some(v4) = v6.to_ipv4_mapped() {
        return Ok(v4_public(v4));
    }
    let a = IpAddr::V6(v6);
    let private = V6_PRIVATE.iter().any(|n| net_contains(a, n))
        && !V6_PRIVATE_EXCEPTIONS.iter().any(|n| net_contains(a, n));
    Ok(!private && !net_contains(a, "ff00::/8") && !net_contains(a, "fec0::/10"))
}

fn has_control(s: &str) -> bool {
    s.chars().any(|c| (c as u32) < 33 || c as u32 == 127)
}

/// `validate_target_url(url)`: only standard HTTPS endpoints on public addresses.
pub fn validate_target_url(url: &str) -> FwResult<()> {
    let parsed = parse_url(url);
    let valid = parsed.as_ref().is_ok_and(|p| {
        p.split.scheme == "https"
            && p.hostname.is_some()
            && p.username.as_deref().unwrap_or("").is_empty()
            && p.password.as_deref().unwrap_or("").is_empty()
            && matches!(p.port, None | Some(443))
            && p.split.fragment.is_empty()
            && url.chars().count() <= 2048
            && !has_control(url)
    });
    if !valid {
        return verr(
            "Die Ziel-URL muss HTTPS mit Port 443 verwenden, ohne Zugangsdaten oder Fragment.",
        );
    }
    let host = parsed.ok().and_then(|p| p.hostname).unwrap_or_default();
    match public_address(&host) {
        Ok(false) => verr("Die Ziel-URL muss auf eine öffentliche Adresse zeigen."),
        _ => Ok(()),
    }
}

/// `validate_target_urls(urls)`; None stands for a value that is not a string.
pub fn validate_target_urls(urls: &[Option<String>]) -> FwResult<Vec<String>> {
    if !(1..=MAX_TARGETS).contains(&urls.len()) || urls.iter().any(Option::is_none) {
        return Err(FwError::Value(format!(
            "Bitte 1 bis {MAX_TARGETS} Ziel-URLs angeben."
        )));
    }
    let urls: Vec<String> = urls.iter().flatten().cloned().collect();
    if urls.iter().collect::<HashSet<_>>().len() != urls.len() {
        return verr("Jede Ziel-URL darf nur einmal vorkommen.");
    }
    for url in &urls {
        validate_target_url(url)?;
    }
    Ok(urls)
}

const PAGERDUTY_HOSTS: [&str; 2] = ["events.pagerduty.com", "events.eu.pagerduty.com"];

/// `validate_pagerduty_url(url)`.
pub fn validate_pagerduty_url(url: &str) -> FwResult<()> {
    let valid = parse_url(url).is_ok_and(|p| {
        p.split.scheme == "https"
            && p.hostname
                .as_deref()
                .is_some_and(|h| PAGERDUTY_HOSTS.contains(&h))
            && matches!(p.port, None | Some(443))
            && p.split.path == "/v2/enqueue"
            && p.username.as_deref().unwrap_or("").is_empty()
            && p.password.as_deref().unwrap_or("").is_empty()
            && p.split.query.is_empty()
            && p.split.fragment.is_empty()
            && !url.contains(['?', '#'])
            && !has_control(url)
    });
    if valid {
        Ok(())
    } else {
        verr(
            "PagerDuty benötigt https://events.pagerduty.com/v2/enqueue oder \
             https://events.eu.pagerduty.com/v2/enqueue ohne Zugangsdaten, Query oder Fragment.",
        )
    }
}

// ---------------------------------------------------------------------------------------------
// Field filters
// ---------------------------------------------------------------------------------------------

fn is_field(seg: &str) -> bool {
    let mut c = seg.chars();
    c.next()
        .is_some_and(|f| f.is_ascii_alphabetic() || f == '_')
        && c.all(|x| x.is_ascii_alphanumeric() || x == '_')
}

/// `validate_score_path(path)`: `$` then `.field`, `[*]` or `[n]` steps, ending in a field.
pub fn validate_score_path(path: &str) -> FwResult<()> {
    let msg = "Score-Feld als JSONPath angeben, z. B. $.score oder $.Results[*].Score.";
    if path.chars().count() > 200 {
        return verr(msg);
    }
    let Some(mut rest) = path.strip_prefix('$') else {
        return verr(msg);
    };
    if rest.is_empty() {
        return verr(msg);
    }
    let mut last_is_field = false;
    while !rest.is_empty() {
        if let Some(r) = rest.strip_prefix('.') {
            let end = r.find(['.', '[']).unwrap_or(r.len());
            if !is_field(&r[..end]) {
                return verr(msg);
            }
            rest = &r[end..];
            last_is_field = true;
        } else if let Some(r) = rest.strip_prefix('[') {
            let Some(end) = r.find(']') else {
                return verr(msg);
            };
            let inner = &r[..end];
            if !(inner == "*"
                || (1..=5).contains(&inner.len()) && inner.bytes().all(|b| b.is_ascii_digit()))
            {
                return verr(msg);
            }
            rest = &r[end + 1..];
            last_is_field = false;
        } else {
            return verr(msg);
        }
    }
    if !last_is_field {
        return verr("Der Score-Pfad muss mit einem Feldnamen enden.");
    }
    Ok(())
}

/// `numeric_score(value)` for a JSON value.
pub fn numeric_score(value: &Json) -> Option<f64> {
    let n = match value {
        Json::Number(n) => {
            let text = pyjson::number(n);
            if text.contains(['.', 'e', 'E', 'I', 'N']) {
                text.parse::<f64>().ok().or_else(|| n.as_f64())
            } else {
                // float(int) raises OverflowError past f64 range.
                text.parse::<f64>().ok().filter(|f| f.is_finite())
            }
        }
        Json::String(s) => crate::pyint::parse_float(s),
        _ => None,
    }?;
    (n.is_finite() && n >= 0.0).then_some(n)
}

/// `normalize_severity(value)`.
pub fn normalize_severity(value: Option<&Json>) -> Option<&'static str> {
    let Some(Json::String(s)) = value else {
        return None;
    };
    let n = py_strip(s).to_lowercase();
    let n = if n == "info" {
        "informational".to_string()
    } else {
        n
    };
    SEVERITY_LEVELS.iter().find(|l| **l == n).copied()
}

/// `validate_severity_filter(path, minimum)`.
pub fn validate_severity_filter(path: &str, minimum: &str) -> FwResult<(String, &'static str)> {
    let Some(normalized) = normalize_severity(Some(&Json::String(minimum.to_string()))) else {
        return verr(
            "Mindest-Schweregrad: informational, low, medium, high oder critical auswählen.",
        );
    };
    let path = py_strip(path).to_string();
    if !path.is_empty() && validate_score_path(&path).is_err() {
        return verr(
            "Schweregrad-Feld als JSONPath angeben, z. B. $.Results[*].Severity oder $.severity.",
        );
    }
    Ok((path, normalized))
}

/// `normalize_incident_status(value)`.
pub fn normalize_incident_status(value: Option<&Json>) -> Option<&'static str> {
    let Some(Json::String(s)) = value else {
        return None;
    };
    let n = py_strip(s).to_lowercase();
    OPEN_INCIDENT_STATUSES
        .iter()
        .chain(CLOSED_INCIDENT_STATUSES.iter())
        .find(|l| **l == n)
        .copied()
}

/// `validate_status_filter(path)`.
pub fn validate_status_filter(path: &str) -> FwResult<String> {
    let path = py_strip(path).to_string();
    if !path.is_empty() && validate_score_path(&path).is_err() {
        return verr("Status-Feld als JSONPath angeben, z. B. $.Results[*].Status oder $.status.");
    }
    Ok(path)
}

// ---------------------------------------------------------------------------------------------
// The connector row
// ---------------------------------------------------------------------------------------------

/// A `customer_webhook` row as the service mutates it (encrypted columns stay ciphertext).
#[derive(Debug, Clone, Default)]
pub struct Hook {
    /// None until the INSERT of a new connector.
    pub id: Option<String>,
    pub name: Option<String>,
    pub comment: Option<String>,
    pub config_id: Option<String>,
    pub company_id: Option<String>,
    pub target_url: Option<String>,
    pub additional_urls: Option<String>,
    pub score_path: Option<String>,
    pub minimum_score: Option<f64>,
    pub severity_path: Option<String>,
    pub minimum_severity: Option<String>,
    pub status_path: Option<String>,
    pub bearer_token: Option<String>,
    pub signing_secret: Option<String>,
    pub payload_format: Option<String>,
    pub pagerduty_routing_key: Option<String>,
    pub is_enabled: Option<bool>,
    pub destination_generation: Option<i64>,
    pub created_at: Option<NaiveDateTime>,
}

fn opt_s(r: &Rec, k: &str) -> Option<String> {
    r.s(k).map(str::to_string)
}

impl Hook {
    pub fn from_rec(r: &Rec) -> Hook {
        Hook {
            id: opt_s(r, "id"),
            name: opt_s(r, "name"),
            comment: opt_s(r, "comment"),
            config_id: opt_s(r, "config_id"),
            company_id: opt_s(r, "company_id"),
            target_url: opt_s(r, "target_url"),
            additional_urls: opt_s(r, "additional_urls"),
            score_path: opt_s(r, "score_path"),
            minimum_score: r.f("minimum_score"),
            severity_path: opt_s(r, "severity_path"),
            minimum_severity: opt_s(r, "minimum_severity"),
            status_path: opt_s(r, "status_path"),
            bearer_token: opt_s(r, "bearer_token"),
            signing_secret: opt_s(r, "signing_secret"),
            payload_format: opt_s(r, "payload_format"),
            pagerduty_routing_key: opt_s(r, "pagerduty_routing_key"),
            is_enabled: r.opt_b("is_enabled"),
            destination_generation: r.i("destination_generation"),
            created_at: match r.get("created_at") {
                db::Cell::Ts(t) => Some(*t),
                _ => None,
            },
        }
    }
    fn s(v: &Option<String>) -> &str {
        v.as_deref().unwrap_or("")
    }
    pub fn id_str(&self) -> &str {
        Self::s(&self.id)
    }
    pub fn company(&self) -> &str {
        Self::s(&self.company_id)
    }
    pub fn config(&self) -> &str {
        Self::s(&self.config_id)
    }
    pub fn score_path(&self) -> &str {
        Self::s(&self.score_path)
    }
    pub fn severity_path(&self) -> &str {
        Self::s(&self.severity_path)
    }
    pub fn status_path(&self) -> &str {
        Self::s(&self.status_path)
    }
    pub fn is_pagerduty(&self) -> bool {
        self.payload_format.as_deref() == Some("pagerduty")
    }
}

pub async fn load_hook(
    db: impl sqlx::PgExecutor<'_>,
    id: &str,
    for_update: bool,
) -> sqlx::Result<Option<Rec>> {
    let sql = if for_update {
        "SELECT * FROM customer_webhook WHERE id = $1 FOR UPDATE"
    } else {
        "SELECT * FROM customer_webhook WHERE id = $1"
    };
    db::one(db, sqlx::query(sql).bind(id)).await
}

pub async fn load_config(db: impl sqlx::PgExecutor<'_>, id: &str) -> sqlx::Result<Option<Rec>> {
    db::one(
        db,
        sqlx::query("SELECT * FROM webhook_config WHERE id = $1").bind(id),
    )
    .await
}

/// `destination_urls(webhook)`.
pub fn destination_urls(hook: &Hook) -> FwResult<Vec<String>> {
    let additional: Vec<Option<String>> =
        match hook.additional_urls.as_deref().filter(|a| !a.is_empty()) {
            Some(a) => match pyjson::loads(&decrypt(a)?) {
                Ok(Json::Array(items)) => items
                    .into_iter()
                    .map(|i| {
                        if let Json::String(s) = i {
                            Some(s)
                        } else {
                            None
                        }
                    })
                    .collect(),
                Ok(_) => return verr("Ungültige Ziel-URLs."),
                Err(_) => return verr("Ungültige Ziel-URLs (JSON)."),
            },
            None => Vec::new(),
        };
    let first = match hook.target_url.as_deref() {
        Some(t) => Some(decrypt(t)?),
        None => None,
    };
    let mut urls = vec![first];
    urls.extend(additional);
    validate_target_urls(&urls)
}

async fn cancel_pending(tx: &mut PgConnection, hook: &Hook) -> sqlx::Result<()> {
    // `webhook_id = NULL` matches nothing for a connector that is not inserted yet.
    sqlx::query("UPDATE customer_webhook_delivery SET status = 'cancelled', payload = '{}', completed_at = $1 WHERE webhook_id = $2 AND status IN ('pending', 'sending')")
        .bind(now_naive())
        .bind(hook.id.as_deref())
        .execute(&mut *tx)
        .await?;
    Ok(())
}

fn bump(hook: &mut Hook) {
    hook.destination_generation = Some(hook.destination_generation.unwrap_or(1) + 1);
}

fn encrypted(v: Option<String>) -> FwResult<Option<String>> {
    Ok(match v.filter(|s| !s.is_empty()) {
        Some(s) => Some(ensure_encrypted(&s)?),
        None => None,
    })
}

/// `set_destination(webhook, urls, credentials, drop_replayed=...)`; credentials in order.
pub async fn set_destination(
    tx: &mut PgConnection,
    hook: &mut Hook,
    urls: &[String],
    credentials: Vec<(&str, Option<String>)>,
    drop_replayed: bool,
) -> FwResult<()> {
    let mut creds: Vec<(&str, Option<String>)> = Vec::new();
    for (k, v) in credentials {
        creds.push((k, encrypted(v)?));
    }
    let urls = validate_target_urls(&urls.iter().cloned().map(Some).collect::<Vec<_>>())?;
    let has_target = hook.target_url.as_deref().is_some_and(|t| !t.is_empty());
    let changed = has_target && destination_urls(hook)? != urls;
    let old_key = match hook
        .pagerduty_routing_key
        .as_deref()
        .filter(|k| !k.is_empty())
    {
        Some(k) => Some(decrypt(k)?),
        None => None,
    };
    let key_changed = match creds.iter().find(|(k, _)| *k == "pagerduty_routing_key") {
        Some((_, submitted)) if has_target => {
            let new = match submitted {
                Some(s) => Some(decrypt(s)?),
                None => None,
            };
            old_key != new
        }
        _ => false,
    };
    if changed {
        for field in ["bearer_token", "signing_secret", "pagerduty_routing_key"] {
            let old = match field {
                "bearer_token" => hook.bearer_token.take(),
                "signing_secret" => hook.signing_secret.take(),
                _ => hook.pagerduty_routing_key.take(),
            };
            if drop_replayed
                && let Some(old) = old.filter(|o| !o.is_empty())
                && let Some(entry) = creds.iter_mut().find(|(k, v)| *k == field && v.is_some())
                && decrypt(&old)? == decrypt(entry.1.as_deref().unwrap_or(""))?
            {
                entry.1 = None;
            }
        }
    }
    if changed || key_changed {
        hook.destination_generation = Some(hook.destination_generation.unwrap_or(0) + 1);
        cancel_pending(tx, hook).await?;
    }
    hook.target_url = Some(ensure_encrypted(&urls[0])?);
    hook.additional_urls = if urls.len() > 1 {
        let rest: Vec<Json> = urls[1..].iter().map(|u| Json::String(u.clone())).collect();
        Some(ensure_encrypted(&pyjson::dumps(
            &Json::Array(rest),
            pyjson::DUMPS,
        ))?)
    } else {
        None
    };
    for (field, value) in creds {
        match field {
            "bearer_token" => hook.bearer_token = value,
            "signing_secret" => hook.signing_secret = value,
            _ => hook.pagerduty_routing_key = value,
        }
    }
    Ok(())
}

fn routing_key_ok(k: &str) -> bool {
    k.len() == 32 && k.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// `set_payload_format(webhook, payload_format, routing_key, clear=...)`.
pub async fn set_payload_format(
    tx: &mut PgConnection,
    hook: &mut Hook,
    payload_format: &str,
    routing_key: Option<&str>,
    clear: bool,
) -> FwResult<()> {
    if payload_format != "hookwise" && payload_format != "pagerduty" {
        return verr("Ungültiges Webhook-Format.");
    }
    let mut key = if clear {
        None
    } else {
        hook.pagerduty_routing_key.clone()
    };
    if let Some(rk) = routing_key.filter(|r| !r.is_empty()) {
        if !routing_key_ok(rk) {
            return verr("Der PagerDuty Integration Key muss 32 Buchstaben/Ziffern enthalten.");
        }
        key = Some(ensure_encrypted(rk)?);
    }
    if payload_format == "pagerduty" {
        for url in destination_urls(hook)? {
            validate_pagerduty_url(&url)?;
        }
        let Some(k) = key.as_deref().filter(|k| !k.is_empty()) else {
            return verr(
                "Für PagerDuty ist ein Integration Key erforderlich (kein REST-API-Token).",
            );
        };
        if !routing_key_ok(&decrypt(k)?) {
            return verr("Der gespeicherte PagerDuty Integration Key ist ungültig.");
        }
    } else {
        key = None;
    }
    let old_format = hook
        .payload_format
        .clone()
        .filter(|f| !f.is_empty())
        .unwrap_or_else(|| "hookwise".into());
    let old_key = match hook
        .pagerduty_routing_key
        .as_deref()
        .filter(|k| !k.is_empty())
    {
        Some(k) => Some(decrypt(k)?),
        None => None,
    };
    let new_key = match key.as_deref().filter(|k| !k.is_empty()) {
        Some(k) => Some(decrypt(k)?),
        None => None,
    };
    if old_format != payload_format || old_key != new_key {
        bump(hook);
        cancel_pending(tx, hook).await?;
    }
    hook.payload_format = Some(payload_format.to_string());
    hook.pagerduty_routing_key = match key.filter(|k| !k.is_empty()) {
        Some(k) => Some(ensure_encrypted(&k)?),
        None => None,
    };
    Ok(())
}

/// `set_severity_filter(webhook, path, minimum)`.
pub async fn set_severity_filter(
    tx: &mut PgConnection,
    hook: &mut Hook,
    path: &str,
    minimum: &str,
) -> FwResult<()> {
    let (path, minimum) = validate_severity_filter(path, minimum)?;
    let current_min = hook
        .minimum_severity
        .clone()
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| "high".into());
    if hook.severity_path() != path || current_min != minimum {
        bump(hook);
        cancel_pending(tx, hook).await?;
    }
    hook.severity_path = Some(path);
    hook.minimum_severity = Some(minimum.to_string());
    Ok(())
}

/// `set_status_filter(webhook, path)`.
pub async fn set_status_filter(tx: &mut PgConnection, hook: &mut Hook, path: &str) -> FwResult<()> {
    let path = validate_status_filter(path)?;
    if hook.status_path() != path {
        bump(hook);
        cancel_pending(tx, hook).await?;
    }
    hook.status_path = Some(path);
    Ok(())
}

/// The INSERT (new connector, id and created_at assigned here) or UPDATE of `session.flush()`.
pub async fn save_hook(tx: &mut PgConnection, hook: &mut Hook) -> sqlx::Result<()> {
    let insert = hook.id.is_none();
    if insert {
        hook.id = Some(new_id());
        hook.created_at = Some(now_naive());
    }
    let sql = if insert {
        "INSERT INTO customer_webhook (id, name, comment, config_id, company_id, target_url, additional_urls, score_path, minimum_score, \
         severity_path, minimum_severity, status_path, bearer_token, signing_secret, payload_format, pagerduty_routing_key, is_enabled, \
         destination_generation, created_at) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19)"
    } else {
        "UPDATE customer_webhook SET name = $2, comment = $3, config_id = $4, company_id = $5, target_url = $6, additional_urls = $7, \
         score_path = $8, minimum_score = $9, severity_path = $10, minimum_severity = $11, status_path = $12, bearer_token = $13, \
         signing_secret = $14, payload_format = $15, pagerduty_routing_key = $16, is_enabled = $17, destination_generation = $18, \
         created_at = $19 WHERE id = $1"
    };
    sqlx::query(sql)
        .bind(&hook.id)
        .bind(&hook.name)
        .bind(&hook.comment)
        .bind(&hook.config_id)
        .bind(&hook.company_id)
        .bind(&hook.target_url)
        .bind(&hook.additional_urls)
        .bind(&hook.score_path)
        .bind(hook.minimum_score)
        .bind(hook.severity_path.clone().unwrap_or_default())
        .bind(
            hook.minimum_severity
                .clone()
                .unwrap_or_else(|| "high".into()),
        )
        .bind(hook.status_path.clone().unwrap_or_default())
        .bind(&hook.bearer_token)
        .bind(&hook.signing_secret)
        .bind(
            hook.payload_format
                .clone()
                .unwrap_or_else(|| "hookwise".into()),
        )
        .bind(&hook.pagerduty_routing_key)
        .bind(hook.is_enabled.unwrap_or(true))
        .bind(hook.destination_generation.unwrap_or(1) as i32)
        .bind(hook.created_at)
        .execute(&mut *tx)
        .await?;
    Ok(())
}

/// `delete_delivery_history(log_ids)`: explicit log deletion also removes alert copies.
pub async fn delete_delivery_history(
    db: impl sqlx::PgExecutor<'_>,
    log_ids: Option<&[String]>,
) -> sqlx::Result<u64> {
    let r = match log_ids {
        Some(ids) => {
            sqlx::query("DELETE FROM customer_webhook_delivery WHERE log_id = ANY($1)")
                .bind(ids)
                .execute(db)
                .await?
        }
        None => {
            sqlx::query("DELETE FROM customer_webhook_delivery")
                .execute(db)
                .await?
        }
    };
    Ok(r.rows_affected())
}

// ---------------------------------------------------------------------------------------------
// Evaluation
// ---------------------------------------------------------------------------------------------

const SENSITIVE_KEY_PARTS: [&str; 7] = [
    "password",
    "secret",
    "token",
    "key",
    "auth",
    "authorization",
    "bearer",
];

/// `is_sensitive_key(key)`.
pub fn is_sensitive_key(key: &str) -> bool {
    let lowered = key.to_lowercase();
    SENSITIVE_KEY_PARTS.iter().any(|p| lowered.contains(p))
}

const FORWARD_REDACTED_KEYS: [&str; 4] =
    ["cookie", "set-cookie", "postexecutionresults", "headers"];
const FORWARD_MAX_DEPTH: usize = 64;

/// `_sanitized_alert(data)`.
pub fn sanitized_alert(data: &Json) -> Json {
    sanitize(data, 0)
}

fn sanitize(data: &Json, depth: usize) -> Json {
    match data {
        Json::Array(_) | Json::Object(_) if depth >= FORWARD_MAX_DEPTH => json!("***"),
        Json::Array(a) => Json::Array(a.iter().map(|i| sanitize(i, depth + 1)).collect()),
        Json::Object(m) => Json::Object(
            m.iter()
                .map(|(k, v)| {
                    let lowered = k.to_lowercase();
                    let hide = is_sensitive_key(k)
                        || lowered.starts_with("x-ms-client-principal")
                        || FORWARD_REDACTED_KEYS.contains(&lowered.as_str());
                    (
                        k.clone(),
                        if hide {
                            json!("***")
                        } else {
                            sanitize(v, depth + 1)
                        },
                    )
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

/// `ForwardingEvaluation`.
#[derive(Debug, Clone)]
pub struct Evaluation {
    pub eligible: bool,
    pub code: String,
    pub message: String,
    pub company_id: Option<String>,
    pub matches: Vec<(Option<f64>, Json)>,
    pub targets: Vec<String>,
}

impl Evaluation {
    fn blocked(code: &str, message: &str, company: Option<&str>) -> Evaluation {
        Evaluation {
            eligible: false,
            code: code.into(),
            message: message.into(),
            company_id: company.map(str::to_string),
            matches: vec![],
            targets: vec![],
        }
    }
    /// The dataclass as the test template reads it.
    pub fn value(&self) -> minijinja::Value {
        minijinja::Value::from_serialize(
            json!({"eligible": self.eligible, "code": self.code, "message": self.message, "company_id": self.company_id}),
        )
    }
}

/// `tasks.is_in_maintenance(config)` for the stored `maintenance_windows` text.
pub fn is_in_maintenance(raw: Option<&str>, now: DateTime<Utc>) -> bool {
    let Some(raw) = raw.filter(|r| !r.is_empty()) else {
        return false;
    };
    let Ok(windows) = pyjson::loads(raw) else {
        return false;
    };
    // Iterating anything but a list of objects raises inside the try: no window is active.
    let Json::Array(windows) = windows else {
        return false;
    };
    for w in &windows {
        let Json::Object(w) = w else { return false };
        match window_active(w, now) {
            Ok(true) => return true,
            Ok(false) => {}
            Err(()) => return false,
        }
    }
    false
}

/// `_is_window_active`; Err where Python raises past its own handlers.
fn window_active(w: &Map<String, Json>, now: DateTime<Utc>) -> Result<bool, ()> {
    let w_type = w.get("type").cloned().unwrap_or(json!("once"));
    let (Some(start), Some(end)) = (
        w.get("start").filter(|v| truthy(v)),
        w.get("end").filter(|v| truthy(v)),
    ) else {
        return Ok(false);
    };
    match w_type.as_str() {
        Some("once") => {
            let (Json::String(s), Json::String(e)) = (start, end) else {
                return Err(());
            };
            let parse = |t: &str| fromisoformat(&t.replace('Z', "+00:00"));
            Ok(match (parse(s), parse(e)) {
                (Ok((s, Some(so))), Ok((e, Some(eo)))) => {
                    let (s, e) = (
                        s - chrono::Duration::seconds(so),
                        e - chrono::Duration::seconds(eo),
                    );
                    s <= now.naive_utc() && now.naive_utc() <= e
                }
                _ => false,
            })
        }
        Some(t @ ("daily" | "weekly")) => {
            if t == "weekly" {
                let day = now.format("%a").to_string();
                let listed = match w.get("days") {
                    None => false,
                    Some(Json::Array(a)) => a.iter().any(|d| d.as_str() == Some(&day)),
                    Some(Json::String(s)) => s.contains(&day),
                    Some(Json::Object(m)) => m.contains_key(&day),
                    Some(_) => return Err(()),
                };
                if !listed {
                    return Ok(false);
                }
            }
            let (Json::String(s), Json::String(e)) = (start, end) else {
                return Ok(false);
            };
            let hm = |t: &str| -> Option<NaiveTime> {
                let parts: Vec<&str> = t.split(':').collect();
                let [h, m] = parts[..] else { return None };
                let (h, m) = (crate::pyint::parse_int(h)?, crate::pyint::parse_int(m)?);
                NaiveTime::from_hms_opt(u32::try_from(h).ok()?, u32::try_from(m).ok()?, 0)
            };
            let (Some(st), Some(et)) = (hm(s), hm(e)) else {
                return Ok(false);
            };
            let t = now.time();
            Ok(if st < et {
                st <= t && t <= et
            } else {
                t >= st || t <= et
            })
        }
        _ => Ok(false),
    }
}

/// `datetime.fromisoformat` for the common ISO 8601 shapes: (naive local time, UTC offset s).
/// shortcut: no week dates or ordinal dates; upgrade if stored windows use them.
pub(crate) fn fromisoformat(s: &str) -> Result<(NaiveDateTime, Option<i64>), ()> {
    let b: Vec<char> = s.chars().collect();
    let digits = |from: usize, n: usize| -> Result<u32, ()> {
        let t: String = b.get(from..from + n).ok_or(())?.iter().collect();
        if t.chars().all(|c| c.is_ascii_digit()) {
            t.parse().map_err(|_| ())
        } else {
            Err(())
        }
    };
    let (date, mut i) = if b.get(4) == Some(&'-') {
        (
            NaiveDate::from_ymd_opt(digits(0, 4)? as i32, digits(5, 2)?, digits(8, 2)?).ok_or(())?,
            10,
        )
    } else {
        (
            NaiveDate::from_ymd_opt(digits(0, 4)? as i32, digits(4, 2)?, digits(6, 2)?).ok_or(())?,
            8,
        )
    };
    if i == b.len() {
        return Ok((date.and_hms_opt(0, 0, 0).ok_or(())?, None));
    }
    i += 1; // any single separator character
    let h = digits(i, 2)?;
    i += 2;
    let (mut m, mut sec, mut micro) = (0, 0, 0);
    let extended = b.get(i) == Some(&':');
    let field = |i: &mut usize| -> Result<Option<u32>, ()> {
        if extended {
            if b.get(*i) != Some(&':') {
                return Ok(None);
            }
            *i += 1;
        } else if !b.get(*i).is_some_and(|c| c.is_ascii_digit()) {
            return Ok(None);
        }
        let v = digits(*i, 2)?;
        *i += 2;
        Ok(Some(v))
    };
    if let Some(v) = field(&mut i)? {
        m = v;
        if let Some(v) = field(&mut i)? {
            sec = v;
            if matches!(b.get(i), Some('.' | ',')) {
                i += 1;
                let start = i;
                while b.get(i).is_some_and(|c| c.is_ascii_digit()) {
                    i += 1;
                }
                if i == start {
                    return Err(());
                }
                let frac: String = b[start..i.min(start + 6)].iter().collect();
                micro = format!("{frac:0<6}").parse().map_err(|_| ())?;
            }
        }
    }
    let time = NaiveTime::from_hms_micro_opt(h, m, sec, micro).ok_or(())?;
    let offset = if i == b.len() {
        None
    } else {
        let sign = match b[i] {
            '+' => 1,
            '-' => -1,
            _ => return Err(()),
        };
        i += 1;
        let oh = digits(i, 2)? as i64;
        i += 2;
        if b.get(i) == Some(&':') {
            i += 1;
        }
        let om = if i < b.len() { digits(i, 2)? as i64 } else { 0 };
        if i < b.len() {
            i += 2;
        }
        if i != b.len() || oh >= 24 || om >= 60 {
            return Err(());
        }
        Some(sign * (oh * 3600 + om * 60))
    };
    Ok((date.and_time(time), offset))
}

/// `normalize_tenant_match_value(value)` (services/tenant_mappings.py).
pub fn normalize_tenant_match_value(value: &str) -> String {
    crate::views::tenantmap::normalize_tenant_match_value(Some(value))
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

/// `_global_mapping_for_tenant(tenant, mappings)`: (company_id) of the unique explicit match.
pub fn global_mapping_for_tenant(tenant: &str, mappings: &[(String, String)]) -> Option<String> {
    let t = normalize_tenant_match_value(tenant);
    if t.is_empty() {
        return None;
    }
    let wild = |v: &str| v.contains(['*', '?']);
    let unique = |ms: &[&(String, String)]| {
        ms.iter()
            .map(|(_, c)| py_strip(c).to_string())
            .collect::<HashSet<_>>()
            .len()
            == 1
    };
    let exact: Vec<&(String, String)> = mappings
        .iter()
        .filter(|(v, _)| !wild(v) && normalize_tenant_match_value(v) == t)
        .collect();
    if !exact.is_empty() {
        if unique(&exact) {
            return Some(exact[0].1.clone());
        }
        tracing::error!("Ambiguous exact TenantMap entries for normalized tenant {t}");
        return None;
    }
    let wildcard: Vec<&(String, String)> = mappings
        .iter()
        .filter(|(v, _)| wild(v) && fnmatchcase(&t, &normalize_tenant_match_value(v)))
        .collect();
    if wildcard.is_empty() {
        return None;
    }
    if !unique(&wildcard) {
        tracing::error!("Ambiguous wildcard TenantMap entries for normalized tenant {t}");
        return None;
    }
    let key = |v: &str| {
        (
            v.matches(['*', '?']).count() as i64,
            -(v.chars().count() as i64),
        )
    };
    let mut best = wildcard[0];
    for m in &wildcard[1..] {
        if key(&m.0) < key(&best.0) {
            best = m;
        }
    }
    Some(best.1.clone())
}

fn cw_company(name: &str) -> Option<String> {
    // re.search(r"#CW-?(\w+)", name)
    let word = |c: char| c.is_alphanumeric() || c == '_';
    let mut rest = name;
    while let Some(i) = rest.find("#CW") {
        let after = &rest[i + 3..];
        for candidate in [after.strip_prefix('-'), Some(after)].into_iter().flatten() {
            let w: String = candidate.chars().take_while(|c| word(*c)).collect();
            if !w.is_empty() {
                return Some(w);
            }
        }
        rest = &rest[i + 1..];
    }
    None
}

fn routing_config(config: &Rec) -> routing::RoutingConfig {
    routing::RoutingConfig {
        json_mapping: opt_s(config, "json_mapping"),
        routing_rules: opt_s(config, "routing_rules"),
        trigger_field: opt_s(config, "trigger_field"),
        open_value: opt_s(config, "open_value"),
        close_value: opt_s(config, "close_value"),
        ticket_prefix: opt_s(config, "ticket_prefix"),
    }
}

/// `_company_resolution(config, data)`: (company, reason).
async fn company_resolution(
    conn: &mut PgConnection,
    config: &Rec,
    data: &Json,
) -> anyhow::Result<(Option<String>, &'static str)> {
    let decision = routing::evaluate_routing(data, &routing_config(config));
    // resolve_monitor_name calls data.get(): a non-object payload raises AttributeError in
    // evaluate_routing (unless a summary is mapped) and again below.
    let attribute_error = || {
        anyhow::anyhow!(
            "AttributeError: '{}' object has no attribute 'get'",
            if data.is_array() { "list" } else { "object" }
        )
    };
    if !data.is_object() && !decision.values.get("summary").is_some_and(truthy) {
        return Err(attribute_error());
    }
    if decision.values.get("drop").is_some_and(truthy) {
        return Ok((None, "routing_drop"));
    }
    if decision.alert_type == "UP" {
        return Ok((None, "recovery"));
    }
    if !data.is_object() {
        return Err(attribute_error());
    }
    let mut company: Option<String> = decision
        .values
        .get("customer_id")
        .filter(|v| truthy(v))
        .map(py_str);
    if company.is_none() {
        company = cw_company(&routing::resolve_monitor_name(data));
    }
    if company.is_none() && config.b("global_routing_enabled") {
        let mut tenant: Option<&Json> = None;
        for field in ["Tenant", "tenant", "tenantId", "TenantId"] {
            let v = jsonpath::resolve(data, &format!("$.{field}"))
                .filter(|v| truthy(v))
                .or_else(|| {
                    jsonpath::resolve(data, &format!("$.TaskInfo.{field}")).filter(|v| truthy(v))
                });
            if v.is_some() {
                tenant = v;
                break;
            }
        }
        let rows = sqlx::query_as::<_, (String, String)>(
            "SELECT tenant_value, company_id FROM global_mapping",
        )
        .fetch_all(&mut *conn)
        .await?;
        match global_mapping_for_tenant(&tenant.map(py_str).unwrap_or_default(), &rows) {
            None => return Ok((None, "tenant_unmapped")),
            Some(c) => company = Some(c).filter(|c| !c.is_empty()),
        }
    }
    if company.is_none() {
        company = config
            .s("customer_id_default")
            .filter(|c| !c.is_empty())
            .map(str::to_string)
            .or_else(|| {
                std::env::var("CW_DEFAULT_COMPANY_ID")
                    .ok()
                    .filter(|c| !c.is_empty())
            });
    }
    Ok(match company {
        Some(c) => (
            Some(py_strip(&c).to_string()).filter(|c| !c.is_empty()),
            "resolved",
        ),
        None => (None, "tenant_unmapped"),
    })
}

/// Pick the matches whose alert object is one of `keep` (Python compares `id(alert)`).
fn joint<'a>(
    matched: Vec<(Option<f64>, &'a Json)>,
    keep: &[&'a Json],
) -> Vec<(Option<f64>, &'a Json)> {
    matched
        .into_iter()
        .filter(|(_, a)| keep.iter().any(|k| std::ptr::eq(*k, *a)))
        .collect()
}

/// `evaluate_customer_webhook(webhook, data)`: no network calls, no writes.
pub async fn evaluate_customer_webhook(
    conn: &mut PgConnection,
    hook: &Hook,
    data: &Json,
) -> anyhow::Result<Evaluation> {
    let config = load_config(&mut *conn, hook.config()).await?;
    if hook.is_enabled != Some(true) {
        return Ok(Evaluation::blocked(
            "connector_disabled",
            "Der Forwarding-Connector ist pausiert.",
            None,
        ));
    }
    let Some(config) = config.filter(|c| c.b("is_enabled")) else {
        return Ok(Evaluation::blocked(
            "endpoint_disabled",
            "Der Quell-Endpoint fehlt oder ist pausiert.",
            None,
        ));
    };
    if config.b("archived_at") {
        return Ok(Evaluation::blocked(
            "archived",
            "Der Quell-Endpoint ist archiviert.",
            None,
        ));
    }
    if config.b("is_draft") {
        return Ok(Evaluation::blocked(
            "draft",
            "Der Quell-Endpoint ist ein Entwurf.",
            None,
        ));
    }
    if !config.b("forwarding_enabled") {
        return Ok(Evaluation::blocked(
            "forwarding_disabled",
            "Forwarding ist im Quell-Endpoint deaktiviert.",
            None,
        ));
    }
    if is_in_maintenance(config.s("maintenance_windows"), Utc::now()) {
        return Ok(Evaluation::blocked(
            "maintenance",
            "Für den Quell-Endpoint ist ein Wartungsfenster aktiv.",
            None,
        ));
    }
    let (company_id, reason) = company_resolution(conn, &config, data).await?;
    if reason == "routing_drop" {
        return Ok(Evaluation::blocked(
            reason,
            "Eine Routing-Regel verwirft diesen Alarm.",
            None,
        ));
    }
    if reason == "recovery" {
        return Ok(Evaluation::blocked(
            reason,
            "Der Endpoint erkennt diese Meldung als Entwarnung (Recovery).",
            None,
        ));
    }
    let Some(company_id) = company_id else {
        return Ok(Evaluation::blocked(
            "tenant_unmapped",
            "Keine eindeutige Kundenzuordnung. TenantMap und Endpoint-Routing prüfen.",
            None,
        ));
    };
    let company = Some(company_id.as_str());
    if hook.company() != company_id {
        return Ok(Evaluation::blocked(
            "company_mismatch",
            "Der ermittelte Kunde stimmt nicht mit dem Connector überein.",
            company,
        ));
    }
    let targets = match destination_check(hook) {
        Ok(Ok(t)) => t,
        Ok(Err(blocked)) => {
            return Ok(Evaluation {
                company_id: Some(company_id),
                ..blocked
            });
        }
        Err(_) => {
            return Ok(Evaluation::blocked(
                "invalid_destinations",
                "Gespeicherte Ziel-URLs sind ungültig oder nicht entschlüsselbar.",
                company,
            ));
        }
    };
    let mut matched: Vec<(Option<f64>, &Json)>;
    if !hook.score_path().is_empty() {
        if validate_score_path(hook.score_path()).is_err() {
            return Ok(Evaluation::blocked(
                "invalid_score_path",
                "Der gespeicherte Score-Pfad ist ungültig.",
                company,
            ));
        }
        let found = jsonpath::find(
            &jsonpath::parse(hook.score_path()).map_err(anyhow::Error::msg)?,
            data,
        )
        .map_err(anyhow::Error::msg)?;
        if found.is_empty() {
            return Ok(Evaluation::blocked(
                "score_missing",
                "Das konfigurierte Score-Feld fehlt. CIPP-Severity ist kein numerischer Score; für Meldungen ohne Score den Score-Filter deaktivieren.",
                company,
            ));
        }
        let numeric: Vec<(Option<f64>, &Json)> = found
            .iter()
            .filter_map(|m| m.context_value().map(|c| (numeric_score(m.value), c)))
            .collect();
        if !numeric.iter().any(|(s, _)| s.is_some()) {
            return Ok(Evaluation::blocked(
                "score_invalid",
                "Die gefundenen Score-Werte sind nicht numerisch (z. B. Severity).",
                company,
            ));
        }
        let minimum = hook.minimum_score.unwrap_or(0.0);
        matched = numeric
            .into_iter()
            .filter(|(s, _)| s.is_some_and(|s| s >= minimum))
            .collect();
        if matched.is_empty() {
            return Ok(Evaluation::blocked(
                "score_below_threshold",
                "Kein Score erreicht den eingestellten Mindestscore.",
                company,
            ));
        }
    } else {
        matched = vec![(None, data)];
    }
    if !hook.severity_path().is_empty() {
        let Ok((severity_path, minimum)) = validate_severity_filter(
            hook.severity_path(),
            hook.minimum_severity.as_deref().unwrap_or(""),
        ) else {
            return Ok(Evaluation::blocked(
                "invalid_severity_filter",
                "Der gespeicherte Schweregrad-Filter ist ungültig.",
                company,
            ));
        };
        let found = jsonpath::find(
            &jsonpath::parse(&severity_path).map_err(anyhow::Error::msg)?,
            data,
        )
        .map_err(anyhow::Error::msg)?;
        if found.is_empty() {
            return Ok(Evaluation::blocked(
                "severity_missing",
                "Das konfigurierte Schweregrad-Feld fehlt in dieser Meldung.",
                company,
            ));
        }
        let recognized: Vec<(&str, &Json)> = found
            .iter()
            .filter_map(|m| Some((normalize_severity(Some(m.value))?, m.context_value()?)))
            .collect();
        if recognized.is_empty() {
            return Ok(Evaluation::blocked(
                "severity_invalid",
                "Kein bekannter Schweregrad gefunden; unbekannte Werte werden nicht alarmiert.",
                company,
            ));
        }
        let rank = |s: &str| SEVERITY_LEVELS.iter().position(|l| *l == s).unwrap_or(0);
        let qualifying: Vec<&Json> = recognized
            .iter()
            .filter(|(s, _)| rank(s) >= rank(minimum))
            .map(|(_, a)| *a)
            .collect();
        if qualifying.is_empty() {
            return Ok(Evaluation::blocked(
                "severity_below_threshold",
                &format!("Kein Schweregrad erreicht den Mindestwert {minimum}."),
                company,
            ));
        }
        if !hook.score_path().is_empty() {
            matched = joint(matched, &qualifying);
            if matched.is_empty() {
                return Ok(Evaluation::blocked(
                    "filters_no_joint_match",
                    "Score und Schweregrad passen nicht gemeinsam auf dasselbe Alarmobjekt.",
                    company,
                ));
            }
        } else {
            matched = qualifying.into_iter().map(|a| (None, a)).collect();
        }
    }
    if !hook.status_path().is_empty() {
        let status_path = match validate_status_filter(hook.status_path()) {
            Ok(p) if !p.is_empty() => p,
            _ => {
                return Ok(Evaluation::blocked(
                    "invalid_status_filter",
                    "Der gespeicherte Status-Filter ist ungültig.",
                    company,
                ));
            }
        };
        let found = jsonpath::find(
            &jsonpath::parse(&status_path).map_err(anyhow::Error::msg)?,
            data,
        )
        .map_err(anyhow::Error::msg)?;
        if found.is_empty() {
            return Ok(Evaluation::blocked(
                "status_missing",
                "Das konfigurierte Status-Feld fehlt. CIPP muss den Incident-Status zusätzlich übermitteln; ohne bekannten Status wird nicht alarmiert.",
                company,
            ));
        }
        let recognized: Vec<(&str, &Json)> = found
            .iter()
            .filter_map(|m| {
                Some((
                    normalize_incident_status(Some(m.value))?,
                    m.context_value()?,
                ))
            })
            .collect();
        if recognized.is_empty() {
            return Ok(Evaluation::blocked(
                "status_invalid",
                "Kein bekannter Incident-Status gefunden; unbekannte Werte werden nicht alarmiert.",
                company,
            ));
        }
        let open: Vec<&Json> = recognized
            .iter()
            .filter(|(s, _)| OPEN_INCIDENT_STATUSES.contains(s))
            .map(|(_, a)| *a)
            .collect();
        if open.is_empty() {
            return Ok(Evaluation::blocked(
                "status_closed",
                "Alle gefundenen Vorfälle sind erledigt oder wurden zusammengeführt.",
                company,
            ));
        }
        if !hook.score_path().is_empty() || !hook.severity_path().is_empty() {
            matched = joint(matched, &open);
            if matched.is_empty() {
                return Ok(Evaluation::blocked(
                    "filters_no_joint_match",
                    "Die aktivierten Filter passen nicht gemeinsam auf dasselbe Alarmobjekt.",
                    company,
                ));
            }
        } else {
            matched = open.into_iter().map(|a| (None, a)).collect();
        }
    }
    Ok(Evaluation {
        eligible: true,
        code: "ready".into(),
        message: "Kundenzuordnung und Filter passen.".into(),
        company_id: Some(company_id),
        matches: matched
            .into_iter()
            .map(|(s, a)| (s, sanitized_alert(a)))
            .collect(),
        targets,
    })
}

/// The destination part of the evaluation: Err(ValueError) -> invalid_destinations.
fn destination_check(hook: &Hook) -> FwResult<std::result::Result<Vec<String>, Evaluation>> {
    let targets = destination_urls(hook)?;
    if hook.is_pagerduty() {
        for url in &targets {
            validate_pagerduty_url(url)?;
        }
        if hook
            .pagerduty_routing_key
            .as_deref()
            .unwrap_or("")
            .is_empty()
        {
            return Ok(Err(Evaluation::blocked(
                "invalid_destinations",
                "Der PagerDuty Integration Key fehlt.",
                None,
            )));
        }
    } else if targets
        .iter()
        .any(|u| hostname(u).is_some_and(|h| PAGERDUTY_HOSTS.contains(&h.as_str())))
    {
        return Ok(Err(Evaluation::blocked(
            "payload_format_mismatch",
            "Dieses Ziel ist PagerDuty. Webhook-Format auf PagerDuty Events v2 umstellen und Integration Key hinterlegen.",
            None,
        )));
    }
    Ok(Ok(targets))
}

// ---------------------------------------------------------------------------------------------
// Payloads and staging
// ---------------------------------------------------------------------------------------------

fn sha256_hex(s: &str) -> String {
    hex::encode(Sha256::digest(s.as_bytes()))
}

/// `_alert_key(company_id, alert)`.
pub fn alert_key(company_id: &str, alert: &Json) -> String {
    sha256_hex(&format!("{company_id}:{}", pyjson::dumps(alert, CANONICAL)))
}

/// `_target_key(event_key, target_index)`.
pub fn target_key(event_key: &str, target_index: usize) -> String {
    if target_index == 0 {
        event_key.to_string()
    } else {
        sha256_hex(&format!("{event_key}:{target_index}"))
    }
}

/// `_public_source(config_id, name)`.
pub fn public_source(config_id: &str, name: &Json) -> Json {
    json!({"id": sha256_hex(&format!("hookwise-source:{config_id}")), "name": name})
}

fn float(f: f64) -> Json {
    crate::user_sessions::float_json(f)
}

/// `build_alert_payload(webhook, request_id, score, alert, test=...)`.
pub fn build_alert_payload(
    hook: &Hook,
    config_name: &Json,
    request_id: Option<&str>,
    score: Option<f64>,
    alert: &Json,
    test: bool,
) -> Json {
    let source = public_source(hook.config(), config_name);
    let mut p = Map::new();
    p.insert("event".into(), json!("hookwise.customer_alert"));
    p.insert("version".into(), json!(1));
    p.insert("company_id".into(), json!(hook.company_id));
    p.insert("source_endpoint_id".into(), source["id"].clone());
    p.insert("source".into(), source);
    p.insert("request_id".into(), json!(request_id));
    p.insert("score".into(), score.map_or(Json::Null, float));
    p.insert(
        "minimum_score".into(),
        if hook.score_path().is_empty() {
            Json::Null
        } else {
            hook.minimum_score.map_or(Json::Null, float)
        },
    );
    p.insert("alert".into(), alert.clone());
    if test {
        p.insert("test".into(), json!(true));
    }
    if let (false, Json::Object(a)) = (hook.severity_path().is_empty(), alert) {
        let field = hook.severity_path().rsplit('.').next().unwrap_or("");
        p.insert("severity".into(), json!(normalize_severity(a.get(field))));
        p.insert("minimum_severity".into(), json!(hook.minimum_severity));
    }
    if let (false, Json::Object(a)) = (hook.status_path().is_empty(), alert) {
        let field = hook.status_path().rsplit('.').next().unwrap_or("");
        p.insert(
            "incident_status".into(),
            json!(normalize_incident_status(a.get(field))),
        );
    }
    Json::Object(p)
}

/// `preview_delivery_payload(webhook, payload)`.
pub fn preview_delivery_payload(hook: &Hook, payload: &Json) -> FwResult<Json> {
    if hook.is_pagerduty() {
        let mut p = payload.as_object().cloned().unwrap_or_default();
        p.insert("id".into(), json!("dry-run"));
        return build_pagerduty_event(&Json::Object(p), "***");
    }
    Ok(payload.clone())
}

/// `stage_customer_deliveries(log, data)`: persist matching alarms in the ingest transaction.
pub async fn stage_customer_deliveries(
    tx: &mut sqlx::PgConnection,
    log_id: &str,
    config_id: &str,
    request_id: &str,
    data: &Json,
) -> anyhow::Result<()> {
    let subscriptions = db::all(
        &mut *tx,
        sqlx::query("SELECT * FROM customer_webhook WHERE config_id = $1 AND is_enabled = true")
            .bind(config_id),
    )
    .await?;
    for rec in subscriptions {
        let hook = Hook::from_rec(&rec);
        let evaluation = evaluate_customer_webhook(tx, &hook, data).await?;
        if !evaluation.eligible {
            let reason = if evaluation.code == "invalid_score_path" {
                "invalid score_path"
            } else {
                evaluation.code.as_str()
            };
            if matches!(
                evaluation.code.as_str(),
                "invalid_score_path" | "invalid_destinations"
            ) {
                tracing::warn!(
                    "Skipping Forwarding subscription {}: {reason}",
                    hook.id_str()
                );
            } else {
                tracing::info!(
                    "Skipping Forwarding subscription {}: {reason}",
                    hook.id_str()
                );
            }
            continue;
        }
        let config_name = load_config(&mut *tx, hook.config())
            .await?
            .map_or(Json::Null, |c| c.get("name").to_json());
        for (score, alert) in &evaluation.matches {
            let event_key = alert_key(hook.company(), alert);
            let payload = pyjson::dumps(
                &build_alert_payload(&hook, &config_name, Some(request_id), *score, alert, false),
                WIRE,
            );
            for target_index in 0..evaluation.targets.len() {
                let key = target_key(&event_key, target_index);
                let exists: Option<i32> = sqlx::query_scalar("SELECT 1 FROM customer_webhook_delivery WHERE webhook_id = $1 AND event_key = $2 LIMIT 1")
                    .bind(hook.id_str())
                    .bind(&key)
                    .fetch_optional(&mut *tx)
                    .await?;
                if exists.is_some() {
                    continue;
                }
                // A concurrent ingestion may already have persisted this alarm for this target.
                insert_delivery(
                    tx,
                    hook.id_str(),
                    Some(log_id),
                    &key,
                    target_index,
                    hook.destination_generation.unwrap_or(1),
                    &payload,
                )
                .await?;
            }
        }
    }
    Ok(())
}

/// One `CustomerWebhookDelivery(...)` INSERT; false when the unique key already exists.
pub async fn insert_delivery(
    tx: &mut PgConnection,
    webhook_id: &str,
    log_id: Option<&str>,
    event_key: &str,
    target_index: usize,
    generation: i64,
    payload: &str,
) -> sqlx::Result<bool> {
    let r = sqlx::query(
        "INSERT INTO customer_webhook_delivery (id, webhook_id, log_id, event_key, target_index, destination_generation, payload, status, \
         attempts, response_status, error_message, next_attempt_at, created_at, completed_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'pending', 0, NULL, NULL, $8, $9, NULL) ON CONFLICT ON CONSTRAINT uq_customer_webhook_event DO NOTHING",
    )
    .bind(new_id())
    .bind(webhook_id)
    .bind(log_id)
    .bind(event_key)
    .bind(target_index as i32)
    .bind(generation as i32)
    .bind(payload)
    .bind(now_naive())
    .bind(now_naive())
    .execute(&mut *tx)
    .await?;
    Ok(r.rows_affected() == 1)
}

// ---------------------------------------------------------------------------------------------
// PagerDuty Events v2
// ---------------------------------------------------------------------------------------------

fn pd_severity(v: &str) -> Option<&'static str> {
    Some(match v {
        "critical" | "high" => "critical",
        "error" | "medium" => "error",
        "warning" | "low" => "warning",
        "info" | "informational" => "info",
        _ => return None,
    })
}

fn pd_rank(s: &str) -> u8 {
    match s {
        "info" => 0,
        "warning" => 1,
        "error" => 2,
        _ => 3,
    }
}

/// `_text(value)`.
fn text(v: Option<&Json>) -> Option<String> {
    match v {
        Some(Json::String(s)) => Some(py_strip(s).to_string()).filter(|s| !s.is_empty()),
        _ => None,
    }
}

/// `mask_secrets(data)` (utils.py).
pub fn mask_secrets(data: &Json) -> Json {
    match data {
        Json::Array(a) => Json::Array(a.iter().map(mask_secrets).collect()),
        Json::Object(m) => Json::Object(
            m.iter()
                .map(|(k, v)| {
                    let masked = if is_sensitive_key(k) {
                        json!("***")
                    } else if v.is_object() || v.is_array() {
                        mask_secrets(v)
                    } else {
                        v.clone()
                    };
                    (k.clone(), masked)
                })
                .collect(),
        ),
        other => other.clone(),
    }
}

fn details(v: &Json) -> Json {
    match v {
        Json::Array(a) => Json::Array(a.iter().map(details).collect()),
        Json::Object(_) => {
            let Json::Object(masked) = mask_secrets(v) else {
                unreachable!()
            };
            Json::Object(
                masked
                    .into_iter()
                    .map(|(k, item)| {
                        let lowered = k.to_lowercase();
                        let hide = lowered.starts_with("x-ms-client-principal")
                            || ["headers", "cookie", "set-cookie", "postexecutionresults"]
                                .contains(&lowered.as_str());
                        let value = if hide { json!("***") } else { details(&item) };
                        (k, value)
                    })
                    .collect(),
            )
        }
        other => other.clone(),
    }
}

fn incidents(alert: Option<&Json>) -> Vec<&Map<String, Json>> {
    match alert {
        Some(Json::Object(m)) => {
            if let Some(Json::Array(results)) = m.get("Results") {
                let found: Vec<&Map<String, Json>> =
                    results.iter().filter_map(Json::as_object).collect();
                if !found.is_empty() {
                    return found;
                }
            }
            vec![m]
        }
        Some(Json::Array(a)) => a.iter().filter_map(Json::as_object).collect(),
        _ => vec![],
    }
}

fn summary(incidents: &[&Map<String, Json>], test: bool) -> String {
    let title = incidents
        .first()
        .and_then(|first| {
            ["IncidentName", "title", "Title", "name", "Name"]
                .iter()
                .find_map(|f| text(first.get(*f)))
        })
        .unwrap_or_else(|| "Hookwise customer alert".into());
    let prefix = if test { "[TEST] " } else { "" };
    let suffix = if incidents.len() > 1 {
        format!(" (+{} more incidents)", incidents.len() - 1)
    } else {
        String::new()
    };
    let keep = 1024usize.saturating_sub(prefix.chars().count() + suffix.chars().count());
    format!(
        "{prefix}{}{suffix}",
        title.chars().take(keep).collect::<String>()
    )
}

fn incident_severity(incidents: &[&Map<String, Json>]) -> &'static str {
    let mut best: Option<&'static str> = None;
    for i in incidents {
        let raw = i
            .get("Severity")
            .filter(|v| truthy(v))
            .or_else(|| i.get("severity"));
        if let Some(mapped) = text(raw).and_then(|v| pd_severity(&v.to_lowercase()))
            && best.is_none_or(|b| pd_rank(mapped) > pd_rank(b))
        {
            best = Some(mapped);
        }
    }
    best.unwrap_or("error")
}

fn pd_timestamp(v: Option<&Json>) -> Option<String> {
    let Some(Json::String(s)) = v else {
        return None;
    };
    if !s.contains('T') || py_strip(s) != s {
        return None;
    }
    match fromisoformat(&s.replace('Z', "+00:00")) {
        Ok((_, Some(_))) => Some(s.clone()),
        _ => None,
    }
}

fn incident_link(v: Option<&Json>) -> Option<String> {
    let Some(Json::String(s)) = v else {
        return None;
    };
    if s.chars().count() > 2048 || has_control(s) {
        return None;
    }
    let p = parse_url(s).ok()?;
    if p.split.scheme != "https"
        || p.hostname.is_none()
        || !p.username.as_deref().unwrap_or("").is_empty()
        || !p.password.as_deref().unwrap_or("").is_empty()
    {
        return None;
    }
    Some(s.clone())
}

/// `build_pagerduty_event(payload, routing_key)`.
pub fn build_pagerduty_event(payload: &Json, routing_key: &str) -> FwResult<Json> {
    if routing_key.is_empty()
        || routing_key.chars().any(|c| {
            c.is_whitespace()
                || ('\u{1c}'..='\u{1f}').contains(&c)
                || (c as u32) < 33
                || c as u32 == 127
        })
    {
        return verr("Ein gültiger PagerDuty Integration Key ist erforderlich.");
    }
    let d = details(payload);
    let incs = incidents(d.get("alert"));
    let test = payload.get("test") == Some(&Json::Bool(true));
    let identity = text(payload.get("id"))
        .or_else(|| text(payload.get("request_id")))
        .unwrap_or_else(|| {
            sha256_hex(&pyjson::dumps(
                &d,
                Opts {
                    sort_keys: true,
                    ..pyjson::COMPACT
                },
            ))
        });
    let prefix = if test { "hookwise:test:" } else { "hookwise:" };
    let mut dedup_key = format!("{prefix}{identity}");
    if dedup_key.chars().count() > 255 || has_control(&dedup_key) {
        dedup_key = format!("{prefix}{}", sha256_hex(&identity));
    }
    let source_name = match d.get("source") {
        Some(Json::Object(s)) => text(s.get("name")).or_else(|| text(s.get("id"))),
        other => text(other),
    }
    .or_else(|| text(d.get("source_endpoint_id")));
    let severity = d.get("severity").map_or_else(String::new, py_str);
    let mut ep = Map::new();
    ep.insert("summary".into(), json!(summary(&incs, test)));
    ep.insert(
        "source".into(),
        json!(source_name.map_or_else(|| "Hookwise".to_string(), |n| format!("Hookwise / {n}"))),
    );
    ep.insert(
        "severity".into(),
        json!(pd_severity(&severity).unwrap_or_else(|| incident_severity(&incs))),
    );
    ep.insert("custom_details".into(), d.clone());
    if let Some(ts) = pd_timestamp(payload.get("timestamp")) {
        ep.insert("timestamp".into(), json!(ts));
    }
    let mut event = Map::new();
    event.insert("routing_key".into(), json!(routing_key));
    event.insert("event_action".into(), json!("trigger"));
    event.insert("dedup_key".into(), json!(dedup_key));
    event.insert("client".into(), json!("Hookwise"));
    event.insert("payload".into(), Json::Object(ep));
    let mut links = Vec::new();
    let mut seen = HashSet::new();
    for i in &incs {
        if let Some(link) = incident_link(i.get("IncidentUrl"))
            && seen.insert(link.clone())
        {
            links.push(json!({"href": link, "text": text(i.get("IncidentName")).unwrap_or_else(|| "Original alert".into())}));
        }
    }
    if !links.is_empty() {
        event.insert("links".into(), Json::Array(links));
    }
    let event = Json::Object(event);
    if pyjson::dumps(&event, WIRE).len() > 512 * 1024 {
        return verr("Der PagerDuty Event überschreitet das Größenlimit von 512 KiB.");
    }
    Ok(event)
}

// ---------------------------------------------------------------------------------------------
// Delivery
// ---------------------------------------------------------------------------------------------

/// Why a POST failed: the Python exception class name and whether it is a ValueError.
#[derive(Debug)]
pub struct SendError {
    pub class: &'static str,
    pub value_error: bool,
}

fn send_err(class: &'static str) -> SendError {
    SendError {
        class,
        value_error: false,
    }
}

const VALUE_ERROR: SendError = SendError {
    class: "ValueError",
    value_error: true,
};

/// `hostname.encode("idna").decode("ascii")`.
fn idna_host(host: &str) -> Result<String, SendError> {
    let bad = SendError {
        class: "UnicodeEncodeError",
        value_error: true,
    };
    let ascii = if host.is_ascii() {
        host.to_string()
    } else {
        idna::domain_to_ascii(host).map_err(|_| SendError {
            class: "UnicodeEncodeError",
            value_error: true,
        })?
    };
    let labels: Vec<&str> = ascii.split('.').collect();
    if labels[..labels.len() - 1]
        .iter()
        .any(|l| l.is_empty() || l.len() >= 64)
        || labels.last().is_some_and(|l| l.len() >= 64)
    {
        return Err(bad);
    }
    Ok(ascii)
}

/// The exact request urllib3 writes: Accept-Encoding and Content-Length, then the headers.
pub fn request_bytes(target: &str, headers: &[(String, String)], body: &[u8]) -> Vec<u8> {
    let mut out = format!(
        "POST {target} HTTP/1.1\r\nAccept-Encoding: identity\r\nContent-Length: {}\r\n",
        body.len()
    );
    for (k, v) in headers {
        out.push_str(&format!("{k}: {v}\r\n"));
    }
    out.push_str("\r\n");
    let mut bytes = out.into_bytes();
    bytes.extend_from_slice(body);
    bytes
}

fn tls_config() -> Arc<tokio_rustls::rustls::ClientConfig> {
    static CONFIG: std::sync::OnceLock<Arc<tokio_rustls::rustls::ClientConfig>> =
        std::sync::OnceLock::new();
    CONFIG
        .get_or_init(|| {
            let roots = tokio_rustls::rustls::RootCertStore {
                roots: webpki_roots::TLS_SERVER_ROOTS.to_vec(),
            };
            let provider = Arc::new(tokio_rustls::rustls::crypto::ring::default_provider());
            let cfg = tokio_rustls::rustls::ClientConfig::builder_with_provider(provider)
                .with_safe_default_protocol_versions()
                .expect("TLS versions")
                .with_root_certificates(roots)
                .with_no_client_auth();
            Arc::new(cfg)
        })
        .clone()
}

/// `post_webhook(url, body, headers)`: pin the validated public DNS result to the TLS
/// connection; no redirects, no proxies. Returns the response status.
pub async fn post_webhook(
    url: &str,
    body: &[u8],
    headers: &[(String, String)],
) -> Result<u16, SendError> {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    validate_target_url(url).map_err(|_| VALUE_ERROR)?;
    let parts = parse_url(url).map_err(|_| VALUE_ERROR)?;
    let host = idna_host(parts.hostname.as_deref().unwrap_or(""))?;
    let lookup_host = host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .to_string();
    let addresses: Vec<std::net::SocketAddr> = tokio::net::lookup_host((lookup_host.as_str(), 443))
        .await
        .map_err(|_| send_err("gaierror"))?
        .collect();
    if addresses.is_empty()
        || addresses
            .iter()
            .any(|a| public_address(&a.ip().to_string()) != Ok(true))
    {
        return Err(VALUE_ERROR);
    }
    let address = addresses[0];
    let tcp = match tokio::time::timeout(
        Duration::from_secs(5),
        tokio::net::TcpStream::connect(address),
    )
    .await
    {
        Err(_) => return Err(send_err("ConnectTimeoutError")),
        Ok(Err(_)) => return Err(send_err("NewConnectionError")),
        Ok(Ok(s)) => s,
    };
    let server_name = tokio_rustls::rustls::pki_types::ServerName::try_from(lookup_host.clone())
        .map_err(|_| send_err("SSLError"))?;
    let connector = tokio_rustls::TlsConnector::from(tls_config());
    let mut tls =
        match tokio::time::timeout(Duration::from_secs(5), connector.connect(server_name, tcp))
            .await
        {
            Err(_) => return Err(send_err("ConnectTimeoutError")),
            Ok(Err(_)) => return Err(send_err("SSLError")),
            Ok(Ok(s)) => s,
        };
    let mut all = headers.to_vec();
    all.push(("Host".into(), host.clone()));
    let target = if parts.split.path.is_empty() {
        "/".to_string()
    } else {
        parts.split.path.clone()
    };
    let target = if parts.split.query.is_empty() {
        target
    } else {
        format!("{target}?{}", parts.split.query)
    };
    tls.write_all(&request_bytes(&target, &all, body))
        .await
        .map_err(|_| send_err("ProtocolError"))?;
    tls.flush().await.map_err(|_| send_err("ProtocolError"))?;
    let mut head: Vec<u8> = Vec::new();
    let mut buf = [0u8; 8192];
    loop {
        if let Some(end) = head.windows(4).position(|w| w == b"\r\n\r\n") {
            let first = String::from_utf8_lossy(&head[..end])
                .lines()
                .next()
                .unwrap_or("")
                .to_string();
            let mut it = first.splitn(3, ' ');
            let (version, code) = (it.next().unwrap_or(""), it.next().unwrap_or(""));
            let status: u16 = match (
                version.starts_with("HTTP/"),
                code.len() == 3,
                code.parse::<u16>(),
            ) {
                (true, true, Ok(c)) if c >= 100 => c,
                _ => return Err(send_err("ProtocolError")),
            };
            if status == 100 {
                head.drain(..end + 4);
                continue;
            }
            let _ = tls.shutdown().await;
            return Ok(status);
        }
        if head.len() > 1 << 20 {
            return Err(send_err("ProtocolError"));
        }
        match tokio::time::timeout(Duration::from_secs(10), tls.read(&mut buf)).await {
            Err(_) => return Err(send_err("ReadTimeoutError")),
            Ok(Err(_)) | Ok(Ok(0)) => return Err(send_err("ProtocolError")),
            Ok(Ok(n)) => head.extend_from_slice(&buf[..n]),
        }
    }
}

/// `DeliveryAttempt`: one claimed delivery and the destination snapshot it is sent to.
#[derive(Debug, Clone)]
pub struct DeliveryAttempt {
    pub delivery_id: String,
    pub attempts: i64,
    pub claim_until: NaiveDateTime,
    pub target_url: String,
    pub bearer_token: Option<String>,
    pub signing_secret: Option<String>,
    pub body: Vec<u8>,
    pub payload_format: String,
    pub pagerduty_routing_key: Option<String>,
}

/// The request `_send_attempt` sends: (headers, body); Err is a ValueError before any I/O.
pub type Request = (Vec<(String, String)>, Vec<u8>);

pub fn build_request(attempt: &DeliveryAttempt, timestamp: i64) -> Result<Request, SendError> {
    let id = &attempt.delivery_id;
    let mut headers: Vec<(String, String)> = vec![
        ("Content-Type".into(), "application/json".into()),
        ("User-Agent".into(), "Hookwise/Customer-Webhooks".into()),
        ("Idempotency-Key".into(), id.clone()),
        ("X-HookWise-Delivery-ID".into(), id.clone()),
    ];
    let mut body = attempt.body.clone();
    let token = |t: &str| decrypt_string(t).map_err(|_| VALUE_ERROR);
    if attempt.payload_format == "pagerduty" {
        validate_pagerduty_url(&attempt.target_url).map_err(|_| VALUE_ERROR)?;
        let key = attempt
            .pagerduty_routing_key
            .as_deref()
            .filter(|k| !k.is_empty())
            .ok_or(VALUE_ERROR)?;
        let loaded = std::str::from_utf8(&body)
            .ok()
            .and_then(|b| pyjson::loads(b).ok());
        let Some(Json::Object(mut p)) = loaded else {
            return Err(SendError {
                class: "JSONDecodeError",
                value_error: true,
            });
        };
        p.insert("id".into(), json!(id));
        let event =
            build_pagerduty_event(&Json::Object(p), &token(key)?).map_err(|_| VALUE_ERROR)?;
        body = pyjson::dumps(&event, WIRE).into_bytes();
    } else if attempt.payload_format != "hookwise" {
        return Err(VALUE_ERROR);
    } else if let Some(b) = attempt.bearer_token.as_deref().filter(|b| !b.is_empty()) {
        headers.push(("Authorization".into(), format!("Bearer {}", token(b)?)));
    }
    if let Some(secret) = attempt.signing_secret.as_deref().filter(|s| !s.is_empty())
        && attempt.payload_format == "hookwise"
    {
        let ts = timestamp.to_string();
        let mut mac = Hmac::<Sha256>::new_from_slice(token(secret)?.as_bytes()).expect("hmac key");
        mac.update(ts.as_bytes());
        mac.update(b".");
        mac.update(&body);
        headers.push(("X-HookWise-Timestamp".into(), ts));
        headers.push((
            "X-HookWise-Signature".into(),
            format!("sha256={}", hex::encode(mac.finalize().into_bytes())),
        ));
    }
    Ok((headers, body))
}

/// The row changes `_send_attempt` computes for one outcome.
#[derive(Debug, Clone, PartialEq)]
pub struct Outcome {
    pub status: &'static str,
    pub response_status: Option<u16>,
    pub error_message: Option<String>,
}

pub fn outcome(attempts: i64, result: Result<u16, SendError>) -> Outcome {
    match result {
        Ok(code) if (200..300).contains(&code) => Outcome {
            status: "delivered",
            response_status: Some(code),
            error_message: None,
        },
        Ok(code) => {
            let retryable = matches!(code, 408 | 425 | 429) || code >= 500;
            Outcome {
                status: if retryable && attempts < MAX_ATTEMPTS {
                    "pending"
                } else {
                    "failed"
                },
                response_status: Some(code),
                error_message: Some(format!("Empfänger antwortete mit HTTP {code}.")),
            }
        }
        Err(e) => Outcome {
            status: if !e.value_error && attempts < MAX_ATTEMPTS {
                "pending"
            } else {
                "failed"
            },
            response_status: None,
            error_message: Some(format!("Zustellung fehlgeschlagen ({}).", e.class)),
        },
    }
}

/// `_send_attempt(attempt)`: network I/O only.
async fn send_attempt(attempt: DeliveryAttempt) -> Outcome {
    let result = match build_request(&attempt, Utc::now().timestamp()) {
        Ok((headers, body)) => post_webhook(&attempt.target_url, &body, &headers).await,
        Err(e) => Err(e),
    };
    outcome(attempt.attempts, result)
}

async fn terminal(
    db: &sqlx::PgPool,
    id: &str,
    status: &str,
    error: Option<&str>,
) -> sqlx::Result<()> {
    sqlx::query("UPDATE customer_webhook_delivery SET status = $2, payload = '{}', error_message = COALESCE($3, error_message), completed_at = $4 WHERE id = $1")
        .bind(id)
        .bind(status)
        .bind(error)
        .bind(now_naive())
        .execute(db)
        .await?;
    Ok(())
}

/// `dispatch_customer_deliveries(limit)`: claim due rows atomically, recover abandoned claims
/// after five minutes, send, and record each result. Returns `{"delivered": n, "failed": n}`.
pub async fn dispatch_customer_deliveries(
    app: &crate::app::App,
    limit: i64,
) -> anyhow::Result<Json> {
    let db = &app.db;
    let now = now_naive();
    sqlx::query("UPDATE customer_webhook_delivery SET status = 'pending' WHERE status = 'sending' AND next_attempt_at <= $1").bind(now).execute(db).await?;
    let ids: Vec<String> = sqlx::query_scalar("SELECT id FROM customer_webhook_delivery WHERE status = 'pending' AND next_attempt_at <= $1 ORDER BY next_attempt_at LIMIT $2")
        .bind(now)
        .bind(limit.clamp(1, 100))
        .fetch_all(db)
        .await?;
    let (mut delivered, mut failed) = (0i64, 0i64);
    let mut jobs: Vec<DeliveryAttempt> = Vec::new();
    for delivery_id in ids {
        let claimed = sqlx::query(
            "UPDATE customer_webhook_delivery SET status = 'sending', next_attempt_at = $2 WHERE id = $1 AND status = 'pending' AND next_attempt_at <= $3",
        )
        .bind(&delivery_id)
        .bind(now_naive() + chrono::Duration::minutes(5))
        .bind(now_naive())
        .execute(db)
        .await?
        .rows_affected();
        if claimed == 0 {
            continue;
        }
        let Some(delivery) = db::one(
            db,
            sqlx::query("SELECT * FROM customer_webhook_delivery WHERE id = $1").bind(&delivery_id),
        )
        .await?
        else {
            continue;
        };
        let hook_rec = db::one(
            db,
            sqlx::query("SELECT * FROM customer_webhook WHERE id = $1")
                .bind(delivery.s("webhook_id")),
        )
        .await?
        .ok_or_else(|| anyhow::anyhow!("No row was found when one was required"))?;
        let hook = Hook::from_rec(&hook_rec);
        let config = load_config(db, hook.config())
            .await?
            .ok_or_else(|| anyhow::anyhow!("No row was found when one was required"))?;
        if hook.is_enabled != Some(true)
            || !config.b("is_enabled")
            || !config.b("forwarding_enabled")
            || config.b("archived_at")
            || config.b("is_draft")
            || delivery.i("destination_generation") != hook.destination_generation
        {
            terminal(db, &delivery_id, "cancelled", None).await?;
            continue;
        }
        let attempts_done = delivery.i("attempts").unwrap_or(0);
        if attempts_done >= MAX_ATTEMPTS {
            terminal(
                db,
                &delivery_id,
                "failed",
                Some("Maximale Anzahl der Zustellversuche erreicht."),
            )
            .await?;
            continue;
        }
        let index = delivery.i("target_index").unwrap_or(0);
        let target_url = match destination_urls(&hook) {
            Ok(urls) if index >= 0 && (index as usize) < urls.len() => urls[index as usize].clone(),
            // Python indexes with a negative target_index from the end.
            Ok(urls) if index < 0 && index.unsigned_abs() as usize <= urls.len() => {
                urls[urls.len() - index.unsigned_abs() as usize].clone()
            }
            _ => {
                terminal(db, &delivery_id, "failed", Some("Ungültiges Zustellziel.")).await?;
                failed += 1;
                continue;
            }
        };
        let body = match pyjson::loads(delivery.s("payload").unwrap_or("")) {
            Ok(Json::Object(m)) => {
                let Json::Object(mut stored) = sanitized_alert(&Json::Object(m)) else {
                    unreachable!()
                };
                let source = public_source(&config.id(), &config.get("name").to_json());
                stored.insert("source".into(), source.clone());
                stored.insert("source_endpoint_id".into(), source["id"].clone());
                pyjson::dumps(&Json::Object(stored), WIRE).into_bytes()
            }
            _ => {
                terminal(
                    db,
                    &delivery_id,
                    "failed",
                    Some("Ungültiger gespeicherter Alarm."),
                )
                .await?;
                failed += 1;
                continue;
            }
        };
        let attempts = attempts_done + 1;
        let claim_until = match delivery.get("next_attempt_at") {
            db::Cell::Ts(t) => *t,
            _ => continue,
        };
        let started = sqlx::query(
            "UPDATE customer_webhook_delivery SET attempts = $2 WHERE id = $1 AND status = 'sending' AND next_attempt_at = $3 AND destination_generation = $4",
        )
        .bind(&delivery_id)
        .bind(attempts as i32)
        .bind(claim_until)
        .bind(hook.destination_generation.unwrap_or(1) as i32)
        .execute(db)
        .await?
        .rows_affected();
        if started == 0 {
            continue;
        }
        jobs.push(DeliveryAttempt {
            delivery_id,
            attempts,
            claim_until,
            target_url,
            bearer_token: hook.bearer_token.clone(),
            signing_secret: hook.signing_secret.clone(),
            body,
            payload_format: hook
                .payload_format
                .clone()
                .filter(|f| !f.is_empty())
                .unwrap_or_else(|| "hookwise".into()),
            pagerduty_routing_key: hook.pagerduty_routing_key.clone(),
        });
    }
    let mut outcomes = Vec::with_capacity(jobs.len());
    if jobs.len() > 1 {
        // Up to MAX_TARGETS requests in flight, results in job order (ThreadPoolExecutor.map).
        let sem = Arc::new(tokio::sync::Semaphore::new(MAX_TARGETS));
        let handles: Vec<_> = jobs
            .iter()
            .cloned()
            .map(|job| {
                let sem = sem.clone();
                tokio::spawn(async move {
                    let _permit = sem.acquire_owned().await;
                    send_attempt(job).await
                })
            })
            .collect();
        // In Python the soft limit lands in the dispatcher thread waiting on pool.map: the task
        // raises and no outcome is recorded (the claims stay "sending" until recovered).
        let waited = crate::worker::soft_limited(async {
            for h in handles {
                outcomes.push(h.await?);
            }
            anyhow::Ok(())
        })
        .await;
        match waited {
            Some(r) => r?,
            None => return Err(crate::cw::CwError::soft_time_limit().into()),
        }
    } else {
        for job in &jobs {
            // The soft limit lands inside post_webhook; _send_attempt's `except Exception` records it.
            let o = crate::worker::soft_limited(send_attempt(job.clone()))
                .await
                .unwrap_or_else(|| {
                    outcome(
                        job.attempts,
                        Err(send_err(crate::worker::SOFT_TIME_LIMIT_EXCEEDED)),
                    )
                });
            outcomes.push(o);
        }
    }
    for (job, o) in jobs.iter().zip(outcomes) {
        let backoff = (30i64 * 2i64.saturating_pow(job.attempts.clamp(0, 62) as u32)).min(1800);
        let terminal_status = TERMINAL_STATUSES.contains(&o.status);
        let updated = sqlx::query(
            "UPDATE customer_webhook_delivery SET status = $4, response_status = $5, error_message = $6, next_attempt_at = $7, \
             payload = CASE WHEN $8 THEN '{}' ELSE payload END, completed_at = CASE WHEN $8 THEN $9 ELSE completed_at END \
             WHERE id = $1 AND status = 'sending' AND attempts = $2 AND next_attempt_at = $3",
        )
        .bind(&job.delivery_id)
        .bind(job.attempts as i32)
        .bind(job.claim_until)
        .bind(o.status)
        .bind(o.response_status.map(i32::from))
        .bind(&o.error_message)
        .bind(now_naive() + chrono::Duration::seconds(backoff))
        .bind(terminal_status)
        .bind(now_naive())
        .execute(db)
        .await?
        .rows_affected();
        if updated > 0 {
            if o.status == "delivered" {
                delivered += 1;
            } else {
                failed += 1;
            }
        }
    }
    Ok(json!({"delivered": delivered, "failed": failed}))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_validation() {
        assert!(validate_target_url("https://alarm.example.com/hook?x=1").is_ok());
        assert!(validate_target_url("https://alarm.example.com:443/").is_ok());
        assert!(validate_target_url("https://8.8.8.8/").is_ok());
        for bad in [
            "http://a.example/",
            "https://u:p@a.example/",
            "https://a.example:8443/",
            "https://a.example/#f",
            "https://a.example/ x",
            "https://[::1/",
            "https://a.example:1:2/",
            "https:///x",
        ] {
            assert!(
                matches!(validate_target_url(bad), Err(FwError::Value(m)) if m.starts_with("Die Ziel-URL muss HTTPS")),
                "{bad}"
            );
        }
        for private in [
            "https://10.0.0.1/",
            "https://127.0.0.1/",
            "https://[::1]/",
            "https://[fe80::1%25eth0]/",
            "https://100.64.0.1/",
            "https://224.0.0.1/",
            "https://[::ffff:10.0.0.1]/",
            "https://[fec0::1]/",
            "https://192.0.2.1/",
        ] {
            assert!(
                matches!(validate_target_url(private), Err(FwError::Value(m)) if m.contains("öffentliche")),
                "{private}"
            );
        }
        assert_eq!(public_address("192.0.0.9"), Ok(true));
        assert_eq!(public_address("2001:4860:4860::8888"), Ok(true));
        assert_eq!(public_address("example.com"), Err(()));
        let dup = validate_target_urls(&[
            Some("https://a.example/".into()),
            Some("https://a.example/".into()),
        ]);
        assert!(
            matches!(dup, Err(FwError::Value(m)) if m == "Jede Ziel-URL darf nur einmal vorkommen.")
        );
        assert!(
            matches!(validate_target_urls(&[]), Err(FwError::Value(m)) if m == "Bitte 1 bis 10 Ziel-URLs angeben.")
        );
        assert!(validate_pagerduty_url("https://events.eu.pagerduty.com/v2/enqueue").is_ok());
        assert!(validate_pagerduty_url("https://events.pagerduty.com/v2/enqueue?").is_err());
        assert!(validate_pagerduty_url("https://events.pagerduty.com/v2/other").is_err());
    }

    #[test]
    fn filters_and_scores() {
        assert!(validate_score_path("$.score").is_ok());
        assert!(validate_score_path("$.Results[*].Score").is_ok());
        assert!(validate_score_path("$[0].a_1").is_ok());
        for bad in [
            "$",
            "score",
            "$.1a",
            "$..a",
            "$.a[123456].b",
            "$.a[-1].b",
            "$.a b",
        ] {
            assert!(validate_score_path(bad).is_err(), "{bad}");
        }
        assert!(
            matches!(validate_score_path("$.a[*]"), Err(FwError::Value(m)) if m == "Der Score-Pfad muss mit einem Feldnamen enden.")
        );
        assert_eq!(numeric_score(&json!(70)), Some(70.0));
        assert_eq!(numeric_score(&json!(" 1e2 ")), Some(100.0));
        assert_eq!(numeric_score(&json!(true)), None);
        assert_eq!(numeric_score(&json!(-1)), None);
        assert_eq!(numeric_score(&json!("nan")), None);
        assert_eq!(numeric_score(&pyjson::loads("1E400").unwrap()), None);
        assert_eq!(
            normalize_severity(Some(&json!(" Info "))),
            Some("informational")
        );
        assert_eq!(normalize_severity(Some(&json!("urgent"))), None);
        assert_eq!(
            normalize_incident_status(Some(&json!("InProgress"))),
            Some("inprogress")
        );
        assert!(validate_severity_filter("$.x", "bogus").is_err());
        assert_eq!(
            validate_severity_filter(" $.Results[*].Severity ", "High").unwrap(),
            ("$.Results[*].Severity".to_string(), "high")
        );
        assert!(validate_status_filter("$.").is_err());
    }

    #[test]
    fn keys_payloads_and_sanitizing() {
        let alert = pyjson::loads(
            r#"{"b": 1.50, "a": "é", "token": "x", "Headers": {"h": 1}, "n": {"Password": 2}}"#,
        )
        .unwrap();
        let clean = sanitized_alert(&alert);
        assert_eq!(
            pyjson::dumps(&clean, WIRE),
            r#"{"b":1.5,"a":"é","token":"***","Headers":"***","n":{"Password":"***"}}"#
        );
        // sha256('ACME:{"a":"é","b":1.5,...}') with sort_keys and ensure_ascii=False.
        assert_eq!(
            pyjson::dumps(&clean, CANONICAL),
            r#"{"Headers":"***","a":"é","b":1.5,"n":{"Password":"***"},"token":"***"}"#
        );
        assert_eq!(target_key("abc", 0), "abc");
        assert_eq!(target_key("abc", 1), sha256_hex("abc:1"));
        let mut deep = json!(1);
        for _ in 0..70 {
            deep = json!([deep]);
        }
        let s = pyjson::dumps(&sanitized_alert(&deep), WIRE);
        assert!(s.contains("\"***\"") && s.matches('[').count() == 64);
        let hook = Hook {
            config_id: Some("cfg".into()),
            company_id: Some("ACME".into()),
            severity_path: Some("$.Results[*].Severity".into()),
            minimum_severity: Some("high".into()),
            ..Default::default()
        };
        let p = build_alert_payload(
            &hook,
            &json!("Alpha"),
            Some("req"),
            None,
            &json!({"Severity": "High"}),
            true,
        );
        assert_eq!(
            pyjson::dumps(&p, WIRE),
            format!(
                r#"{{"event":"hookwise.customer_alert","version":1,"company_id":"ACME","source_endpoint_id":"{0}","source":{{"id":"{0}","name":"Alpha"}},"request_id":"req","score":null,"minimum_score":null,"alert":{{"Severity":"High"}},"test":true,"severity":"high","minimum_severity":"high"}}"#,
                sha256_hex("hookwise-source:cfg")
            )
        );
    }

    /// Goldens printed by the Python services (hookwise-ra image, jsonpath-ng 1.16, Python 3.14).
    #[test]
    fn python_goldens() {
        let alert = pyjson::loads("{\"b\": 1.50, \"a\": \"\u{e9}\u{2713}\", \"n\": [1e2, -0, 1E400, 12345678901234567890], \"Token\": \"x\"}").unwrap();
        assert_eq!(
            alert_key("ACME", &sanitized_alert(&alert)),
            "b50abd5fe579f8ba18bd7208c0bfb58f45cef68b41ee919eb96e92d80ae70cb8"
        );
        let mut payload = pyjson::loads(
            "{\"event\": \"hookwise.customer_alert\", \"source\": {\"id\": \"s\", \"name\": \" Alpha \"}, \"request_id\": \"r1\", \"severity\": \"medium\", \
             \"alert\": {\"Results\": [{\"IncidentName\": \"  \", \"title\": \"T\u{e9}\", \"Severity\": \"\", \"severity\": \"low\", \"IncidentUrl\": \"https://x.example:99/a\"}, \
             {\"Severity\": \"Critical\", \"IncidentUrl\": \"https://x.example:99/a\", \"Headers\": {\"a\": 1}}]}, \"timestamp\": \"2026-01-01T10:00:00+01:00\"}",
        )
        .unwrap();
        let body =
            |p: &Json| pyjson::dumps(&build_pagerduty_event(p, &"K".repeat(32)).unwrap(), WIRE);
        let tail = r#""client":"Hookwise","payload":{"summary":"Té (+1 more incidents)","source":"Hookwise / Alpha","severity":"error","custom_details":{"event":"hookwise.customer_alert","source":{"id":"s","name":" Alpha "},REQ"severity":"medium","alert":{"Results":[{"IncidentName":"  ","title":"Té","Severity":"","severity":"low","IncidentUrl":"https://x.example:99/a"},{"Severity":"Critical","IncidentUrl":"https://x.example:99/a","Headers":"***"}]},"timestamp":"2026-01-01T10:00:00+01:00"},"timestamp":"2026-01-01T10:00:00+01:00"},"links":[{"href":"https://x.example:99/a","text":"Original alert"}]}"#;
        let head = r#"{"routing_key":"KKKKKKKKKKKKKKKKKKKKKKKKKKKKKKKK","event_action":"trigger","dedup_key":"#;
        assert_eq!(
            body(&payload),
            format!(
                "{head}\"hookwise:r1\",{}",
                tail.replace("REQ", "\"request_id\":\"r1\",")
            )
        );
        payload.as_object_mut().unwrap().shift_remove("request_id");
        assert_eq!(
            body(&payload),
            format!(
                "{head}\"hookwise:fc70862f60a5ccb855d06c0a2f845aaab161f7922265b75d4887c0ffdf6ac9b5\",{}",
                tail.replace("REQ", "")
            )
        );
        let scores: Vec<Option<f64>> = [
            json!("1_000"),
            json!(" 2.5\n"),
            json!("0x10"),
            json!("1e400"),
            pyjson::loads("1e400").unwrap(),
        ]
        .iter()
        .map(numeric_score)
        .collect();
        assert_eq!(scores, vec![Some(1000.0), Some(2.5), None, None, None]);
    }

    #[test]
    fn pagerduty_event() {
        let payload = json!({"id": "d1", "request_id": "r", "source": {"id": "s", "name": "Alpha"}, "alert": {"Results": [{"IncidentName": "Bad", "Severity": "Medium", "IncidentUrl": "https://security.microsoft.com/x"}, {"Severity": "High"}]}, "test": true});
        let e = build_pagerduty_event(&payload, "k".repeat(32).as_str()).unwrap();
        assert_eq!(e["dedup_key"], json!("hookwise:test:d1"));
        assert_eq!(
            e["payload"]["summary"],
            json!("[TEST] Bad (+1 more incidents)")
        );
        assert_eq!(e["payload"]["severity"], json!("critical"));
        assert_eq!(e["payload"]["source"], json!("Hookwise / Alpha"));
        assert_eq!(
            e["links"],
            json!([{"href": "https://security.microsoft.com/x", "text": "Bad"}])
        );
        assert!(build_pagerduty_event(&payload, "a b").is_err());
        assert_eq!(
            pd_timestamp(Some(&json!("2026-01-01T10:00:00Z"))),
            Some("2026-01-01T10:00:00Z".into())
        );
        assert_eq!(pd_timestamp(Some(&json!("2026-01-01T10:00:00"))), None);
    }

    #[test]
    fn request_and_outcome() {
        let key = crate::crypto::encrypt_string("s3cret");
        let Ok(secret) = key else { return }; // needs ENCRYPTION_KEY; covered in the harness otherwise
        let attempt = DeliveryAttempt {
            delivery_id: "d1".into(),
            attempts: 1,
            claim_until: now_naive(),
            target_url: "https://a.example/".into(),
            bearer_token: None,
            signing_secret: Some(secret),
            body: b"{}".to_vec(),
            payload_format: "hookwise".into(),
            pagerduty_routing_key: None,
        };
        let (headers, body) = build_request(&attempt, 1700000000).unwrap();
        let mut mac = Hmac::<Sha256>::new_from_slice(b"s3cret").unwrap();
        mac.update(b"1700000000.{}");
        assert_eq!(
            headers.last().unwrap().1,
            format!("sha256={}", hex::encode(mac.finalize().into_bytes()))
        );
        assert_eq!(body, b"{}");
    }

    #[test]
    fn wire_format_and_outcomes() {
        let h = vec![
            ("Content-Type".to_string(), "application/json".to_string()),
            ("Host".to_string(), "example.com".to_string()),
        ];
        assert_eq!(request_bytes("/hook?a=1", &h, b"{}"), b"POST /hook?a=1 HTTP/1.1\r\nAccept-Encoding: identity\r\nContent-Length: 2\r\nContent-Type: application/json\r\nHost: example.com\r\n\r\n{}".to_vec());
        assert_eq!(outcome(1, Ok(204)).status, "delivered");
        assert_eq!(outcome(1, Ok(503)).status, "pending");
        assert_eq!(outcome(5, Ok(503)).status, "failed");
        assert_eq!(
            outcome(1, Ok(404)),
            Outcome {
                status: "failed",
                response_status: Some(404),
                error_message: Some("Empfänger antwortete mit HTTP 404.".into())
            }
        );
        assert_eq!(outcome(1, Err(VALUE_ERROR)).status, "failed");
        assert_eq!(
            outcome(1, Err(send_err("gaierror")))
                .error_message
                .as_deref(),
            Some("Zustellung fehlgeschlagen (gaierror).")
        );
    }

    #[test]
    fn maintenance_tenants_and_fnmatch() {
        let now = DateTime::parse_from_rfc3339("2026-11-30T10:30:00Z")
            .unwrap()
            .with_timezone(&Utc);
        assert!(is_in_maintenance(
            Some(
                r#"[{"type": "once", "start": "2026-11-30T10:00:00Z", "end": "2026-11-30T11:00:00+00:00"}]"#
            ),
            now
        ));
        assert!(!is_in_maintenance(
            Some(
                r#"[{"type": "once", "start": "2026-11-30T10:00:00", "end": "2026-11-30T11:00:00"}]"#
            ),
            now
        ));
        assert!(is_in_maintenance(
            Some(r#"[{"type": "weekly", "days": ["Mon"], "start": "10:00", "end": "11:00"}]"#),
            now
        ));
        assert!(!is_in_maintenance(
            Some(r#"[{"type": "weekly", "days": ["Tue"], "start": "10:00", "end": "11:00"}]"#),
            now
        ));
        assert!(is_in_maintenance(
            Some(r#"[{"type": "daily", "start": "22:00", "end": "11:00"}]"#),
            now
        ));
        assert!(!is_in_maintenance(
            Some(r#"[5, {"type": "daily", "start": "00:00", "end": "23:59"}]"#),
            now
        ));
        assert_eq!(
            normalize_tenant_match_value(" HTTPS://Contoso.COM./x "),
            "contoso.com"
        );
        assert_eq!(normalize_tenant_match_value("user@Straße.de"), "strasse.de");
        assert!(fnmatchcase("a.contoso.com", "*.contoso.com"));
        assert!(fnmatchcase("b", "[a-c]") && !fnmatchcase("b", "[!a-c]") && fnmatchcase("[", "["));
        let maps = vec![
            ("*.contoso.com".to_string(), "C1".to_string()),
            ("x.contoso.com".to_string(), "C2".to_string()),
            ("*contoso.com".to_string(), "C1".to_string()),
        ];
        assert_eq!(
            global_mapping_for_tenant("x.contoso.com", &maps),
            Some("C2".into())
        );
        assert_eq!(
            global_mapping_for_tenant("y.contoso.com", &maps),
            Some("C1".into())
        );
        assert_eq!(cw_company("Server #CW-ACME1 down"), Some("ACME1".into()));
        assert_eq!(cw_company("#CW-"), None);
        assert_eq!(
            fromisoformat("2026-11-30 10:00:00.5+01:00"),
            Ok((
                NaiveDate::from_ymd_opt(2026, 11, 30)
                    .unwrap()
                    .and_hms_micro_opt(10, 0, 0, 500000)
                    .unwrap(),
                Some(3600)
            ))
        );
    }
}
