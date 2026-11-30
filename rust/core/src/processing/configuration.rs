//! services/configuration_matching.py: bounded identifier extraction and conservative selection
//! of one ConnectWise configuration.

use std::collections::{BTreeSet, VecDeque};
use std::net::IpAddr;

use serde_json::Value as Json;

use super::{casefold, py_isspace, py_strip};

const MAX_TEXT_LENGTH: usize = 100_000;
const MAX_TEXT_TOKENS: usize = 2_000;
const MAX_CANDIDATES_PER_KIND: usize = 16;
const MAX_PAYLOAD_DEPTH: usize = 8;
const MAX_PAYLOAD_NODES: usize = 1_000;
const MAX_IDENTITY_LENGTH: usize = 128;
const MAX_CONFIGURATIONS: usize = 128;
const MAX_TEXT_LINE_LENGTH: usize = 512;
const GENERIC_NAMES: [&str; 11] = [
    "-",
    "computer",
    "device",
    "endpoint",
    "host",
    "localhost",
    "n/a",
    "none",
    "null",
    "server",
    "unknown",
];

/// Hint fields in ConfigurationHints order.
pub const FIELDS: [&str; 7] = [
    "configuration_ids",
    "device_identifiers",
    "serial_numbers",
    "mac_addresses",
    "tag_numbers",
    "ip_addresses",
    "names",
];

const COMMON_KEYS: [(&str, &str); 18] = [
    ("ip", "ip_addresses"),
    ("ipaddress", "ip_addresses"),
    ("hostip", "ip_addresses"),
    ("targetip", "ip_addresses"),
    ("asset", "ip_addresses"),
    ("target", "ip_addresses"),
    ("mac", "mac_addresses"),
    ("macaddress", "mac_addresses"),
    ("serial", "serial_numbers"),
    ("serialnumber", "serial_numbers"),
    ("assettag", "tag_numbers"),
    ("tagnumber", "tag_numbers"),
    ("deviceid", "device_identifiers"),
    ("deviceidentifier", "device_identifiers"),
    ("hostname", "names"),
    ("computername", "names"),
    ("devicename", "names"),
    ("configurationname", "names"),
];
const MAPPED_KEYS: [(&str, &str); 7] = [
    ("configuration_id", "configuration_ids"),
    ("configuration_device_id", "device_identifiers"),
    ("configuration_serial", "serial_numbers"),
    ("configuration_mac", "mac_addresses"),
    ("configuration_tag", "tag_numbers"),
    ("configuration_ip", "ip_addresses"),
    ("configuration_name", "names"),
];
const TEXT_LABELS: [(&str, &str); 12] = [
    ("device id", "device_identifiers"),
    ("device identifier", "device_identifiers"),
    ("serial", "serial_numbers"),
    ("serial number", "serial_numbers"),
    ("s/n", "serial_numbers"),
    ("mac", "mac_addresses"),
    ("mac address", "mac_addresses"),
    ("asset tag", "tag_numbers"),
    ("tag number", "tag_numbers"),
    ("hostname", "names"),
    ("host name", "names"),
    ("configuration name", "names"),
];
const MAX_TEXT_LABEL_LENGTH: usize = 18;

/// A normalized candidate: configuration ids are ints, everything else strings.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Cand {
    I(i64),
    S(String),
}

impl Cand {
    pub fn to_json(&self) -> Json {
        match self {
            Cand::I(i) => Json::from(*i),
            Cand::S(s) => Json::String(s.clone()),
        }
    }
}

/// ConfigurationHints: one candidate list per field, in FIELDS order.
#[derive(Debug, Clone, Default)]
pub struct Hints(pub [Vec<Cand>; 7]);

impl Hints {
    pub fn field(&self, name: &str) -> &[Cand] {
        &self.0[FIELDS.iter().position(|f| *f == name).expect("hint field")]
    }
    pub fn has_identifiers(&self) -> bool {
        self.0.iter().any(|v| !v.is_empty())
    }
}

fn chars(s: &str) -> usize {
    s.chars().count()
}

fn rstrip_punct(s: &str) -> &str {
    s.trim_end_matches(['.', ',', ';', '!', '?', ')', '}'])
}

fn is_decimal(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .all(|c| crate::pyint::parse_int(&c.to_string()).is_some())
}

/// `_canonical_ip(value)`.
fn canonical_ip(value: &Json) -> Option<String> {
    let Json::String(v) = value else { return None };
    if v.is_empty() || chars(v) > MAX_TEXT_LENGTH {
        return None;
    }
    let stripped = py_strip(v);
    let mut cand = rstrip_punct(&stripped).to_string();
    if cand.is_empty() {
        return None;
    }
    if cand.contains("://") {
        let parts = crate::pyurl::urlsplit(&cand);
        let scheme = casefold(&parts.scheme);
        if scheme != "http" && scheme != "https" {
            return None;
        }
        parts.port().ok()?;
        cand = parts.hostname().unwrap_or_default();
    } else {
        let lower = cand.to_ascii_lowercase();
        if lower.ends_with("/tcp") || lower.ends_with("/udp") {
            cand.truncate(cand.len() - 4);
        }
        if let Some(inner) = bracketed(&cand) {
            let (host, port) = inner;
            if let Some(p) = port {
                let n: u32 = p.parse().ok()?;
                if !(1..=65_535).contains(&n) {
                    return None;
                }
            }
            cand = host;
        } else if cand.matches(':').count() == 1 {
            let (host, port) = cand.rsplit_once(':').expect("one colon");
            if !is_decimal(port) {
                return None;
            }
            let n = crate::pyint::parse_int(port)?;
            if !(1..=65_535).contains(&n) {
                return None;
            }
            cand = host.to_string();
        }
    }
    if cand.contains('%') {
        return None;
    }
    let addr: IpAddr = parse_ip(&cand)?;
    if addr.is_unspecified() || addr.is_loopback() || addr.is_multicast() {
        return None;
    }
    Some(addr.to_string())
}

/// `ipaddress.ip_address` for the textual forms Python accepts.
fn parse_ip(s: &str) -> Option<IpAddr> {
    if s.is_empty() || !s.is_ascii() {
        return None;
    }
    s.parse().ok()
}

/// `re.fullmatch(r"\[([^\]]+)](?::(\d{1,5}))?", candidate)`.
fn bracketed(s: &str) -> Option<(String, Option<String>)> {
    let rest = s.strip_prefix('[')?;
    let close = rest.find(']')?;
    let host = &rest[..close];
    if host.is_empty() {
        return None;
    }
    let after = &rest[close + 1..];
    if after.is_empty() {
        return Some((host.to_string(), None));
    }
    let port = after.strip_prefix(':')?;
    let n = port.chars().count();
    if !(1..=5).contains(&n) || !is_decimal(port) {
        return None;
    }
    Some((host.to_string(), Some(port.to_string())))
}

/// `_TEXT_TOKEN_RE.findall`: runs of characters other than whitespace, `<`, `>`, quotes.
fn text_tokens(s: &str) -> Vec<&str> {
    s.split(|c: char| py_isspace(c) || matches!(c, '<' | '>' | '\'' | '"'))
        .filter(|t| !t.is_empty())
        .collect()
}

fn truncate_chars(s: &str, n: usize) -> &str {
    match s.char_indices().nth(n) {
        Some((i, _)) => &s[..i],
        None => s,
    }
}

fn text_ips(text: &Json) -> Vec<String> {
    let Json::String(t) = text else {
        return Vec::new();
    };
    let mut found: Vec<String> = Vec::new();
    for (i, tok) in text_tokens(truncate_chars(t, MAX_TEXT_LENGTH))
        .into_iter()
        .enumerate()
    {
        if i >= MAX_TEXT_TOKENS || found.len() >= MAX_CANDIDATES_PER_KIND {
            break;
        }
        if let Some(c) = canonical_ip(&Json::String(tok.to_string()))
            && !found.contains(&c)
        {
            found.push(c);
        }
    }
    found
}

fn positive_id(v: &Json) -> Option<i64> {
    let c: i128 = match v {
        Json::Number(n) if !n.to_string().contains(['.', 'e', 'E']) => {
            n.to_string().parse().ok()?
        }
        Json::String(s) => {
            let t = py_strip(s);
            if !is_decimal(&t) {
                return None;
            }
            crate::pyint::parse_int(&t)?
        }
        _ => return None,
    };
    (c > 0 && c <= i64::MAX as i128).then_some(c as i64)
}

fn is_hex(c: char) -> bool {
    c.is_ascii_digit() || ('a'..='f').contains(&c)
}

/// `_MAC_RE.fullmatch`.
fn mac_shape(s: &str) -> bool {
    let cs: Vec<char> = s.chars().collect();
    match cs.len() {
        17 => {
            (0..6).all(|g| is_hex(cs[g * 3]) && is_hex(cs[g * 3 + 1]))
                && (0..5).all(|g| matches!(cs[g * 3 + 2], ':' | '-'))
        }
        12 => cs.iter().all(|c| is_hex(*c)),
        14 => (0..3).all(|g| (0..4).all(|i| is_hex(cs[g * 5 + i]))) && cs[4] == '.' && cs[9] == '.',
        _ => false,
    }
}

fn canonical_mac(v: &Json) -> Option<String> {
    let Json::String(s) = v else { return None };
    let c = casefold(&py_strip(s));
    if !mac_shape(&c) {
        return None;
    }
    let canon: String = c
        .chars()
        .filter(|ch| !matches!(ch, ':' | '-' | '.'))
        .collect();
    if canon == "000000000000" || canon == "ffffffffffff" {
        return None;
    }
    Some(canon)
}

fn canonical_identity(v: &Json, is_name: bool) -> Option<String> {
    let raw = match v {
        Json::String(s) => s.clone(),
        Json::Number(n) if !n.to_string().contains(['.', 'e', 'E']) => crate::pyjson::number(n),
        _ => return None,
    };
    let c = casefold(&py_strip(&raw));
    if c.is_empty()
        || chars(&c) > MAX_IDENTITY_LENGTH
        || !c
            .chars()
            .all(|ch| ch.is_alphanumeric() || " _.':@/()+#&-".contains(ch))
    {
        return None;
    }
    if GENERIC_NAMES.contains(&c.as_str())
        || (is_name && canonical_ip(&Json::String(c.clone())).is_some())
    {
        return None;
    }
    Some(c)
}

fn bounded_scalars(v: &Json) -> Vec<&Json> {
    match v {
        Json::Array(a) => a.iter().take(MAX_CANDIDATES_PER_KIND).collect(),
        other => vec![other],
    }
}

/// `_normalized_values(field, value)`.
fn normalized_values(field: &str, v: &Json) -> Vec<Cand> {
    let mut out: Vec<Cand> = Vec::new();
    for s in bounded_scalars(v) {
        let cands: Vec<Cand> = match field {
            "configuration_ids" => positive_id(s).map(Cand::I).into_iter().collect(),
            "ip_addresses" => text_ips(s).into_iter().map(Cand::S).collect(),
            "mac_addresses" => canonical_mac(s).map(Cand::S).into_iter().collect(),
            _ => canonical_identity(s, field == "names")
                .map(Cand::S)
                .into_iter()
                .collect(),
        };
        for c in cands {
            if !out.contains(&c) {
                out.push(c);
            }
            if out.len() >= MAX_CANDIDATES_PER_KIND {
                return out;
            }
        }
    }
    out
}

fn cands_json(c: &[Cand]) -> Json {
    Json::Array(c.iter().map(Cand::to_json).collect())
}

fn fidx(field: &str) -> usize {
    FIELDS.iter().position(|f| *f == field).expect("hint field")
}

fn discover_payload(payload: &Json) -> [Vec<Cand>; 7] {
    let mut d: [Vec<Cand>; 7] = Default::default();
    let mut queue: VecDeque<(&Json, usize)> = VecDeque::from([(payload, 0)]);
    let mut visited = 0usize;
    while let Some((v, depth)) = (visited < MAX_PAYLOAD_NODES)
        .then(|| queue.pop_front())
        .flatten()
    {
        match v {
            Json::Object(m) => {
                for (k, child) in m {
                    visited += 1;
                    if visited > MAX_PAYLOAD_NODES {
                        break;
                    }
                    let nk: String = casefold(k)
                        .chars()
                        .filter(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
                        .collect();
                    if let Some((_, field)) = COMMON_KEYS.iter().find(|(key, _)| *key == nk) {
                        let i = fidx(field);
                        if d[i].len() < MAX_CANDIDATES_PER_KIND {
                            for c in normalized_values(field, child) {
                                if !d[i].contains(&c) {
                                    d[i].push(c);
                                }
                                if d[i].len() >= MAX_CANDIDATES_PER_KIND {
                                    break;
                                }
                            }
                        }
                    }
                    if depth < MAX_PAYLOAD_DEPTH && (child.is_object() || child.is_array()) {
                        queue.push_back((child, depth + 1));
                    }
                }
            }
            Json::Array(a) => {
                let limit = MAX_PAYLOAD_NODES - visited;
                for child in a.iter().take(limit) {
                    visited += 1;
                    if depth < MAX_PAYLOAD_DEPTH && (child.is_object() || child.is_array()) {
                        queue.push_back((child, depth + 1));
                    }
                }
            }
            _ => {}
        }
    }
    d
}

fn parse_text_label(line: &str) -> Option<(&'static str, String)> {
    if chars(line) > MAX_TEXT_LINE_LENGTH {
        return None;
    }
    let mut text = py_strip(line);
    if text.starts_with(['-', '*']) {
        text = text[1..].trim_start_matches(py_isspace).to_string();
    }
    let sep = [text.find(':'), text.find('=')]
        .into_iter()
        .flatten()
        .min()?;
    let label = py_strip(&text[..sep]).to_lowercase();
    if chars(&label) > MAX_TEXT_LABEL_LENGTH {
        return None;
    }
    let field = TEXT_LABELS.iter().find(|(l, _)| *l == label)?.1;
    let value = py_strip(&text[sep + 1..]);
    if value.is_empty() || chars(&value) > MAX_IDENTITY_LENGTH {
        return None;
    }
    Some((field, value))
}

fn discover_text(text: &str) -> Vec<(&'static str, Vec<Cand>)> {
    let mut d: Vec<(&'static str, Vec<Cand>)> = Vec::new();
    for line in super::cipp::splitlines(truncate_chars(text, MAX_TEXT_LENGTH))
        .into_iter()
        .take(MAX_TEXT_TOKENS)
    {
        let Some((field, raw)) = parse_text_label(&line) else {
            continue;
        };
        let pos = d.iter().position(|(f, _)| *f == field);
        if pos.is_some_and(|p| d[p].1.len() >= MAX_CANDIDATES_PER_KIND) {
            continue;
        }
        for c in normalized_values(field, &Json::String(raw)) {
            let p = match d.iter().position(|(f, _)| *f == field) {
                Some(p) => p,
                None => {
                    d.push((field, Vec::new()));
                    d.len() - 1
                }
            };
            if !d[p].1.contains(&c) {
                d[p].1.push(c);
            }
            if d[p].1.len() >= MAX_CANDIDATES_PER_KIND {
                break;
            }
        }
    }
    d
}

/// `extract_configuration_hints(payload, mapped_values, title=, description=)`.
pub fn extract_hints(
    payload: &Json,
    mapped: &serde_json::Map<String, Json>,
    title: &str,
    description: &str,
) -> Hints {
    let mut v = discover_payload(payload);
    let ipi = fidx("ip_addresses");
    for c in text_ips(&Json::String(title.into()))
        .into_iter()
        .chain(text_ips(&Json::String(description.into())))
    {
        let c = Cand::S(c);
        if !v[ipi].contains(&c) && v[ipi].len() < MAX_CANDIDATES_PER_KIND {
            v[ipi].push(c);
        }
    }
    for text in [title, description] {
        for (field, cands) in discover_text(text) {
            let i = fidx(field);
            for c in cands {
                if !v[i].contains(&c) && v[i].len() < MAX_CANDIDATES_PER_KIND {
                    v[i].push(c);
                }
            }
        }
    }
    for (key, field) in MAPPED_KEYS {
        if let Some(val) = mapped.get(key) {
            v[fidx(field)] = normalized_values(field, val);
        }
    }
    let ids: Vec<Cand> = v[0]
        .iter()
        .filter(|c| matches!(c, Cand::I(_)))
        .cloned()
        .collect();
    v[0] = ids;
    for list in v.iter_mut().skip(1) {
        list.retain(|c| matches!(c, Cand::S(_)));
    }
    Hints(v)
}

const MATCH_FIELDS: [(&str, &str, &str); 7] = [
    ("configuration_ids", "id", "configuration_id"),
    (
        "device_identifiers",
        "deviceIdentifier",
        "device_identifier",
    ),
    ("serial_numbers", "serialNumber", "serial"),
    ("mac_addresses", "macAddress", "mac"),
    ("tag_numbers", "tagNumber", "tag"),
    ("ip_addresses", "ipAddress", "ip"),
    ("names", "name", "name"),
];
const STRONG: [&str; 5] = [
    "configuration_id",
    "device_identifier",
    "serial",
    "mac",
    "tag",
];

pub struct MatchResult {
    pub status: &'static str,
    pub configuration_id: Option<i64>,
    pub match_type: Option<&'static str>,
}

fn int_field(v: Option<&Json>) -> Option<i64> {
    match v {
        Some(Json::Number(n)) if !n.to_string().contains(['.', 'e', 'E']) => n.as_i64(),
        _ => None,
    }
}

/// `select_configuration(configurations, company_id, hints)`.
pub fn select(configurations: &[Json], company_id: i64, hints: &Hints) -> MatchResult {
    let r = |status, configuration_id, match_type| MatchResult {
        status,
        configuration_id,
        match_type,
    };
    if !hints.has_identifiers() {
        return r("no_identifiers", None, None);
    }
    if company_id <= 0 {
        return r("no_match", None, None);
    }
    let mut eligible: Vec<(i64, &Json)> = Vec::new();
    let mut truncated = false;
    for (i, c) in configurations.iter().enumerate() {
        if i >= MAX_CONFIGURATIONS {
            truncated = true;
            break;
        }
        if !c.is_object() || c.get("activeFlag") != Some(&Json::Bool(true)) {
            continue;
        }
        let Some(id) = int_field(c.get("id")).filter(|i| *i > 0) else {
            continue;
        };
        if int_field(
            c.get("company")
                .and_then(|co| co.as_object())
                .and_then(|co| co.get("id")),
        ) != Some(company_id)
        {
            continue;
        }
        if !eligible.iter().any(|(e, _)| *e == id) {
            eligible.push((id, c));
        }
    }
    let mut evidence: Vec<(&'static str, BTreeSet<i64>)> = Vec::new();
    for (hf, api, mt) in MATCH_FIELDS {
        let expected: BTreeSet<Cand> = normalized_values(hf, &cands_json(hints.field(hf)))
            .into_iter()
            .collect();
        if expected.is_empty() {
            continue;
        }
        let matched: BTreeSet<i64> = eligible
            .iter()
            .filter(|(_, c)| {
                normalized_values(hf, c.get(api).unwrap_or(&Json::Null))
                    .iter()
                    .any(|x| expected.contains(x))
            })
            .map(|(id, _)| *id)
            .collect();
        if !matched.is_empty() {
            evidence.push((mt, matched));
        } else if mt == "configuration_id" {
            return r("no_match", None, None);
        }
    }
    if evidence.is_empty() {
        return r("no_match", None, None);
    }
    let mut cands = evidence[0].1.clone();
    for (_, m) in &evidence[1..] {
        cands = cands.intersection(m).cloned().collect();
    }
    let strongest = evidence[0].0;
    if cands.len() == 1 && !truncated {
        return r("matched", cands.into_iter().next(), Some(strongest));
    }
    if !cands.is_empty() {
        return r("ambiguous", None, Some(strongest));
    }
    if evidence.iter().any(|(t, _)| STRONG.contains(t)) {
        return r("conflict", None, None);
    }
    r("ambiguous", None, None)
}

/// `_configuration_searches(hints)` (tasks.py): None when more than 16 lookups would be needed.
pub fn searches(h: &Hints) -> Option<Vec<(String, Json)>> {
    const SEARCH_FIELDS: [(&str, &str); 7] = [
        ("id", "configuration_ids"),
        ("deviceIdentifier", "device_identifiers"),
        ("serialNumber", "serial_numbers"),
        ("macAddress", "mac_addresses"),
        ("tagNumber", "tag_numbers"),
        ("ipAddress", "ip_addresses"),
        ("name", "names"),
    ];
    let mut out = Vec::new();
    for (api, hf) in SEARCH_FIELDS {
        for v in h.field(hf) {
            let mut values = vec![v.to_json()];
            if let (true, Cand::S(s)) = (api == "macAddress", v)
                && s.chars().count() == 12
            {
                let o: Vec<&str> = (0..6).map(|i| &s[i * 2..i * 2 + 2]).collect();
                values = vec![
                    Json::String(s.clone()),
                    Json::String(o.join(":")),
                    Json::String(o.join("-")),
                    Json::String(format!("{}.{}.{}", &s[0..4], &s[4..8], &s[8..12])),
                ];
            }
            out.extend(values.into_iter().map(|q| (api.to_string(), q)));
        }
    }
    (out.len() <= 16).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extracts_and_selects() {
        let p = json!({"host": {"IP": "10.0.0.5:443", "macAddress": "AA-BB-CC-DD-EE-01"}, "hostname": "SRV-01"});
        let h = extract_hints(
            &p,
            &serde_json::Map::new(),
            "Alert 10.0.0.6",
            "Serial Number: abc123\nother: x",
        );
        assert_eq!(
            h.field("ip_addresses"),
            &[Cand::S("10.0.0.5".into()), Cand::S("10.0.0.6".into())]
        );
        assert_eq!(h.field("mac_addresses"), &[Cand::S("aabbccddee01".into())]);
        assert_eq!(h.field("serial_numbers"), &[Cand::S("abc123".into())]);
        assert_eq!(h.field("names"), &[Cand::S("srv-01".into())]);
        let cfgs = vec![
            json!({"id": 7, "activeFlag": true, "company": {"id": 3}, "macAddress": "aa:bb:cc:dd:ee:01", "name": "srv-01"}),
        ];
        let m = select(&cfgs, 3, &h);
        assert_eq!((m.status, m.configuration_id), ("matched", Some(7)));
        assert_eq!(searches(&h).map(|s| s.len()), Some(8));
    }
}
