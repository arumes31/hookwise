//! Microsoft Entra ID sign-in (auth_entra.py): configuration, the client secret file, and the
//! authorization code flow with PKCE that msal ran (`initiate_auth_code_flow`,
//! `acquire_token_by_auth_code_flow`), with the same requests to login.microsoftonline.com.
//!
//! Like msal 1.39, the ID token from the token endpoint (reached over TLS) is only decoded and its
//! nonce compared; `validate` (JWKS signature, iss, aud, exp/nbf) exists but is not part of the
//! flow, so sign-in accepts exactly what the Python app accepted.

use base64::Engine;
use base64::engine::general_purpose::{URL_SAFE, URL_SAFE_NO_PAD};
use serde_json::{Map, Value as Json, json};
use sha2::{Digest, Sha256};

/// `AUTORITAET` without the tenant.
pub const AUTHORITY_HOST: &str = "https://login.microsoftonline.com";
pub const SESSION_FLOW: &str = "entra_flow";
const SKEW: i64 = 120;

/// `_secret_lesen`: the client secret comes only from a mounted file.
pub fn read_secret(path: &str) -> Option<String> {
    if path.is_empty() {
        return None;
    }
    match std::fs::read_to_string(path) {
        Ok(s) => Some(s.trim().to_string()).filter(|s| !s.is_empty()),
        Err(_) => {
            tracing::error!("Entra: Secret-Datei {path} nicht lesbar");
            None
        }
    }
}

/// `_konfiguration()`.
#[derive(Debug, Clone)]
pub struct Config {
    pub tenant: String,
    pub client: String,
    pub secret_file: String,
    pub redirect: String,
    pub scopes: String,
}

impl Config {
    pub fn from_env() -> Config {
        let env = |k: &str, d: &str| {
            std::env::var(k)
                .unwrap_or_else(|_| d.into())
                .trim()
                .to_string()
        };
        Config {
            tenant: env("ENTRA_TENANT_ID", ""),
            client: env("ENTRA_CLIENT_ID", ""),
            secret_file: env("ENTRA_CLIENT_SECRET_FILE", ""),
            redirect: env("ENTRA_REDIRECT_URL", ""),
            scopes: env("ENTRA_SCOPES", "openid profile email"),
        }
    }

    /// The scopes hookwise passes to msal, decorated as `_decorate_scope` does (sorted on the wire).
    /// Err when a reserved scope is left (msal raises ValueError).
    pub fn decorated_scopes(&self) -> anyhow::Result<Vec<String>> {
        let mut set: std::collections::BTreeSet<String> = self
            .scopes
            .split_whitespace()
            .filter(|s| !["openid", "profile", "email"].contains(s))
            .map(str::to_string)
            .collect();
        if set.contains("offline_access") {
            anyhow::bail!("You cannot use any scope value that is reserved.");
        }
        set.extend(["openid", "profile", "offline_access"].map(String::from));
        Ok(set.into_iter().collect())
    }
}

pub fn client() -> reqwest::Client {
    reqwest::Client::new()
}

/// `tenant_discovery`: the tenant's OpenID configuration (msal fetches it on every client build).
pub async fn discovery(http: &reqwest::Client, host: &str, tenant: &str) -> anyhow::Result<Json> {
    let url = format!("{host}/{tenant}/v2.0/.well-known/openid-configuration");
    let resp = http.get(&url).send().await?;
    let status = resp.status().as_u16();
    let text = resp.text().await?;
    if status == 200 {
        return Ok(crate::pyjson::loads(&text)?);
    }
    anyhow::bail!("OIDC Discovery failed on {url}. HTTP status: {status}, Error: {text}")
}

fn quote_plus(s: &str) -> String {
    crate::web::quote(s, " ").replace(' ', "+")
}

fn random_from(alphabet: &[u8], n: usize) -> String {
    use rand::Rng;
    let mut rng = rand::rng();
    (0..n)
        .map(|_| alphabet[rng.random_range(0..alphabet.len())] as char)
        .collect()
}

pub fn nonce_hash(nonce: &str) -> String {
    hex::encode(Sha256::digest(nonce.as_bytes()))
}

/// `initiate_auth_code_flow`: the flow dict stored in the session, with `auth_uri`.
pub fn initiate(cfg: &Config, authorization_endpoint: &str) -> anyhow::Result<Json> {
    let scope = cfg.decorated_scopes()?;
    let verifier = random_from(
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~",
        43,
    );
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let state = crate::user_sessions::token_urlsafe(16);
    let nonce = crate::user_sessions::token_urlsafe(16);
    let params = [
        ("client_id", cfg.client.clone()),
        ("response_type", "code".to_string()),
        ("redirect_uri", cfg.redirect.clone()),
        ("scope", scope.join(" ")),
        ("state", state.clone()),
        ("code_challenge", challenge),
        ("code_challenge_method", "S256".to_string()),
        ("nonce", nonce_hash(&nonce)),
        ("client_info", "1".to_string()),
    ];
    let query = params
        .iter()
        .map(|(k, v)| format!("{k}={}", quote_plus(v)))
        .collect::<Vec<_>>()
        .join("&");
    let sep = if authorization_endpoint.contains('?') {
        '&'
    } else {
        '?'
    };
    Ok(json!({
        "state": state,
        "redirect_uri": cfg.redirect,
        "scope": scope,
        "auth_uri": format!("{authorization_endpoint}{sep}{query}"),
        "code_verifier": verifier,
        "nonce": nonce,
        "claims_challenge": null,
    }))
}

/// What `acquire_token_by_auth_code_flow` ended with.
#[derive(Debug)]
pub enum Exchange {
    /// The result dict carried "error" (auth response or token endpoint): the refusal text.
    Error(String),
    /// Success: `id_token_claims` or {} when the response had no ID token.
    Claims(Map<String, Json>),
}

/// Python `str()` of a JSON value from a response.
pub fn py_str(v: &Json) -> String {
    match v {
        Json::String(s) => s.clone(),
        Json::Null => "None".into(),
        Json::Bool(b) => if *b { "True" } else { "False" }.into(),
        other => crate::pyjson::dumps(other, crate::pyjson::DUMPS),
    }
}

fn decode_part(raw: &str) -> anyhow::Result<Vec<u8>> {
    let padded = format!("{raw}{}", "=".repeat((4 - raw.len() % 4) % 4));
    Ok(URL_SAFE.decode(padded)?)
}

/// The second leg. Err is every case where msal raised (or validation failed): "token exchange failed".
pub async fn exchange(
    http: &reqwest::Client,
    cfg: &Config,
    secret: &str,
    discovery: &Json,
    flow: &Json,
    args: &[(String, String)],
) -> anyhow::Result<Exchange> {
    let arg = |k: &str| args.iter().find(|(n, _)| n == k).map(|(_, v)| v.as_str());
    let Some(flow) = flow.as_object() else {
        anyhow::bail!("auth_code_flow is not a dict")
    };
    let state = flow
        .get("state")
        .filter(|v| crate::rbac::truthy(v))
        .ok_or_else(|| anyhow::anyhow!("state missing from auth_code_flow"))?;
    if state.as_str() != arg("state") {
        anyhow::bail!("state mismatch");
    }
    if let Some(code) = arg("code").filter(|c| !c.is_empty()) {
        let token_endpoint = discovery
            .get("token_endpoint")
            .and_then(Json::as_str)
            .ok_or_else(|| anyhow::anyhow!("token_endpoint not found"))?;
        let scope = match flow.get("scope") {
            Some(Json::Array(a)) => {
                let mut s: Vec<String> = a.iter().map(py_str).collect();
                s.sort();
                s.join(" ")
            }
            Some(Json::String(s)) => s.clone(),
            _ => String::new(),
        };
        let mut form = vec![
            ("client_id", cfg.client.clone()),
            ("grant_type", "authorization_code".into()),
            ("client_info", "1".into()),
            ("client_secret", secret.to_string()),
            ("code", code.to_string()),
            (
                "redirect_uri",
                flow.get("redirect_uri").map(py_str).unwrap_or_default(),
            ),
            ("scope", scope),
            (
                "code_verifier",
                flow.get("code_verifier").map(py_str).unwrap_or_default(),
            ),
        ];
        form.retain(|(_, v)| !v.is_empty());
        let body = form
            .iter()
            .map(|(k, v)| format!("{k}={}", quote_plus(v)))
            .collect::<Vec<_>>()
            .join("&");
        let mut req = http
            .post(token_endpoint)
            .header("Accept", "application/json")
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(body);
        if let Some(info) = arg("client_info").filter(|c| !c.is_empty()) {
            let info: Json = serde_json::from_slice(&decode_part(info)?)?;
            if let (Some(uid), Some(utid)) = (info.get("uid"), info.get("utid")) {
                req = req.header(
                    "X-AnchorMailbox",
                    format!("Oid:{}@{}", py_str(uid), py_str(utid)),
                );
            }
        }
        let resp = req.send().await?;
        if resp.status().as_u16() >= 500 {
            anyhow::bail!("token endpoint answered {}", resp.status());
        }
        let result = crate::pyjson::loads(&resp.text().await?)?;
        let Some(result) = result.as_object() else {
            anyhow::bail!("token response is not an object")
        };
        if result.contains_key("error") {
            let text = result
                .get("error_description")
                .filter(|v| crate::rbac::truthy(v))
                .or(result.get("error"))
                .map(py_str)
                .unwrap_or_default();
            return Ok(Exchange::Error(text));
        }
        let Some(id_token) = result.get("id_token") else {
            return Ok(Exchange::Claims(Map::new()));
        };
        let id_token = id_token
            .as_str()
            .ok_or_else(|| anyhow::anyhow!("id_token is not a string"))?;
        let claims = claims_of(id_token)?;
        let expected = nonce_hash(&flow.get("nonce").map(py_str).unwrap_or_default());
        if claims.get("nonce").and_then(Json::as_str) != Some(expected.as_str()) {
            anyhow::bail!("The nonce in id token should match our nonce");
        }
        return Ok(Exchange::Claims(claims));
    }
    if let Some(error) = arg("error").filter(|c| !c.is_empty()) {
        let text = arg("error_description")
            .filter(|d| !d.is_empty())
            .unwrap_or(error);
        return Ok(Exchange::Error(text.to_string()));
    }
    anyhow::bail!("auth_response must contain either \"code\" or \"error\"")
}

/// `_decode_id_token_claims`.
pub fn claims_of(id_token: &str) -> anyhow::Result<Map<String, Json>> {
    let payload = id_token
        .split('.')
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("malformed id_token"))?;
    match crate::pyjson::loads(std::str::from_utf8(&decode_part(payload)?)?)? {
        Json::Object(m) => Ok(m),
        _ => anyhow::bail!("id_token claims are not an object"),
    }
}

fn num(v: Option<&Json>) -> Option<i64> {
    v.and_then(|v| v.as_i64().or_else(|| v.as_f64().map(|f| f as i64)))
}

/// RS256 signature against the JWKS key with the token's `kid`, then iss, aud, exp and nbf (120 s skew).
pub fn validate(
    id_token: &str,
    jwks: &Json,
    issuer: &str,
    client_id: &str,
    now: i64,
) -> anyhow::Result<()> {
    use rsa::pkcs1v15::{Signature, VerifyingKey};
    use rsa::signature::Verifier;
    let parts: Vec<&str> = id_token.split('.').collect();
    let [header, payload, sig] = parts[..] else {
        anyhow::bail!("malformed id_token")
    };
    let header: Json = serde_json::from_slice(&decode_part(header)?)?;
    if header.get("alg").and_then(Json::as_str) != Some("RS256") {
        anyhow::bail!("unsupported id_token algorithm");
    }
    let kid = header.get("kid").and_then(Json::as_str);
    let key = jwks
        .get("keys")
        .and_then(Json::as_array)
        .into_iter()
        .flatten()
        .find(|k| {
            k.get("kty").and_then(Json::as_str) == Some("RSA")
                && k.get("kid").and_then(Json::as_str) == kid
        })
        .ok_or_else(|| anyhow::anyhow!("no JWKS key for the id_token"))?;
    let field = |k: &str| -> anyhow::Result<rsa::BigUint> {
        let raw = key
            .get(k)
            .and_then(Json::as_str)
            .ok_or_else(|| anyhow::anyhow!("JWKS key without {k}"))?;
        Ok(rsa::BigUint::from_bytes_be(&decode_part(raw)?))
    };
    let public = rsa::RsaPublicKey::new(field("n")?, field("e")?)?;
    let signature = Signature::try_from(decode_part(sig)?.as_slice())?;
    VerifyingKey::<Sha256>::new(public)
        .verify(format!("{}.{payload}", parts[0]).as_bytes(), &signature)?;
    let claims = claims_of(id_token)?;
    if claims.get("iss").and_then(Json::as_str) != Some(issuer) || issuer.is_empty() {
        anyhow::bail!("id_token issuer mismatch");
    }
    let aud_ok = match claims.get("aud") {
        Some(Json::String(a)) => a == client_id,
        Some(Json::Array(a)) => a.iter().any(|x| x.as_str() == Some(client_id)),
        _ => false,
    };
    if !aud_ok {
        anyhow::bail!("id_token audience mismatch");
    }
    match num(claims.get("exp")) {
        Some(exp) if now - SKEW <= exp => {}
        _ => anyhow::bail!("id_token expired"),
    }
    if num(claims.get("nbf")).is_some_and(|nbf| now + SKEW < nbf) {
        anyhow::bail!("id_token not yet valid");
    }
    Ok(())
}

/// `_app_rolle_ermitteln`: Err for an invalid mapping (ValueError), None without a known role.
/// The configured App Role values do not map to exactly viewer and operator.
#[derive(Debug, PartialEq)]
pub struct InvalidMapping;

pub fn app_role(
    claims: &Map<String, Json>,
    mapping: &[(String, String)],
) -> Result<Option<&'static str>, InvalidMapping> {
    let values: std::collections::BTreeSet<&str> =
        mapping.iter().map(|(_, r)| r.as_str()).collect();
    if values != ["operator", "viewer"].into_iter().collect() {
        return Err(InvalidMapping);
    }
    let Some(Json::Array(roles)) = claims.get("roles") else {
        return Ok(None);
    };
    if !roles.iter().all(Json::is_string) {
        return Ok(None);
    }
    let hits: Vec<&str> = roles
        .iter()
        .filter_map(|r| {
            mapping
                .iter()
                .find(|(v, _)| Some(v.as_str()) == r.as_str())
                .map(|(_, k)| k.as_str())
        })
        .collect();
    Ok(if hits.contains(&"operator") {
        Some("operator")
    } else if hits.contains(&"viewer") {
        Some("viewer")
    } else {
        None
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use rsa::pkcs1v15::SigningKey;
    use rsa::signature::{SignatureEncoding, Signer};
    use rsa::traits::PublicKeyParts;

    fn key() -> rsa::RsaPrivateKey {
        rsa::RsaPrivateKey::new(&mut rsa::rand_core::OsRng, 1024).unwrap()
    }

    pub fn jwks_for(k: &rsa::RsaPrivateKey) -> Json {
        let p = k.to_public_key();
        json!({"keys": [{"kty": "RSA", "kid": "k1", "n": URL_SAFE_NO_PAD.encode(p.n().to_bytes_be()), "e": URL_SAFE_NO_PAD.encode(p.e().to_bytes_be())}]})
    }

    pub fn sign(k: &rsa::RsaPrivateKey, claims: &Json) -> String {
        let h = URL_SAFE_NO_PAD.encode(br#"{"alg":"RS256","kid":"k1","typ":"JWT"}"#);
        let p = URL_SAFE_NO_PAD.encode(claims.to_string());
        let s = SigningKey::<Sha256>::new(k.clone()).sign(format!("{h}.{p}").as_bytes());
        format!("{h}.{p}.{}", URL_SAFE_NO_PAD.encode(s.to_bytes()))
    }

    const ISS: &str = "https://login.microsoftonline.com/tid-1/v2.0";

    #[test]
    fn validates_signature_and_claims() {
        let k = key();
        let jwks = jwks_for(&k);
        let good = json!({"iss": ISS, "aud": "client-1", "exp": 2000, "nbf": 1000});
        assert!(validate(&sign(&k, &good), &jwks, ISS, "client-1", 1500).is_ok());
        assert!(
            validate(&sign(&k, &good), &jwks, ISS, "client-2", 1500).is_err(),
            "aud"
        );
        assert!(
            validate(
                &sign(&k, &good),
                &jwks,
                "https://other/v2.0",
                "client-1",
                1500
            )
            .is_err(),
            "iss"
        );
        assert!(
            validate(&sign(&k, &good), &jwks, ISS, "client-1", 2121).is_err(),
            "exp"
        );
        assert!(
            validate(&sign(&k, &good), &jwks, ISS, "client-1", 2119).is_ok(),
            "exp skew"
        );
        assert!(
            validate(&sign(&k, &good), &jwks, ISS, "client-1", 870).is_err(),
            "nbf"
        );
        let other = key();
        assert!(
            validate(&sign(&other, &good), &jwks, ISS, "client-1", 1500).is_err(),
            "signature"
        );
        let t = sign(&k, &good);
        let mut parts: Vec<&str> = t.split('.').collect();
        let forged =
            URL_SAFE_NO_PAD.encode(json!({"iss": ISS, "aud": "client-1", "exp": 9999}).to_string());
        parts[1] = &forged;
        assert!(
            validate(&parts.join("."), &jwks, ISS, "client-1", 1500).is_err(),
            "tampered payload"
        );
    }

    #[test]
    fn auth_uri_like_msal() {
        let cfg = Config {
            tenant: "t".into(),
            client: "c id".into(),
            secret_file: String::new(),
            redirect: "https://h/auth/entra/callback".into(),
            scopes: "openid profile email".into(),
        };
        let flow = initiate(
            &cfg,
            "https://login.microsoftonline.com/t/oauth2/v2.0/authorize",
        )
        .unwrap();
        let uri = flow["auth_uri"].as_str().unwrap();
        let nonce = flow["nonce"].as_str().unwrap();
        let state = flow["state"].as_str().unwrap();
        let verifier = flow["code_verifier"].as_str().unwrap();
        assert_eq!(verifier.len(), 43);
        let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
        assert_eq!(
            uri,
            format!(
                "https://login.microsoftonline.com/t/oauth2/v2.0/authorize?client_id=c+id&response_type=code&redirect_uri=https%3A%2F%2Fh%2Fauth%2Fentra%2Fcallback&scope=offline_access+openid+profile&state={state}&code_challenge={challenge}&code_challenge_method=S256&nonce={}&client_info=1",
                nonce_hash(nonce)
            )
        );
        assert_eq!(
            flow["scope"],
            json!(["offline_access", "openid", "profile"])
        );
        let bad = Config {
            scopes: "offline_access".into(),
            ..cfg
        };
        assert!(initiate(&bad, "x").is_err());
    }

    #[test]
    fn app_role_mapping() {
        let m = vec![
            ("V".to_string(), "viewer".to_string()),
            ("O".to_string(), "operator".to_string()),
        ];
        let c = |r: Json| json!({ "roles": r }).as_object().unwrap().clone();
        assert_eq!(
            app_role(&c(json!(["V", "O", "x"])), &m),
            Ok(Some("operator"))
        );
        assert_eq!(app_role(&c(json!(["V"])), &m), Ok(Some("viewer")));
        assert_eq!(app_role(&c(json!(["v"])), &m), Ok(None));
        assert_eq!(app_role(&c(json!(["V", 1])), &m), Ok(None));
        assert_eq!(app_role(&c(json!("V")), &m), Ok(None));
        assert_eq!(
            app_role(&c(json!(["V"])), &[("V".into(), "operator".into())]),
            Err(InvalidMapping)
        );
    }

    /// The whole second leg against a local stand-in for login.microsoftonline.com.
    #[tokio::test]
    async fn exchange_against_local_authority() {
        use axum::routing::{get, post};
        let k = key();
        let jwks = jwks_for(&k);
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let cfg = Config {
            tenant: "tid-1".into(),
            client: "client-1".into(),
            secret_file: String::new(),
            redirect: "https://h/cb".into(),
            scopes: "openid".into(),
        };
        let token_state = std::sync::Arc::new(std::sync::Mutex::new(Json::Null));
        let seen = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
        let (ts, sn, b2, jw) = (
            token_state.clone(),
            seen.clone(),
            base.clone(),
            jwks.clone(),
        );
        let app = axum::Router::new()
            .route(
                "/tid-1/v2.0/.well-known/openid-configuration",
                get(move || {
                    let b = b2.clone();
                    async move {
                        axum::Json(json!({"issuer": ISS, "authorization_endpoint": format!("{b}/authorize"), "token_endpoint": format!("{b}/token"), "jwks_uri": format!("{b}/keys")}))
                    }
                }),
            )
            .route("/keys", get(move || { let j = jw.clone(); async move { axum::Json(j) } }))
            .route(
                "/token",
                post(move |body: String| {
                    let (ts, sn) = (ts.clone(), sn.clone());
                    async move {
                        *sn.lock().unwrap() = body;
                        axum::Json(ts.lock().unwrap().clone())
                    }
                }),
            );
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        let http = client();
        let disc = discovery(&http, &base, "tid-1").await.unwrap();
        let flow = initiate(&cfg, disc["authorization_endpoint"].as_str().unwrap()).unwrap();
        let state = flow["state"].as_str().unwrap().to_string();
        let nonce = nonce_hash(flow["nonce"].as_str().unwrap());
        let args = |pairs: &[(&str, &str)]| {
            pairs
                .iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect::<Vec<_>>()
        };
        let now = chrono::Utc::now().timestamp();
        let claims = json!({"iss": ISS, "aud": "client-1", "exp": now + 600, "nbf": now - 10, "nonce": nonce, "tid": "tid-1", "oid": "o1", "roles": ["Hookwise.Viewer"]});

        *token_state.lock().unwrap() = json!({"id_token": sign(&k, &claims), "access_token": "a"});
        match exchange(
            &http,
            &cfg,
            "s3cret",
            &disc,
            &flow,
            &args(&[("code", "abc"), ("state", &state)]),
        )
        .await
        .unwrap()
        {
            Exchange::Claims(c) => assert_eq!(c.get("oid"), Some(&json!("o1"))),
            other => panic!("{other:?}"),
        }
        let body = seen.lock().unwrap().clone();
        assert!(body.starts_with("client_id=client-1&grant_type=authorization_code&client_info=1&client_secret=s3cret&code=abc&redirect_uri=https%3A%2F%2Fh%2Fcb&scope=offline_access+openid+profile&code_verifier="), "{body}");

        assert!(
            exchange(
                &http,
                &cfg,
                "s",
                &disc,
                &flow,
                &args(&[("code", "abc"), ("state", "other")])
            )
            .await
            .is_err(),
            "state"
        );
        assert!(
            exchange(&http, &cfg, "s", &disc, &flow, &args(&[("state", &state)]))
                .await
                .is_err(),
            "neither code nor error"
        );
        match exchange(
            &http,
            &cfg,
            "s",
            &disc,
            &flow,
            &args(&[
                ("state", &state),
                ("error", "access_denied"),
                ("error_description", ""),
            ]),
        )
        .await
        .unwrap()
        {
            Exchange::Error(t) => assert_eq!(t, "access_denied"),
            other => panic!("{other:?}"),
        }
        *token_state.lock().unwrap() =
            json!({"error": "invalid_grant", "error_description": "AADSTS70000: bad code"});
        match exchange(
            &http,
            &cfg,
            "s",
            &disc,
            &flow,
            &args(&[("code", "abc"), ("state", &state)]),
        )
        .await
        .unwrap()
        {
            Exchange::Error(t) => assert_eq!(t, "AADSTS70000: bad code"),
            other => panic!("{other:?}"),
        }
        let mut wrong_nonce = claims.clone();
        wrong_nonce["nonce"] = json!("x");
        *token_state.lock().unwrap() = json!({"id_token": sign(&k, &wrong_nonce)});
        assert!(
            exchange(
                &http,
                &cfg,
                "s",
                &disc,
                &flow,
                &args(&[("code", "abc"), ("state", &state)])
            )
            .await
            .is_err(),
            "nonce"
        );
        *token_state.lock().unwrap() = json!({"id_token": sign(&key(), &claims)});
        // Like msal: the token endpoint's ID token is decoded, not signature-checked.
        assert!(
            exchange(
                &http,
                &cfg,
                "s",
                &disc,
                &flow,
                &args(&[("code", "abc"), ("state", &state)])
            )
            .await
            .is_ok(),
            "decoded like msal"
        );
        *token_state.lock().unwrap() = json!({"access_token": "a"});
        assert!(
            matches!(exchange(&http, &cfg, "s", &disc, &flow, &args(&[("code", "abc"), ("state", &state)])).await.unwrap(), Exchange::Claims(c) if c.is_empty())
        );
        assert!(discovery(&http, &base, "nope").await.is_err());
    }
}
