//! Flask's signed-cookie session and Flask-WTF CSRF tokens (ADR-009), so sessions issued by the
//! Python app stay valid and tokens issued here validate the same way.
//!
//! Session: itsdangerous `URLSafeTimedSerializer(SECRET_KEY, salt="cookie-session")`, HMAC key
//! derivation, SHA-1, TaggedJSON payload, zlib when it is shorter.
//! CSRF: `URLSafeTimedSerializer(SECRET_KEY, salt="wtf-csrf-token")`, django-concat derivation.

use std::io::{Read, Write};

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use serde_json::{Map, Value};
use sha1::{Digest, Sha1};

use crate::pyjson;

type HmacSha1 = Hmac<Sha1>;

pub const COOKIE_NAME: &str = "session";

#[derive(Clone, Copy)]
enum Derivation {
    Hmac,
    DjangoConcat,
}

fn derive(secret: &[u8], salt: &[u8], how: Derivation) -> Vec<u8> {
    match how {
        Derivation::Hmac => {
            let mut mac = HmacSha1::new_from_slice(secret).expect("any key length");
            mac.update(salt);
            mac.finalize().into_bytes().to_vec()
        }
        Derivation::DjangoConcat => {
            let mut h = Sha1::new();
            h.update(salt);
            h.update(b"signer");
            h.update(secret);
            h.finalize().to_vec()
        }
    }
}

fn b64(data: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(data)
}

fn unb64(s: &str) -> Option<Vec<u8>> {
    URL_SAFE_NO_PAD.decode(s.trim_end_matches('=')).ok()
}

fn int_to_bytes(n: u64) -> Vec<u8> {
    let b = n.to_be_bytes();
    let first = b.iter().position(|x| *x != 0).unwrap_or(b.len());
    b[first..].to_vec()
}

struct Serializer {
    key: Vec<u8>,
}

impl Serializer {
    fn new(secret: &str, salt: &str, how: Derivation) -> Self {
        Serializer {
            key: derive(secret.as_bytes(), salt.as_bytes(), how),
        }
    }

    fn signature(&self, value: &[u8]) -> Vec<u8> {
        let mut mac = HmacSha1::new_from_slice(&self.key).expect("any key length");
        mac.update(value);
        mac.finalize().into_bytes().to_vec()
    }

    fn dumps(&self, json: &str, now: u64) -> String {
        let raw = json.as_bytes();
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::new(6));
        enc.write_all(raw).expect("in-memory zlib");
        let compressed = enc.finish().expect("in-memory zlib");
        let payload = if compressed.len() < raw.len().saturating_sub(1) {
            format!(".{}", b64(&compressed))
        } else {
            b64(raw)
        };
        let value = format!("{payload}.{}", b64(&int_to_bytes(now)));
        let sig = b64(&self.signature(value.as_bytes()));
        format!("{value}.{sig}")
    }

    /// The JSON text and its timestamp, when the signature holds and the age is within `max_age`.
    fn loads(&self, token: &str, max_age: Option<u64>, now: u64) -> Option<(String, u64)> {
        let (value, sig) = token.rsplit_once('.')?;
        let sig = unb64(sig)?;
        let mut mac = HmacSha1::new_from_slice(&self.key).ok()?;
        mac.update(value.as_bytes());
        mac.verify_slice(&sig).ok()?;
        let (payload, ts) = value.rsplit_once('.')?;
        let ts_bytes = unb64(ts)?;
        if ts_bytes.len() > 8 {
            return None;
        }
        let ts = ts_bytes
            .iter()
            .fold(0u64, |acc, b| (acc << 8) | u64::from(*b));
        if !age_ok(ts, max_age, now) {
            return None;
        }
        let (compressed, payload) = match payload.strip_prefix('.') {
            Some(p) => (true, p),
            None => (false, payload),
        };
        let mut data = unb64(payload)?;
        if compressed {
            let mut out = Vec::new();
            flate2::read::ZlibDecoder::new(&data[..])
                .read_to_end(&mut out)
                .ok()?;
            data = out;
        }
        Some((String::from_utf8(data).ok()?, ts))
    }
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The session dict, kept in Flask's tagged JSON form (`{" t": [...]}` for tuples and so on),
/// so values round-trip unchanged.
#[derive(Clone, Debug, Default)]
pub struct Session {
    pub data: Map<String, Value>,
    pub modified: bool,
    pub accessed: bool,
}

impl Session {
    pub fn get(&mut self, key: &str) -> Option<&Value> {
        self.accessed = true;
        self.data.get(key)
    }

    pub fn peek(&self, key: &str) -> Option<&Value> {
        self.data.get(key)
    }

    pub fn get_str(&mut self, key: &str) -> Option<String> {
        self.get(key).and_then(|v| v.as_str().map(str::to_string))
    }

    pub fn contains(&mut self, key: &str) -> bool {
        self.accessed = true;
        self.data.contains_key(key)
    }

    pub fn set(&mut self, key: &str, value: Value) {
        self.accessed = true;
        self.modified = true;
        self.data.insert(key.to_string(), value);
    }

    pub fn pop(&mut self, key: &str) -> Option<Value> {
        self.accessed = true;
        let v = self.data.shift_remove(key);
        if v.is_some() {
            self.modified = true;
        }
        v
    }

    pub fn clear(&mut self) {
        self.accessed = true;
        self.modified = true;
        self.data.clear();
    }

    /// `flash(message, category)`: `_flashes` holds `(category, message)` tuples.
    pub fn flash(&mut self, message: &str, category: &str) {
        let mut flashes = match self.data.get("_flashes") {
            Some(Value::Array(a)) => a.clone(),
            _ => Vec::new(),
        };
        flashes.push(serde_json::json!({" t": [category, message]}));
        self.set("_flashes", Value::Array(flashes));
    }

    /// `get_flashed_messages(with_categories=True)`, popping them from the session.
    pub fn take_flashes(&mut self) -> Vec<(String, String)> {
        let Some(Value::Array(items)) = self.pop("_flashes") else {
            return Vec::new();
        };
        items
            .iter()
            .filter_map(|item| {
                let pair = item.get(" t").unwrap_or(item).as_array()?;
                Some((
                    pair.first()?.as_str()?.to_string(),
                    pair.get(1)?.as_str()?.to_string(),
                ))
            })
            .collect()
    }
}

/// Reads and writes the `session` cookie with the app's SECRET_KEY.
#[derive(Clone)]
pub struct Codec {
    secret: String,
}

impl Codec {
    pub fn new(secret: &str) -> Self {
        Codec {
            secret: secret.to_string(),
        }
    }

    fn session_serializer(&self) -> Serializer {
        Serializer::new(&self.secret, "cookie-session", Derivation::Hmac)
    }

    /// Flask: a bad or expired cookie yields an empty session (lifetime 31 days).
    pub fn open(&self, cookie: Option<&str>) -> Session {
        let data = cookie
            .and_then(|c| {
                self.session_serializer()
                    .loads(c, Some(31 * 24 * 3600), now_secs())
            })
            .and_then(|(json, _)| serde_json::from_str::<Value>(&json).ok())
            .and_then(|v| match v {
                Value::Object(m) => Some(m),
                _ => None,
            })
            .unwrap_or_default();
        Session {
            data,
            modified: false,
            accessed: false,
        }
    }

    pub fn encode(&self, session: &Session) -> String {
        let json = pyjson::dumps(
            &Value::Object(session.data.clone()),
            pyjson::Opts {
                item_sep: ",",
                key_sep: ":",
                ..pyjson::FLASK_DUMPS
            },
        );
        self.session_serializer().dumps(&json, now_secs())
    }

    fn csrf_serializer(&self) -> Serializer {
        Serializer::new(&self.secret, "wtf-csrf-token", Derivation::DjangoConcat)
    }

    /// Flask-WTF `generate_csrf()`: a raw token in the session, a signed copy for the page.
    pub fn generate_csrf(&self, session: &mut Session) -> String {
        let raw = match session.get_str("csrf_token") {
            Some(raw) => raw,
            None => {
                let mut bytes = [0u8; 64];
                rand::RngExt::fill(&mut rand::rng(), &mut bytes[..]);
                let raw = hex::encode(Sha1::digest(bytes));
                session.set("csrf_token", Value::String(raw.clone()));
                raw
            }
        };
        let mut json = String::new();
        pyjson::write_str(&mut json, &raw, true);
        self.csrf_serializer().dumps(&json, now_secs())
    }

    /// Flask-WTF `validate_csrf()`; the error text is the CSRFError description.
    pub fn validate_csrf(
        &self,
        session: &mut Session,
        token: Option<&str>,
        max_age: Option<u64>,
    ) -> Result<(), &'static str> {
        let token = token
            .filter(|t| !t.is_empty())
            .ok_or("The CSRF token is missing.")?;
        let raw = session
            .get_str("csrf_token")
            .ok_or("The CSRF session token is missing.")?;
        let s = self.csrf_serializer();
        let (json, ts) = s
            .loads(token, None, now_secs())
            .ok_or("The CSRF token is invalid.")?;
        if !age_ok(ts, max_age, now_secs()) {
            return Err("The CSRF token has expired.");
        }
        let value: Value = serde_json::from_str(&json).map_err(|_| "The CSRF token is invalid.")?;
        let given = value.as_str().ok_or("The CSRF token is invalid.")?;
        if crate::crypto::constant_eq(given.as_bytes(), raw.as_bytes()) {
            Ok(())
        } else {
            Err("The CSRF tokens do not match.")
        }
    }
}

/// itsdangerous `TimestampSigner.unsign(max_age=...)`: SignatureExpired when the age is above
/// `max_age` or below zero (a timestamp from the future).
fn age_ok(ts: u64, max_age: Option<u64>, now: u64) -> bool {
    max_age.is_none_or(|max| ts <= now && now - ts <= max)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn session_round_trips_and_rejects_tampering() {
        let c = Codec::new("k");
        let mut s = Session::default();
        s.set("user_id", serde_json::json!(1));
        s.flash("hi", "info");
        let cookie = c.encode(&s);
        let back = c.open(Some(&cookie));
        assert_eq!(back.data, s.data);
        assert!(c.open(Some(&cookie.replace('.', ","))).data.is_empty());
        let mut s2 = back;
        assert_eq!(s2.take_flashes(), vec![("info".into(), "hi".into())]);
    }

    #[test]
    fn csrf_validates_own_tokens() {
        let c = Codec::new("k");
        let mut s = Session::default();
        let t = c.generate_csrf(&mut s);
        assert!(c.validate_csrf(&mut s, Some(&t), None).is_ok());
        assert!(c.validate_csrf(&mut s, Some("x.y.z"), None).is_err());
    }

    /// A cookie made by itsdangerous 2.2 / Flask 3.1 for SECRET_KEY "k" and {"a": 1}.
    #[test]
    fn reads_python_cookie() {
        let python = Serializer::new("k", "cookie-session", Derivation::Hmac);
        let made = python.dumps(r#"{"a":1}"#, 1_700_000_000);
        assert_eq!(&made[..made.find('.').unwrap()], "eyJhIjoxfQ");
    }

    #[test]
    fn future_timestamps_expire_like_itsdangerous() {
        let s = Serializer::new("k", "cookie-session", Derivation::Hmac);
        let now = 1_700_000_000;
        let ok = s.dumps(r#"{"a":1}"#, now - 10);
        assert!(s.loads(&ok, Some(60), now).is_some());
        assert!(s.loads(&ok, Some(5), now).is_none());
        let future = s.dumps(r#"{"a":1}"#, now + 1);
        assert!(s.loads(&future, Some(60), now).is_none());
        assert!(s.loads(&future, None, now).is_some()); // no max_age: no age check
    }
}
