//! ConnectWise client (client.py): the same requests, query encoding, JSON bodies, retries,
//! error types and messages, and the quota telemetry it caches in Redis.

use std::sync::LazyLock;
use std::time::Duration;

use base64::Engine;
use redis::AsyncCommands;
use serde_json::{Value as Json, json};

/// The client.py exception hierarchy, flattened: `type_name` is the Python class name.
#[derive(Debug, Clone)]
pub struct CwError {
    pub type_name: &'static str,
    pub message: String,
    /// TicketCreationRejected.retryable / ConfigurationRequestError.retryable.
    pub retryable: Option<bool>,
    pub outcome_unknown: bool,
    pub retry_after_seconds: Option<f64>,
}

impl CwError {
    fn new(type_name: &'static str, message: impl Into<String>) -> CwError {
        CwError {
            type_name,
            message: message.into(),
            retryable: None,
            outcome_unknown: false,
            retry_after_seconds: None,
        }
    }
    pub fn not_found(ticket_id: i64) -> CwError {
        CwError::new(
            "TicketNotFoundError",
            format!("Ticket {ticket_id} not found"),
        )
    }
    /// billiard's `SoftTimeLimitExceeded()` (not a ConnectWiseError).
    pub fn soft_time_limit() -> CwError {
        CwError::new(
            crate::worker::SOFT_TIME_LIMIT_EXCEEDED,
            "SoftTimeLimitExceeded()",
        )
    }
    pub fn is_not_found(&self) -> bool {
        self.type_name == "TicketNotFoundError"
    }
    /// `isinstance(e, ConnectWiseError)`.
    pub fn is_connectwise(&self) -> bool {
        !matches!(
            self.type_name,
            "ValueError" | crate::worker::SOFT_TIME_LIMIT_EXCEEDED
        )
    }
}

/// A ConnectWise call in a worker task: billiard's `SoftTimeLimitExceeded()` when the task's
/// soft limit passes during it. client.py catches only RequestException, so it leaves the call
/// as is, whatever the call would have returned or raised.
pub async fn soft<T>(call: impl Future<Output = Result<T, CwError>>) -> Result<T, CwError> {
    soft_ok(call).await?
}

/// [`soft`] for the calls that report a request failure as a value (`false`, `[]`).
pub async fn soft_ok<T>(call: impl Future<Output = T>) -> Result<T, CwError> {
    crate::worker::soft_limited(call)
        .await
        .ok_or_else(CwError::soft_time_limit)
}

impl std::fmt::Display for CwError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CwError {}

/// A `requests.exceptions.RequestException`: with a response for HTTP errors, without for
/// connection failures and exhausted retries.
#[derive(Debug)]
struct ReqErr {
    status: Option<u16>,
    body: Option<String>,
    connect: bool,
    message: String,
}

struct HttpResp {
    status: u16,
    reason: String,
    url: String,
    body: Vec<u8>,
    /// The Retry-After header, for the retry policy.
    retry_after: Option<String>,
}

impl HttpResp {
    fn ok(&self) -> bool {
        self.status < 400
    }
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
    /// `response.raise_for_status()`.
    fn raise_for_status(&self) -> Result<(), ReqErr> {
        if self.status < 400 {
            return Ok(());
        }
        let kind = if self.status < 500 {
            "Client Error"
        } else {
            "Server Error"
        };
        Err(ReqErr {
            status: Some(self.status),
            body: Some(self.text()),
            connect: false,
            message: format!(
                "{} {kind}: {} for url: {}",
                self.status, self.reason, self.url
            ),
        })
    }
    /// `response.json()`; a decode error is a RequestException (requests.JSONDecodeError).
    fn json(&self) -> Result<Json, ReqErr> {
        let text = String::from_utf8_lossy(&self.body);
        crate::pyjson::loads(text.trim_start_matches('\u{feff}')).map_err(|e| ReqErr {
            status: None,
            body: None,
            connect: false,
            message: json_error_message(&e),
        })
    }
}

/// `json.JSONDecodeError` text for the common cases.
fn json_error_message(e: &serde_json::Error) -> String {
    format!(
        "Expecting value: line {} column {} (char {})",
        e.line(),
        e.column(),
        e.column().saturating_sub(1)
    )
}

const QUOTA_ALIASES: [(&str, [&str; 4]); 3] = [
    (
        "limit",
        [
            "x-ratelimit-limit",
            "ratelimit-limit",
            "x-rate-limit-limit",
            "x-quota-limit",
        ],
    ),
    (
        "remaining",
        [
            "x-ratelimit-remaining",
            "ratelimit-remaining",
            "x-rate-limit-remaining",
            "x-quota-remaining",
        ],
    ),
    (
        "reset",
        [
            "x-ratelimit-reset",
            "ratelimit-reset",
            "x-rate-limit-reset",
            "x-quota-reset",
        ],
    ),
];
const CONFIGURATION_QUERY_FIELDS: [&str; 7] = [
    "id",
    "deviceIdentifier",
    "serialNumber",
    "macAddress",
    "tagNumber",
    "ipAddress",
    "name",
];
const CONFIGURATION_RESPONSE_FIELDS: &str =
    "id,name,company,deviceIdentifier,serialNumber,macAddress,tagNumber,ipAddress,activeFlag";
const MAX_CONFIGURATION_MATCH_CRITERIA: usize = 16;
const MAX_CONFIGURATION_MATCH_RESULTS: i64 = 129;

static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    // requests used REQUESTS_CA_BUNDLE / SSL_CERT_FILE when set: added to the webpki roots.
    let mut builder = reqwest::Client::builder();
    for der in crate::netutil::extra_ca_certs() {
        match reqwest::Certificate::from_der(der) {
            Ok(c) => builder = builder.add_root_certificate(c),
            Err(e) => tracing::warn!("extra CA certificate ignored: {e}"),
        }
    }
    builder
        .connect_timeout(Duration::from_secs_f64(env_timeout(
            "CW_CONNECT_TIMEOUT",
            5.0,
        )))
        .read_timeout(Duration::from_secs_f64(env_timeout(
            "CW_READ_TIMEOUT",
            30.0,
        )))
        .redirect(reqwest::redirect::Policy::limited(30))
        .build()
        .expect("http client")
});

fn env_timeout(name: &str, default: f64) -> f64 {
    std::env::var(name)
        .ok()
        .and_then(|v| crate::pyint::parse_float(&v))
        .unwrap_or(default)
        .max(1.0)
}

fn env(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// `urllib.parse.quote_plus` (safe: alphanumerics and `_.-~`).
pub fn quote_plus(s: &str) -> String {
    let mut out = String::new();
    for b in s.as_bytes() {
        match *b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'_' | b'.' | b'-' | b'~' => {
                out.push(*b as char)
            }
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

fn encode_params(params: &[(&str, String)]) -> String {
    params
        .iter()
        .map(|(k, v)| format!("{}={}", quote_plus(k), quote_plus(v)))
        .collect::<Vec<_>>()
        .join("&")
}

/// Python `str.replace("'", "''")`.
fn sq(s: &str) -> String {
    s.replace('\'', "''")
}

pub struct Client {
    pub base_url: String,
    pub status_closed: String,
    status_new: String,
    service_board_name: String,
    headers: Vec<(&'static str, String)>,
    redis: redis::aio::ConnectionManager,
}

impl Client {
    /// `ConnectWiseClient()` from the environment.
    pub fn new(redis: &redis::aio::ConnectionManager) -> Client {
        let company = env("CW_COMPANY").filter(|s| !s.is_empty());
        let public = env("CW_PUBLIC_KEY").filter(|s| !s.is_empty());
        let private = env("CW_PRIVATE_KEY").filter(|s| !s.is_empty());
        let client_id = env("CW_CLIENT_ID").filter(|s| !s.is_empty());
        let mut headers = Vec::new();
        if let (Some(c), Some(p), Some(k)) = (&company, &public, &private) {
            let auth = base64::engine::general_purpose::STANDARD.encode(format!("{c}+{p}:{k}"));
            headers.push(("Authorization", format!("Basic {auth}")));
            headers.push(("Content-Type", "application/json".into()));
            headers.push(("Accept", "application/json".into()));
            if let Some(id) = &client_id {
                headers.push(("clientId", id.clone()));
            }
        }
        Client {
            base_url: env("CW_URL")
                .unwrap_or_else(|| "https://api-na.myconnectwise.net/v4_6_release/apis/3.0".into()),
            status_closed: env("CW_STATUS_CLOSED").unwrap_or_else(|| "Closed".into()),
            status_new: env("CW_STATUS_NEW").unwrap_or_else(|| "New".into()),
            service_board_name: env("CW_SERVICE_BOARD").unwrap_or_else(|| "Service Board".into()),
            headers,
            redis: redis.clone(),
        }
    }

    async fn send_once(
        &self,
        method: &reqwest::Method,
        url: &str,
        body: Option<&Json>,
    ) -> Result<HttpResp, ReqErr> {
        let mut req = HTTP.request(method.clone(), url);
        let mut has_ct = false;
        for (k, v) in &self.headers {
            has_ct |= *k == "Content-Type";
            req = req.header(*k, v);
        }
        if let Some(b) = body {
            if !has_ct {
                req = req.header("Content-Type", "application/json");
            }
            req = req.body(crate::pyjson::dumps(b, crate::pyjson::DUMPS));
        }
        let resp = req.send().await.map_err(|e| ReqErr {
            status: None,
            body: None,
            connect: e.is_connect(),
            message: connection_message(url, &e),
        })?;
        let status = resp.status();
        let headers = resp.headers().clone();
        let body = resp
            .bytes()
            .await
            .map_err(|e| ReqErr {
                status: None,
                body: None,
                connect: e.is_connect(),
                message: connection_message(url, &e),
            })?
            .to_vec();
        self.capture_quota(&headers).await;
        let reason = status.canonical_reason().unwrap_or("").to_string();
        Ok(HttpResp {
            status: status.as_u16(),
            reason,
            url: url.to_string(),
            body,
            retry_after: headers
                .get(reqwest::header::RETRY_AFTER)
                .and_then(|v| v.to_str().ok())
                .map(str::to_string),
        })
    }

    /// One request through client.py's urllib3 `Retry(total=5, backoff_factor=2,
    /// status_forcelist=[429, 500, 502, 503, 504], allowed_methods=[HEAD, GET, OPTIONS],
    /// respect_retry_after_header=True)`: connection errors are retried (read errors only for
    /// those methods); a retried response waits for its Retry-After (seconds or HTTP-date) when it
    /// has one, and 413/429/503 with Retry-After are retried even outside the forcelist; otherwise
    /// the backoff is 0 s, then 4, 8, 16, 32 s (+ up to 0.1 s jitter). Every wait ends at the
    /// task's soft time limit, where the soft limit fires anyway.
    async fn send(
        &self,
        method: reqwest::Method,
        path: &str,
        params: &[(&str, String)],
        body: Option<Json>,
    ) -> Result<HttpResp, ReqErr> {
        // requests' `json=` dumps with allow_nan=False: InvalidJSONError before anything is sent.
        if let Some(v) = body.as_ref().and_then(crate::pyjson::first_non_finite) {
            return Err(ReqErr {
                status: None,
                body: None,
                connect: false,
                message: format!("Out of range float values are not JSON compliant: {v}"),
            });
        }
        let mut url = format!("{}{path}", self.base_url);
        if !params.is_empty() {
            url.push(if url.contains('?') { '&' } else { '?' });
            url.push_str(&encode_params(params));
        }
        let idempotent = matches!(method.as_str(), "GET" | "HEAD" | "OPTIONS");
        let mut errors = 0u32;
        loop {
            let attempt = self.send_once(&method, &url, body.as_ref()).await;
            // Retry.is_retry: the forcelist, or (while retries remain) Retry-After on 413/429/503.
            let retry_status = matches!(&attempt, Ok(r) if idempotent
                && ([429, 500, 502, 503, 504].contains(&r.status)
                    || (errors < 5 && r.retry_after.is_some() && [413, 429, 503].contains(&r.status))));
            let retry_conn = matches!(&attempt, Err(e) if e.connect || idempotent);
            if !(retry_status || retry_conn) {
                return attempt;
            }
            errors += 1;
            if errors > 5 {
                return Err(match attempt {
                    Ok(r) => ReqErr {
                        status: None,
                        body: None,
                        connect: false,
                        message: max_retries_message(
                            &url,
                            &format!("ResponseError('too many {} error responses')", r.status),
                        ),
                    },
                    Err(e) => e,
                });
            }
            // Retry.sleep: a truthy Retry-After wins over the backoff.
            let retry_after = match &attempt {
                Ok(r) => r
                    .retry_after
                    .as_deref()
                    .and_then(|v| retry_after_secs(v, crate::jobs::now_f64())),
                Err(_) => None,
            };
            let wait = match retry_after.filter(|s| *s > 0.0) {
                Some(s) => s,
                None if errors <= 1 => 0.0,
                None => {
                    (2.0 * 2f64.powi(errors as i32 - 1)).min(120.0) + rand::random::<f64>() * 0.1
                }
            };
            let mut wait = Duration::from_secs_f64(wait.min(1e9));
            if let Some(left) = crate::worker::soft_remaining() {
                wait = wait.min(left);
            }
            tokio::time::sleep(wait).await;
        }
    }

    async fn capture_quota(&self, headers: &reqwest::header::HeaderMap) {
        for (metric, aliases) in QUOTA_ALIASES {
            let value = aliases.iter().find_map(|a| {
                let raw = headers.get(*a)?.to_str().ok()?;
                let f = crate::pyint::parse_float(raw)?;
                f.is_finite().then(|| {
                    if f.fract() == 0.0 {
                        format!("{}", f as i128)
                    } else {
                        crate::pyjson::float_repr(f)
                    }
                })
            });
            if let Some(v) = value {
                let mut r = self.redis.clone();
                let _: redis::RedisResult<()> = r
                    .set_ex(format!("hookwise:cw:quota:{metric}"), v, 3600)
                    .await;
            }
        }
    }

    pub async fn find_open_ticket(
        &self,
        summary: &str,
        close_status: Option<&str>,
        company: Option<&str>,
    ) -> Result<Option<Json>, CwError> {
        let mut excluded = vec![
            self.status_closed.clone(),
            "Cancelled".into(),
            "Completed".into(),
        ];
        if let Some(c) = close_status.filter(|c| !c.is_empty()) {
            excluded.push(c.to_string());
        }
        let status_clauses = excluded
            .iter()
            .map(|s| format!("status/name != '{}'", sq(s)))
            .collect::<Vec<_>>()
            .join(" AND ");
        let company_clause = company
            .filter(|c| !c.is_empty())
            .map_or(String::new(), |c| {
                format!("company/identifier = '{}' AND ", sq(c))
            });
        let conditions = format!(
            "closedFlag=false AND {company_clause}{status_clauses} AND summary contains '{}'",
            sq(summary)
        );
        let res: Result<Json, ReqErr> = async {
            let r = self
                .send(
                    reqwest::Method::GET,
                    "/service/tickets",
                    &[("conditions", conditions), ("pageSize", "1".into())],
                    None,
                )
                .await?;
            r.raise_for_status()?;
            r.json()
        }
        .await;
        match res {
            Ok(Json::Array(a)) if !a.is_empty() => Ok(Some(a[0].clone())),
            Ok(_) => Ok(None),
            Err(e) => {
                tracing::error!("Error finding ticket: {}", e.message);
                Err(CwError::new(
                    "TicketRequestError",
                    "Unable to determine whether an open ticket exists",
                ))
            }
        }
    }

    /// `get_ticket`: the ticket JSON (any JSON value), TicketNotFoundError or TicketRequestError.
    pub async fn get_ticket(&self, ticket_id: i64) -> Result<Json, CwError> {
        let res: Result<Json, ReqErr> = async {
            let r = self
                .send(
                    reqwest::Method::GET,
                    &format!("/service/tickets/{ticket_id}"),
                    &[],
                    None,
                )
                .await?;
            if r.status == 404 {
                return Err(ReqErr {
                    status: Some(404),
                    body: None,
                    connect: false,
                    message: String::new(),
                });
            }
            r.raise_for_status()?;
            r.json()
        }
        .await;
        res.map_err(|e| {
            if e.status == Some(404) {
                CwError::not_found(ticket_id)
            } else {
                tracing::error!("Error getting ticket {ticket_id}: {}", e.message);
                CwError::new("TicketRequestError", e.message)
            }
        })
    }

    /// `_build_ticket_payload`; the optional values are the Python objects routing produced.
    #[allow(clippy::too_many_arguments)]
    pub fn build_ticket_payload(
        &self,
        summary: &str,
        description: &str,
        company_id: Option<&str>,
        board: Option<&Json>,
        status: Option<&Json>,
        ticket_type: Option<&Json>,
        subtype: Option<&Json>,
        item: Option<&Json>,
        priority: Option<&Json>,
        severity: Option<&Json>,
        impact: Option<&Json>,
    ) -> Json {
        let truthy = |v: Option<&Json>| v.filter(|v| crate::pyjson::truthy(v)).cloned();
        let mut p = serde_json::Map::new();
        p.insert("summary".into(), json!(summary));
        p.insert("recordType".into(), json!("ServiceTicket"));
        p.insert(
            "board".into(),
            json!({"name": truthy(board).unwrap_or_else(|| json!(self.service_board_name))}),
        );
        p.insert(
            "status".into(),
            json!({"name": truthy(status).unwrap_or_else(|| json!(self.status_new))}),
        );
        p.insert("initialDescription".into(), json!(description));
        if let Some(v) = truthy(ticket_type) {
            p.insert("type".into(), json!({"name": v}));
        }
        if let Some(v) = truthy(subtype) {
            p.insert("subType".into(), json!({"name": v}));
        }
        if let Some(v) = truthy(item) {
            p.insert("item".into(), json!({"name": v}));
        }
        if let Some(v) = truthy(priority) {
            p.insert("priority".into(), json!({"name": v}));
        }
        if let Some(v) = truthy(severity) {
            p.insert("severity".into(), v);
        }
        if let Some(v) = truthy(impact) {
            p.insert("impact".into(), v);
        }
        let target = company_id
            .filter(|c| !c.is_empty())
            .map(str::to_string)
            .or_else(|| env("CW_DEFAULT_COMPANY_ID").filter(|c| !c.is_empty()));
        if let Some(t) = target {
            p.insert("company".into(), json!({"identifier": t}));
        }
        Json::Object(p)
    }

    /// `create_ticket(...)`: the created ticket JSON, or a typed failure.
    pub async fn create_ticket(&self, payload: Json, monitor_name: &str) -> Result<Json, CwError> {
        let res: Result<Json, ReqErr> = async {
            let r = self
                .send(
                    reqwest::Method::POST,
                    "/service/tickets",
                    &[],
                    Some(payload),
                )
                .await?;
            r.raise_for_status()?;
            r.json()
        }
        .await;
        let e = match res {
            Ok(t) => {
                tracing::info!(
                    "Created ticket #{} for {}",
                    t.get("id").map_or("None".into(), crate::pyjson::py_str),
                    monitor_name.escape_default()
                );
                return Ok(t);
            }
            Err(e) => e,
        };
        tracing::error!("Error creating ticket: {}", e.message);
        let Some(status) = e.status else {
            return Err(outcome_unknown(
                "ConnectWise ticket creation outcome is unknown because no response was received"
                    .into(),
            ));
        };
        let mut detail = String::new();
        if let Some(Ok(data)) = e.body.as_deref().map(crate::pyjson::loads) {
            if let Some(Json::Array(errors)) = data.get("errors") {
                let msgs: Vec<String> = errors
                    .iter()
                    .filter_map(|it| it.as_object())
                    .filter_map(|it| it.get("message").filter(|m| crate::pyjson::truthy(m)))
                    .map(|m| crate::pyjson::py_str(m).chars().take(300).collect())
                    .collect();
                detail = msgs.into_iter().take(3).collect::<Vec<_>>().join("; ");
            }
            if detail.is_empty()
                && let Some(m) = data
                    .as_object()
                    .and_then(|o| o.get("message"))
                    .filter(|m| crate::pyjson::truthy(m))
            {
                detail = crate::pyjson::py_str(m).chars().take(500).collect();
            }
        }
        let mut message = format!("ConnectWise rejected ticket creation (HTTP {status})");
        if !detail.is_empty() {
            message.push_str(&format!(": {detail}"));
        }
        if status == 408 || status == 409 || status >= 500 {
            return Err(outcome_unknown(
                message.replace("rejected", "returned an ambiguous response for"),
            ));
        }
        let mut err = CwError::new("TicketCreationRejected", message);
        err.retryable = Some(status == 425 || status == 429);
        Err(err)
    }

    /// `close_ticket`: PATCH the status, then add the resolution note.
    pub async fn close_ticket(
        &self,
        ticket_id: i64,
        resolution: &str,
        status_name: Option<&str>,
    ) -> Result<bool, CwError> {
        let target = status_name
            .filter(|s| !s.is_empty())
            .unwrap_or(&self.status_closed)
            .to_string();
        let patch = json!([{"op": "replace", "path": "/status/name", "value": target}]);
        match self
            .send(
                reqwest::Method::PATCH,
                &format!("/service/tickets/{ticket_id}"),
                &[],
                Some(patch),
            )
            .await
        {
            Ok(r) if r.status == 404 => return Err(CwError::not_found(ticket_id)),
            Ok(r) if !r.ok() => {
                tracing::error!(
                    "Error closing ticket #{ticket_id} with status '{target}': {} - {}",
                    r.status,
                    r.text()
                );
                return Ok(false);
            }
            Ok(_) => {}
            Err(e) => {
                tracing::error!(
                    "Request exception closing ticket #{ticket_id}: {}",
                    e.message
                );
                return Err(CwError::new("TicketRequestError", e.message));
            }
        }
        let note = json!({"text": resolution, "detailDescriptionFlag": true, "internalAnalysisFlag": false, "resolutionFlag": true});
        match self
            .send(
                reqwest::Method::POST,
                &format!("/service/tickets/{ticket_id}/notes"),
                &[],
                Some(note),
            )
            .await
        {
            Ok(r) if r.status != 200 && r.status != 201 => tracing::error!(
                "Error adding closing note to ticket #{ticket_id}: {} - {}",
                r.status,
                r.text()
            ),
            Err(e) => tracing::error!(
                "Request exception adding closing note to ticket #{ticket_id}: {}",
                e.message
            ),
            _ => {}
        }
        Ok(true)
    }

    pub async fn add_ticket_note(&self, ticket_id: i64, text: &str, is_internal: bool) -> bool {
        let note = json!({"text": text, "detailDescriptionFlag": true, "internalAnalysisFlag": is_internal, "resolutionFlag": false});
        match self
            .send(
                reqwest::Method::POST,
                &format!("/service/tickets/{ticket_id}/notes"),
                &[],
                Some(note),
            )
            .await
        {
            Ok(r) if r.status == 200 || r.status == 201 => true,
            Ok(r) => {
                tracing::error!(
                    "Error adding note to ticket #{ticket_id}: {} - {}",
                    r.status,
                    r.text()
                );
                false
            }
            Err(e) => {
                tracing::error!(
                    "Request exception adding note to ticket #{ticket_id}: {}",
                    e.message
                );
                false
            }
        }
    }

    /// The lookup lists: the response JSON (any value), `[]` on a request failure.
    async fn list(&self, path: &str, params: &[(&str, String)]) -> Json {
        let res: Result<Json, ReqErr> = async {
            let r = self.send(reqwest::Method::GET, path, params, None).await?;
            r.raise_for_status()?;
            r.json()
        }
        .await;
        res.unwrap_or_else(|e| {
            tracing::error!("Error fetching {path}: {}", e.message);
            json!([])
        })
    }

    pub async fn get_boards(&self) -> Json {
        self.list("/service/boards", &[]).await
    }
    pub async fn get_priorities(&self) -> Json {
        self.list("/service/priorities", &[]).await
    }
    pub async fn get_board_statuses(&self, board_id: i64) -> Json {
        self.list(&format!("/service/boards/{board_id}/statuses"), &[])
            .await
    }
    pub async fn get_board_types(&self, board_id: i64) -> Json {
        self.list(&format!("/service/boards/{board_id}/types"), &[])
            .await
    }
    pub async fn get_board_subtypes(&self, board_id: i64) -> Json {
        self.list(&format!("/service/boards/{board_id}/subtypes"), &[])
            .await
    }
    pub async fn get_board_items(&self, board_id: i64) -> Json {
        self.list(&format!("/service/boards/{board_id}/items"), &[])
            .await
    }
    pub async fn get_companies(&self, search: Option<&str>) -> Json {
        let mut params = vec![("pageSize", "50".to_string())];
        if let Some(s) = search.filter(|s| !s.is_empty()) {
            let s = sq(s);
            params.push((
                "conditions",
                format!("identifier contains '{s}' OR name contains '{s}'"),
            ));
        }
        self.list("/company/companies", &params).await
    }

    fn configuration_query_clause(field: &str, value: &Json) -> Result<String, CwError> {
        if !CONFIGURATION_QUERY_FIELDS.contains(&field) {
            return Err(CwError::new(
                "ValueError",
                "field is not allowed for configuration lookup",
            ));
        }
        if field == "id" {
            return Ok(format!(
                "{field} = {}",
                positive_id(value, "configuration id")?
            ));
        }
        let Json::String(s) = value else {
            return Err(CwError::new(
                "ValueError",
                "configuration query value must be a string",
            ));
        };
        let v = crate::pystr::strip(s);
        if v.is_empty() || v.chars().count() > 255 {
            return Err(CwError::new(
                "ValueError",
                "configuration query value must contain 1 to 255 characters",
            ));
        }
        Ok(format!("{field} = '{}'", sq(v)))
    }

    /// `find_matching_configurations(company_id, searches)`.
    pub async fn find_matching_configurations(
        &self,
        company_id: i64,
        searches: &[(String, Json)],
    ) -> Result<Vec<Json>, CwError> {
        if company_id <= 0 {
            return Err(CwError::new(
                "ValueError",
                "company_id must be a positive integer",
            ));
        }
        if searches.is_empty() || searches.len() > MAX_CONFIGURATION_MATCH_CRITERIA {
            return Err(CwError::new(
                "ValueError",
                "configuration search requires 1 to 16 criteria",
            ));
        }
        let mut clauses: Vec<String> = Vec::new();
        for (f, v) in searches {
            let c = Self::configuration_query_clause(f, v)?;
            if !clauses.contains(&c) {
                clauses.push(c);
            }
        }
        let conditions = format!(
            "company/id = {company_id} AND activeFlag = true AND ({})",
            clauses.join(" OR ")
        );
        let params = [
            ("conditions", conditions),
            ("fields", CONFIGURATION_RESPONSE_FIELDS.to_string()),
            ("pageSize", MAX_CONFIGURATION_MATCH_RESULTS.to_string()),
        ];
        let r = match self
            .send(
                reqwest::Method::GET,
                "/company/configurations",
                &params,
                None,
            )
            .await
            .and_then(|r| r.raise_for_status().map(|_| r))
        {
            Ok(r) => r,
            Err(e) => return Err(configuration_error("search", e.status, false)),
        };
        let unexpected = || {
            let mut e = CwError::new(
                "ConfigurationRequestError",
                "ConnectWise configuration search returned an unexpected response",
            );
            e.retryable = Some(false);
            e
        };
        match r.json() {
            Ok(Json::Array(items)) if items.iter().all(Json::is_object) => Ok(items),
            Ok(_) => Err(unexpected()),
            // requests.JSONDecodeError is a RequestException: the generic search failure.
            Err(_) => Err(configuration_error("search", None, false)),
        }
    }

    pub async fn is_configuration_attached(
        &self,
        ticket_id: i64,
        configuration_id: i64,
    ) -> Result<bool, CwError> {
        let t = positive_id(&json!(ticket_id), "ticket_id")?;
        let c = positive_id(&json!(configuration_id), "configuration_id")?;
        match self
            .send(
                reqwest::Method::GET,
                &format!("/service/tickets/{t}/configurations/{c}"),
                &[],
                None,
            )
            .await
        {
            Ok(r) if r.status == 404 => Ok(false),
            Ok(r) => match r.raise_for_status() {
                Err(e) => Err(configuration_error("readback", e.status, false)),
                Ok(()) if r.status != 200 => {
                    Err(configuration_error("readback", Some(r.status), false))
                }
                Ok(()) => Ok(true),
            },
            Err(e) => Err(configuration_error("readback", e.status, false)),
        }
    }

    pub async fn attach_configuration(
        &self,
        ticket_id: i64,
        configuration_id: i64,
    ) -> Result<Json, CwError> {
        let t = positive_id(&json!(ticket_id), "ticket_id")?;
        let c = positive_id(&json!(configuration_id), "configuration_id")?;
        let r = match self
            .send(
                reqwest::Method::POST,
                &format!("/service/tickets/{t}/configurations"),
                &[],
                Some(json!({"id": c})),
            )
            .await
        {
            Ok(r) => r,
            Err(e) => return Err(configuration_error("attach", e.status, true)),
        };
        if let Err(e) = r.raise_for_status() {
            return Err(configuration_error("attach", e.status, true));
        }
        if r.status != 200 && r.status != 201 {
            return Err(configuration_error("attach", Some(r.status), true));
        }
        let unexpected = || {
            let mut e = CwError::new(
                "ConfigurationRequestError",
                "ConnectWise configuration attach returned an unexpected response",
            );
            e.retryable = Some(false);
            e.outcome_unknown = true;
            e
        };
        match r.json() {
            Ok(d)
                if d.is_object()
                    && d.get("id").and_then(Json::as_i64) == Some(c)
                    && !d["id"].is_boolean() =>
            {
                Ok(d)
            }
            Ok(_) => Err(unexpected()),
            Err(_) => Err(configuration_error("attach", None, true)),
        }
    }
}

fn outcome_unknown(message: String) -> CwError {
    let mut e = CwError::new("TicketCreationOutcomeUnknown", message);
    e.retry_after_seconds = Some(600.0);
    e
}

fn configuration_error(operation: &str, status: Option<u16>, mutation: bool) -> CwError {
    let retryable = status.is_none_or(|s| [408, 425, 429].contains(&s) || s >= 500);
    let outcome_unknown = mutation && status.is_none_or(|s| s == 408 || s == 409 || s >= 500);
    let suffix = status.map_or(String::new(), |s| format!(" (HTTP {s})"));
    let mut e = CwError::new(
        "ConfigurationRequestError",
        format!("ConnectWise configuration {operation} failed{suffix}"),
    );
    e.retryable = Some(retryable);
    e.outcome_unknown = outcome_unknown;
    e
}

/// `_positive_id(value, field_name)`.
fn positive_id(value: &Json, field: &str) -> Result<i64, CwError> {
    let parsed = match value {
        Json::Number(n) if n.is_i64() || n.is_u64() => n.as_i64(),
        Json::String(s) if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) => s.parse().ok(),
        _ => None,
    };
    parsed
        .filter(|p| *p > 0)
        .ok_or_else(|| CwError::new("ValueError", format!("{field} must be a positive integer")))
}

/// urllib3 `Retry.parse_retry_after`: whole seconds, or an HTTP-date as seconds from `now`;
/// never negative. None where urllib3 raises InvalidHeader; deviation: the backoff applies
/// instead of failing the request.
fn retry_after_secs(value: &str, now: f64) -> Option<f64> {
    let v = value.trim();
    if !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()) {
        return Some(v.parse::<f64>().unwrap_or(f64::MAX));
    }
    let at = chrono::DateTime::parse_from_rfc2822(v).ok()?;
    Some((at.timestamp() as f64 - now).max(0.0))
}

fn connection_message(url: &str, e: &reqwest::Error) -> String {
    max_retries_message(url, &format!("{e}"))
}

/// urllib3's MaxRetryError text as requests reports it. Approximation (ADR-010): the cause in parentheses is
/// reqwest's error text, not urllib3's.
fn max_retries_message(url: &str, cause: &str) -> String {
    let parsed = reqwest::Url::parse(url).ok();
    let scheme = parsed.as_ref().map_or("http", |u| u.scheme());
    let pool = if scheme == "https" {
        "HTTPSConnectionPool"
    } else {
        "HTTPConnectionPool"
    };
    let host = parsed
        .as_ref()
        .and_then(|u| u.host_str().map(str::to_string))
        .unwrap_or_default();
    let port = parsed
        .as_ref()
        .and_then(|u| u.port_or_known_default())
        .unwrap_or(80);
    let path = parsed.as_ref().map_or(String::new(), |u| match u.query() {
        Some(q) => format!("{}?{q}", u.path()),
        None => u.path().to_string(),
    });
    format!(
        "{pool}(host='{host}', port={port}): Max retries exceeded with url: {path} (Caused by {cause})"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_after_like_urllib3() {
        assert_eq!(retry_after_secs(" 7 ", 0.0), Some(7.0));
        assert_eq!(retry_after_secs("0", 0.0), Some(0.0));
        // 1994-11-06T08:49:37Z = 784111777.
        let date = "Sun, 06 Nov 1994 08:49:37 GMT";
        assert_eq!(retry_after_secs(date, 784_111_767.0), Some(10.0));
        assert_eq!(retry_after_secs(date, 784_111_800.0), Some(0.0));
        assert_eq!(retry_after_secs("-1", 0.0), None);
        assert_eq!(retry_after_secs("soon", 0.0), None);
    }

    #[test]
    fn query_encoding_matches_requests() {
        assert_eq!(
            encode_params(&[
                ("pageSize", "50".into()),
                (
                    "conditions",
                    "identifier contains 'O''Brien & Co' OR x/y = ü".into()
                )
            ]),
            "pageSize=50&conditions=identifier+contains+%27O%27%27Brien+%26+Co%27+OR+x%2Fy+%3D+%C3%BC"
        );
    }
}
