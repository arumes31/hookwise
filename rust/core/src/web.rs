//! The request cycle Flask ran: werkzeug routing, before-request chain (limiter, CSRF, HTTPS,
//! request id, maintenance, RBAC guard), the view, after-request headers and the session cookie.

use std::collections::BTreeMap;
use std::sync::Arc;

use axum::body::Body;
use axum::http::{HeaderMap, Method, StatusCode};
use axum::response::Response;
use minijinja::value::{Kwargs, Value};
use serde_json::Value as Json;

use crate::app::App;
use crate::flask_session::{COOKIE_NAME, Session};
use crate::{pyjson, routes, templates};

/// A response as the views build it; headers keep insertion order.
#[derive(Debug, Clone)]
pub struct Resp {
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: Vec<u8>,
}

impl Resp {
    pub fn new(status: u16, content_type: &str, body: impl Into<Vec<u8>>) -> Resp {
        Resp {
            status,
            headers: vec![("Content-Type".into(), content_type.into())],
            body: body.into(),
        }
    }
    pub fn html(status: u16, body: String) -> Resp {
        Resp::new(status, "text/html; charset=utf-8", body)
    }
    pub fn text(status: u16, body: &str) -> Resp {
        Resp::new(status, "text/html; charset=utf-8", body.as_bytes().to_vec())
    }
    /// Flask `jsonify` (compact, sorted keys) plus the newline Flask appends.
    pub fn json(status: u16, v: &Json) -> Resp {
        let mut s = pyjson::dumps(v, pyjson::JSONIFY);
        s.push('\n');
        Resp::new(status, "application/json", s)
    }
    /// Flask `redirect(location)`.
    pub fn redirect(location: &str, code: u16) -> Resp {
        let shown = templates::escape_html(location);
        let body = format!(
            "<!doctype html>\n<html lang=en>\n<title>Redirecting...</title>\n<h1>Redirecting...</h1>\n<p>You should be redirected automatically to the target URL: <a href=\"{shown}\">{shown}</a>. If not, click the link.\n"
        );
        let mut r = Resp::html(code, body);
        r.headers.push(("Location".into(), location.into()));
        r
    }
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(name))
            .map(|(_, v)| v.as_str())
    }
    pub fn set_header(&mut self, name: &str, value: &str) {
        self.headers.retain(|(k, _)| !k.eq_ignore_ascii_case(name));
        self.headers.push((name.into(), value.into()));
    }
    pub fn add_header(&mut self, name: &str, value: &str) {
        self.headers.push((name.into(), value.into()));
    }
}

/// What a view or a before-request step can end with besides a response.
#[derive(Debug)]
pub enum Fail {
    /// `abort(code)`: answered by the app's error handler for that code.
    Abort(u16),
    /// An unexpected error: the 500 page.
    Error(anyhow::Error),
}

impl<E: Into<anyhow::Error>> From<E> for Fail {
    fn from(e: E) -> Self {
        Fail::Error(e.into())
    }
}

pub type Result<T> = std::result::Result<T, Fail>;

/// One request in flight: Flask's `request`, `session` and `g` together.
pub struct Ctx {
    pub app: Arc<App>,
    pub method: Method,
    pub path: String,
    pub raw_query: String,
    pub query: Vec<(String, String)>,
    pub headers: HeaderMap,
    pub body: bytes::Bytes,
    pub remote_addr: String,
    pub host: String,
    pub scheme: String,
    pub session: Session,
    pub endpoint: Option<&'static str>,
    pub view_args: Vec<(String, String)>,
    pub request_id: Option<String>,
    pub csrf_token: Option<String>,
    /// Basic auth identities never become a cookie (RequestScopedSessionInterface).
    pub request_scoped_auth: bool,
    pub permissions_epoch: Option<Option<i64>>,
    pub form_cache: Option<Vec<(String, String)>>,
    /// flask-limiter conditional deductions: (limit, key parts, deduct on 401/403 vs otherwise).
    pub deductions: Vec<(crate::limiter::Limit, Vec<String>, bool)>,
}

impl Ctx {
    /// A request context for a Socket.IO handshake (engine.io answers before Flask routing).
    pub fn for_socket(app: Arc<App>, parts: &axum::http::request::Parts) -> Ctx {
        let cookie = cookie_value(&parts.headers, COOKIE_NAME);
        let session = app.codec.open(cookie.as_deref());
        let remote_addr = parts
            .extensions
            .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
            .map(|c| c.0.ip().to_string())
            .unwrap_or_else(|| "127.0.0.1".into());
        let mut cx = Ctx {
            app,
            method: parts.method.clone(),
            path: parts.uri.path().to_string(),
            raw_query: parts.uri.query().unwrap_or("").to_string(),
            query: parse_qs(parts.uri.query().unwrap_or("")),
            headers: parts.headers.clone(),
            body: bytes::Bytes::new(),
            remote_addr,
            host: parts
                .headers
                .get("host")
                .and_then(|v| v.to_str().ok())
                .unwrap_or("localhost")
                .to_string(),
            scheme: "http".into(),
            session,
            endpoint: None,
            view_args: Vec::new(),
            request_id: None,
            csrf_token: None,
            request_scoped_auth: false,
            permissions_epoch: None,
            form_cache: Some(Vec::new()),
            deductions: Vec::new(),
        };
        crate::proxyfix::apply(&mut cx);
        cx
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.get(name).and_then(|v| v.to_str().ok())
    }
    pub fn arg(&self, name: &str) -> Option<&str> {
        self.query
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    pub fn view_arg(&self, name: &str) -> &str {
        self.view_args
            .iter()
            .find(|(k, _)| k == name)
            .map_or("", |(_, v)| v.as_str())
    }
    /// werkzeug `request.form` (urlencoded bodies; multipart is parsed where a view needs it).
    pub fn form(&mut self) -> &[(String, String)] {
        if self.form_cache.is_none() {
            let ct = self
                .header("content-type")
                .unwrap_or("")
                .to_ascii_lowercase();
            let parsed = if ct.starts_with("application/x-www-form-urlencoded") {
                parse_qs(std::str::from_utf8(&self.body).unwrap_or(""))
            } else if ct.starts_with("multipart/form-data") {
                crate::multipart::fields(&ct, &self.body)
            } else {
                Vec::new()
            };
            self.form_cache = Some(parsed);
        }
        self.form_cache.as_deref().unwrap_or_default()
    }
    pub fn form_get(&mut self, name: &str) -> Option<String> {
        self.form()
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
    }
    pub fn form_has(&mut self, name: &str) -> bool {
        self.form().iter().any(|(k, _)| k == name)
    }
    /// werkzeug `request.is_json`.
    pub fn is_json(&self) -> bool {
        let ct = self
            .header("content-type")
            .unwrap_or("")
            .to_ascii_lowercase();
        let mime = ct.split(';').next().unwrap_or("").trim();
        mime == "application/json" || (mime.starts_with("application/") && mime.ends_with("+json"))
    }
    /// `request.get_json(silent=True)`.
    pub fn json_silent(&self) -> Option<Json> {
        if !self.is_json() {
            return None;
        }
        pyjson::loads(std::str::from_utf8(&self.body).ok()?).ok()
    }
    /// werkzeug `request.accept_mimetypes.best`.
    pub fn accept_best(&self) -> Option<String> {
        accept_best(self.header("accept")?)
    }
    pub fn wants_json(&self) -> bool {
        self.path.starts_with("/api/")
            || self.header("sec-fetch-dest") == Some("empty")
            || self.accept_best().as_deref() == Some("application/json")
    }
    /// `request.url_root` without the trailing slash.
    pub fn base_url(&self) -> String {
        format!("{}://{}", self.scheme, self.host)
    }
    pub fn csrf(&mut self) -> String {
        if let Some(t) = &self.csrf_token {
            return t.clone();
        }
        let t = self.app.codec.generate_csrf(&mut self.session);
        self.csrf_token = Some(t.clone());
        t
    }
    pub fn user_id(&mut self) -> Option<Json> {
        self.session
            .get("user_id")
            .cloned()
            .filter(|v| !v.is_null())
    }
}

pub fn parse_qs(s: &str) -> Vec<(String, String)> {
    s.split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (url_unquote_plus(k), url_unquote_plus(v))
        })
        .collect()
}

pub fn url_unquote_plus(s: &str) -> String {
    let bytes = s.replace('+', " ").into_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(b) = u8::from_str_radix(
                std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("zz"),
                16,
            )
        {
            out.push(b);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// urllib.parse.quote with the given safe characters (letters, digits and `_.-~` are always safe).
pub fn quote(s: &str, safe: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        let c = b as char;
        if b.is_ascii_alphanumeric() || "_.-~".contains(c) || (b.is_ascii() && safe.contains(c)) {
            out.push(c);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// urllib.parse.urlencode(items, safe="!$'()*,/:;?@") as werkzeug builds query strings.
pub fn urlencode(items: &[(String, String)]) -> String {
    const SAFE: &str = "!$'()*,/:;?@";
    items
        .iter()
        .map(|(k, v)| {
            format!(
                "{}={}",
                quote(k, &format!("{SAFE} ")).replace(' ', "+"),
                quote(v, &format!("{SAFE} ")).replace(' ', "+")
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

fn accept_best(header: &str) -> Option<String> {
    let mut items: Vec<(String, (bool, bool), f64, usize)> = Vec::new();
    for (i, part) in header.split(',').enumerate() {
        let mut bits = part.split(';');
        let mime = bits.next().unwrap_or("").trim().to_ascii_lowercase();
        if mime.is_empty() {
            continue;
        }
        let mut q = 1.0;
        for p in bits {
            if let Some(v) = p.trim().strip_prefix("q=") {
                q = v.trim().parse().unwrap_or(1.0);
            }
        }
        let (a, b) = mime.split_once('/').unwrap_or((mime.as_str(), ""));
        items.push((mime.clone(), (a != "*", b != "*"), q, i));
    }
    // sorted(key=(specificity, quality), reverse=True) keeps equal items in header order.
    items.sort_by(|x, y| {
        y.1.cmp(&x.1)
            .then(y.2.partial_cmp(&x.2).unwrap_or(std::cmp::Ordering::Equal))
            .then(x.3.cmp(&y.3))
    });
    items.into_iter().next().map(|i| i.0)
}

pub fn bool_env(name: &str, default: &str) -> bool {
    std::env::var(name)
        .unwrap_or_else(|_| default.into())
        .eq_ignore_ascii_case("true")
}

/// Render a template with Flask's context: request, session, g, helpers and context processors.
pub async fn render(cx: &mut Ctx, name: &str, extra: Vec<(&str, Value)>) -> Result<String> {
    let mut ctx: BTreeMap<String, Value> = BTreeMap::new();
    crate::context::processors(cx, &mut ctx).await?;
    for (k, v) in extra {
        ctx.insert(k.to_string(), v);
    }
    // Request-bound helpers; they run while the template renders, so they share state via Arc.
    let state = Arc::new(std::sync::Mutex::new(std::mem::take(&mut cx.session)));
    let csrf_cache = Arc::new(std::sync::Mutex::new(cx.csrf_token.clone()));
    {
        let (state, cache, codec) = (state.clone(), csrf_cache.clone(), cx.app.codec.clone());
        ctx.insert(
            "csrf_token".into(),
            Value::from_function(move || -> String {
                let mut c = cache.lock().expect("csrf cache");
                if let Some(t) = c.as_ref() {
                    return t.clone();
                }
                let t = codec.generate_csrf(&mut state.lock().expect("session"));
                *c = Some(t.clone());
                t
            }),
        );
    }
    {
        let state = state.clone();
        ctx.insert(
            "get_flashed_messages".into(),
            Value::from_function(
                move |kwargs: Kwargs| -> std::result::Result<Value, minijinja::Error> {
                    let with_categories: bool = kwargs
                        .get::<Option<bool>>("with_categories")?
                        .unwrap_or(false);
                    let _ = kwargs.get::<Option<Value>>("category_filter");
                    kwargs.assert_all_used()?;
                    let flashes = state.lock().expect("session").take_flashes();
                    Ok(if with_categories {
                        Value::from(
                            flashes
                                .into_iter()
                                .map(|(c, m)| Value::from(vec![Value::from(c), Value::from(m)]))
                                .collect::<Vec<_>>(),
                        )
                    } else {
                        Value::from(
                            flashes
                                .into_iter()
                                .map(|(_, m)| Value::from(m))
                                .collect::<Vec<_>>(),
                        )
                    })
                },
            ),
        );
    }
    let session_view = {
        let s = state.lock().expect("session");
        Value::from_serialize(&s.data)
    };
    ctx.insert("session".into(), session_view);
    ctx.insert("request".into(), crate::context::request_value(cx));
    ctx.insert("url_for".into(), Value::from_function(url_for_fn));
    let out = cx.app.templates.render(name, Value::from_serialize(&ctx));
    let mut session = std::mem::take(&mut *state.lock().expect("session"));
    session.accessed = true; // the template context reads `session`
    cx.session = session;
    cx.csrf_token = csrf_cache.lock().expect("csrf cache").clone();
    out.map_err(|e| Fail::Error(anyhow::anyhow!("template {name}: {e:#}")))
}

fn url_for_fn(endpoint: String, kwargs: Kwargs) -> std::result::Result<String, minijinja::Error> {
    let pairs = templates::kwargs_pairs(&kwargs);
    let args: Vec<(String, String)> = pairs
        .iter()
        .map(|(k, v)| (k.clone(), templates::py_str(v)))
        .collect();
    kwargs.assert_all_used().ok();
    let _ = &kwargs;
    routes::url_for(&endpoint, &args)
        .map_err(|e| minijinja::Error::new(minijinja::ErrorKind::InvalidOperation, e))
}

pub async fn render_page(
    cx: &mut Ctx,
    status: u16,
    name: &str,
    extra: Vec<(&str, Value)>,
) -> Result<Resp> {
    Ok(Resp::html(status, render(cx, name, extra).await?))
}

/// The app's error handlers (`_register_error_handlers`).
pub async fn error_response(cx: &mut Ctx, code: u16) -> Resp {
    let rid = Value::from(cx.request_id.clone());
    let attempt = match code {
        404 => render_page(cx, 404, "404.html", vec![("request_id", rid)]).await,
        429 => render_page(cx, 429, "429.html", vec![("request_id", rid)]).await,
        400 if cx.path.starts_with("/w/") || cx.path.starts_with("/api/") => {
            Ok(Resp::json(400, &serde_json::json!({"status": "error", "message": "Bad Request or CSRF Error"})))
        }
        400 => {
            render_page(cx, 400, "400.html", vec![
                ("message", Value::from("Check the submitted information, then try again.")),
                ("request_id", rid),
            ])
            .await
        }
        413 if cx.path.starts_with("/w/") || cx.path.starts_with("/api/") => {
            Ok(Resp::json(413, &serde_json::json!({"status": "error", "message": "Payload too large"})))
        }
        413 => {
            render_page(cx, 413, "400.html", vec![
                ("message", Value::from("The selected file or request body is too large. Reduce its size and try again.")),
                ("request_id", rid),
            ])
            .await
        }
        405 => Ok(werkzeug_error(405, "Method Not Allowed", "The method is not allowed for the requested URL.")),
        _ => render_page(cx, 500, "500.html", vec![("request_id", rid)]).await,
    };
    match attempt {
        Ok(r) => r,
        Err(e) => {
            tracing::error!("error handler for {code} failed: {e:?}");
            werkzeug_error(
                500,
                "Internal Server Error",
                "The server encountered an internal error and was unable to complete your request. Either the server is overloaded or there is an error in the application.",
            )
        }
    }
}

/// werkzeug's default HTML error page.
pub fn werkzeug_error(code: u16, name: &str, description: &str) -> Resp {
    Resp::html(
        code,
        format!(
            "<!doctype html>\n<html lang=en>\n<title>{code} {name}</title>\n<h1>{name}</h1>\n<p>{description}</p>\n"
        ),
    )
}

/// Flask-WTF CSRFError handler.
pub async fn csrf_error(cx: &mut Ctx, description: &str) -> Resp {
    if cx.path.starts_with("/api/") || cx.header("sec-fetch-dest") == Some("empty") {
        return Resp::json(
            400,
            &serde_json::json!({"status": "error", "message": format!("CSRF validation failed: {description}")}),
        );
    }
    let rid = Value::from(cx.request_id.clone());
    match render_page(
        cx,
        400,
        "400.html",
        vec![
            (
                "message",
                Value::from("The page security token expired. Refresh the page and try again."),
            ),
            ("request_id", rid),
        ],
    )
    .await
    {
        Ok(r) => r,
        Err(_) => error_response(cx, 500).await,
    }
}

/// The whole request: build the context, run Flask's cycle, turn the answer into axum's.
pub async fn handle(app: Arc<App>, req: axum::extract::Request) -> Response {
    let (parts, body) = req.into_parts();
    let limit = app.config.max_content_length;
    let declared = parts
        .headers
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<usize>().ok());
    let too_large = declared.is_some_and(|n| n > limit);
    let body = if too_large {
        bytes::Bytes::new()
    } else {
        axum::body::to_bytes(body, limit + 1)
            .await
            .unwrap_or_default()
    };
    let too_large = too_large || body.len() > limit;
    let raw_path = parts.uri.path().to_string();
    let path = url_unquote_path(&raw_path);
    let raw_query = parts.uri.query().unwrap_or("").to_string();
    let host = parts
        .headers
        .get("host")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("localhost")
        .to_string();
    let remote_addr = parts
        .extensions
        .get::<axum::extract::ConnectInfo<std::net::SocketAddr>>()
        .map(|c| c.0.ip().to_string())
        .unwrap_or_else(|| "127.0.0.1".into());
    let cookie = cookie_value(&parts.headers, COOKIE_NAME);
    let session = app.codec.open(cookie.as_deref());
    let mut cx = Ctx {
        app: app.clone(),
        method: parts.method.clone(),
        path,
        query: parse_qs(&raw_query),
        raw_query,
        headers: parts.headers,
        body,
        remote_addr,
        host,
        scheme: "http".into(),
        session,
        endpoint: None,
        view_args: Vec::new(),
        request_id: None,
        csrf_token: None,
        request_scoped_auth: false,
        permissions_epoch: None,
        form_cache: None,
        deductions: Vec::new(),
    };
    crate::proxyfix::apply(&mut cx);
    let is_head = cx.method == Method::HEAD;
    let mut resp = cycle(&mut cx, too_large).await;
    crate::views::ingest::deduct(&cx, resp.status).await;
    after_request(&mut cx, &mut resp);
    save_session(&mut cx, &mut resp);
    into_axum(resp, is_head)
}

async fn cycle(cx: &mut Ctx, too_large: bool) -> Resp {
    let matched = routes::match_route(&cx.method, &cx.path);
    if let routes::Match::Found { endpoint, args } = &matched {
        cx.endpoint = Some(endpoint);
        cx.view_args = args.clone();
    }
    // Flask stores a routing error and raises it in dispatch_request, so every before_request
    // handler (maintenance included) runs first; those that need an endpoint skip themselves.
    match before_request(cx, too_large).await {
        Ok(Some(r)) => return r,
        Ok(None) => {}
        Err(Fail::Abort(code)) => return error_response(cx, code).await,
        Err(Fail::Error(e)) => {
            tracing::error!("before_request failed: {e:#}");
            return error_response(cx, 500).await;
        }
    }
    let endpoint = match matched {
        routes::Match::Found { endpoint, .. } => endpoint,
        routes::Match::MethodNotAllowed(allowed) => {
            let mut r = error_response(cx, 405).await;
            r.add_header("Allow", &allowed.join(", "));
            return r;
        }
        routes::Match::Options(allowed) => {
            let mut r = Resp::html(200, String::new());
            r.add_header("Allow", &allowed.join(", "));
            return r;
        }
        routes::Match::Redirect(to) => return Resp::redirect(&to, 308),
        routes::Match::NotFound => return error_response(cx, 404).await,
    };
    let view = match crate::limiter::check_view(cx).await {
        Ok(Some(r)) => return r,
        Ok(None) => routes::dispatch(endpoint, cx).await,
        Err(e) => Err(e),
    };
    match view {
        Ok(r) => r,
        Err(Fail::Abort(code)) => error_response(cx, code).await,
        Err(Fail::Error(e)) => {
            tracing::error!("{} {} failed: {e:#}", cx.method, cx.path);
            error_response(cx, 500).await
        }
    }
}

/// before_request handlers in Flask's registration order.
async fn before_request(cx: &mut Ctx, too_large: bool) -> Result<Option<Resp>> {
    if let Some(r) = crate::limiter::check_request(cx).await? {
        return Ok(Some(r));
    }
    if let Some(r) = csrf_protect(cx, too_large).await? {
        return Ok(Some(r));
    }
    // shortcut: werkzeug raises 413 lazily when a view reads the body; here any body-carrying
    // request to a route answers 413 up front. Upgrade if a route must ignore an oversized body.
    if too_large
        && cx.endpoint.is_some()
        && matches!(
            cx.method,
            Method::POST | Method::PUT | Method::PATCH | Method::DELETE
        )
    {
        return Err(Fail::Abort(413));
    }
    if let Some(r) = crate::middleware::force_https(cx) {
        return Ok(Some(r));
    }
    cx.request_id = Some(uuid::Uuid::new_v4().to_string());
    if let Some(r) = crate::middleware::check_maintenance(cx).await? {
        return Ok(Some(r));
    }
    crate::rbac::guard(cx).await
}

/// Flask-WTF CSRFProtect.protect for unsafe methods on non-exempt views.
async fn csrf_protect(cx: &mut Ctx, too_large: bool) -> Result<Option<Resp>> {
    if !matches!(
        cx.method,
        Method::POST | Method::PUT | Method::PATCH | Method::DELETE
    ) {
        return Ok(None);
    }
    let Some(endpoint) = cx.endpoint else {
        return Ok(None);
    };
    if routes::csrf_exempt(endpoint) {
        return Ok(None);
    }
    if too_large {
        return Err(Fail::Abort(413));
    }
    let token = cx
        .form_get("csrf_token")
        .or_else(|| cx.header("x-csrftoken").map(str::to_string))
        .or_else(|| cx.header("x-csrf-token").map(str::to_string));
    let max_age = std::env::var("WTF_CSRF_TIME_LIMIT")
        .ok()
        .and_then(|v| v.parse().ok());
    if let Err(description) = cx
        .app
        .codec
        .validate_csrf(&mut cx.session, token.as_deref(), max_age)
    {
        return Ok(Some(csrf_error(cx, description).await));
    }
    if cx.scheme == "https"
        && let Some(description) = crate::middleware::csrf_referrer_error(cx)
    {
        return Ok(Some(csrf_error(cx, description).await));
    }
    Ok(None)
}

const CSP: &str = "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self' ws: wss:;";

/// `add_header` after_request.
fn after_request(cx: &mut Ctx, r: &mut Resp) {
    r.set_header("Content-Security-Policy", CSP);
    if bool_env("ENABLE_HSTS", "true") {
        r.set_header(
            "Strict-Transport-Security",
            "max-age=31536000; includeSubDomains",
        );
    }
    r.set_header("X-Content-Type-Options", "nosniff");
    r.set_header("X-Frame-Options", "SAMEORIGIN");
    r.set_header("X-XSS-Protection", "1; mode=block");
    if cx.endpoint == Some("static") {
        let filename = cx.view_arg("filename").to_string();
        let supplied = cx.arg("v").unwrap_or("").to_string();
        let shaped =
            supplied.len() == 12 && supplied.chars().all(|c| "0123456789abcdef".contains(c));
        let current = shaped
            && !filename.is_empty()
            && matches!(r.status, 200 | 304)
            && cx
                .app
                .static_assets
                .version(&filename)
                .is_some_and(|v| v == supplied);
        r.set_header(
            "Cache-Control",
            if current {
                "public, max-age=31536000, immutable"
            } else {
                "no-cache"
            },
        );
    } else if r.header("Cache-Control").is_none() {
        r.set_header(
            "Cache-Control",
            "no-store, no-cache, must-revalidate, max-age=0",
        );
        r.set_header("Pragma", "no-cache");
        r.set_header("Expires", "0");
    }
}

/// SecureCookieSessionInterface.save_session (non-permanent sessions).
fn save_session(cx: &mut Ctx, r: &mut Resp) {
    if cx.request_scoped_auth {
        return;
    }
    let s = &cx.session;
    let secure = cx.app.config.session_cookie_secure;
    let flags = format!(
        "{}HttpOnly; Path=/; SameSite=Lax",
        if secure { "Secure; " } else { "" }
    );
    if s.accessed {
        add_vary_cookie(r);
    }
    if s.data.is_empty() {
        if s.modified {
            r.add_header(
                "Set-Cookie",
                &format!(
                    "{COOKIE_NAME}=; Expires=Thu, 01 Jan 1970 00:00:00 GMT; Max-Age=0; {flags}"
                ),
            );
        }
        return;
    }
    if !s.modified {
        return;
    }
    let value = cx.app.codec.encode(s);
    r.add_header("Set-Cookie", &format!("{COOKIE_NAME}={value}; {flags}"));
}

fn add_vary_cookie(r: &mut Resp) {
    match r.header("Vary").map(str::to_string) {
        Some(v)
            if v.split(',')
                .any(|p| p.trim().eq_ignore_ascii_case("cookie")) => {}
        Some(v) => r.set_header("Vary", &format!("{v}, Cookie")),
        None => r.add_header("Vary", "Cookie"),
    }
}

fn into_axum(r: Resp, is_head: bool) -> Response {
    let mut b = Response::builder()
        .status(StatusCode::from_u16(r.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR));
    for (k, v) in &r.headers {
        b = b.header(k.as_str(), v.as_str());
    }
    let len = r.body.len();
    if is_head {
        b = b.header("Content-Length", len.to_string());
    }
    b.body(if is_head {
        Body::empty()
    } else {
        Body::from(r.body)
    })
    .unwrap_or_else(|_| {
        Response::builder()
            .status(500)
            .body(Body::empty())
            .expect("empty response")
    })
}

pub fn cookie_value(headers: &HeaderMap, name: &str) -> Option<String> {
    for v in headers.get_all("cookie") {
        for part in v.to_str().ok()?.split(';') {
            if let Some((k, val)) = part.trim().split_once('=')
                && k == name
            {
                return Some(val.trim_matches('"').to_string());
            }
        }
    }
    None
}

/// The WSGI PATH_INFO: percent-decoded, invalid UTF-8 replaced as werkzeug does.
fn url_unquote_path(p: &str) -> String {
    let bytes = p.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let Ok(b) = u8::from_str_radix(&p[i + 1..i + 3], 16)
        {
            out.push(b);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accept_best_follows_werkzeug() {
        assert_eq!(
            accept_best("text/html,application/json").as_deref(),
            Some("text/html")
        );
        assert_eq!(
            accept_best("*/*;q=1, application/json;q=0.5").as_deref(),
            Some("application/json")
        );
        assert_eq!(
            accept_best("application/json").as_deref(),
            Some("application/json")
        );
    }

    #[test]
    fn quoting() {
        assert_eq!(
            urlencode(&[("search".into(), "a b/c&d".into())]),
            "search=a+b/c%26d"
        );
        assert_eq!(url_unquote_plus("a+b%2Fc"), "a b/c");
    }
}
