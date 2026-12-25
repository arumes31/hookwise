//! The live activity feed over Socket.IO (live_feed.py, Flask-SocketIO): the same origin check
//! as python-engineio, the connect-time authorisation (trusted IPs, a live session,
//! dashboard:read; payloads need history:read), the 30 s revalidation sweep, and forwarding of
//! `hookwise:live` events (from any process) to the rooms `live` and `live:payloads`.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::body::Body;
use axum::extract::Request;
use axum::response::{IntoResponse, Response};
use serde_json::Value as Json;
use socketioxide::SocketIo;
use socketioxide::extract::SocketRef;
use socketioxide::handler::ConnectHandler;
use tokio::sync::OnceCell;
use tower::ServiceExt;

use crate::app::App;
use crate::web::Ctx;

pub const LIVE_ROOM: &str = "live";
pub const LIVE_PAYLOAD_ROOM: &str = "live:payloads";
const REVALIDATE_SECONDS: u64 = 30;

struct Conn {
    user_id: String,
    session_id: Option<String>,
    started_at: Option<f64>,
    room: &'static str,
}

type Registry = Arc<Mutex<HashMap<String, Conn>>>;

struct Live {
    svc: socketioxide::service::SocketIoService<engineioxide::service::NotFoundService>,
}

static LIVE: OnceCell<Live> = OnceCell::const_new();

async fn live(app: Arc<App>) -> &'static Live {
    LIVE.get_or_init(|| async move {
        let (svc, io) = SocketIo::builder()
            .ping_interval(Duration::from_secs(25))
            .ping_timeout(Duration::from_secs(20))
            .max_payload(1_000_000)
            .build_svc();
        let registry: Registry = Arc::new(Mutex::new(HashMap::new()));
        let reg = registry.clone();
        let on_connect = move |s: SocketRef| {
            let reg = reg.clone();
            async move {
                let room = reg
                    .lock()
                    .expect("registry")
                    .get(&s.id.to_string())
                    .map(|c| c.room);
                if let Some(room) = room {
                    s.join(room);
                }
                let reg2 = reg.clone();
                s.on_disconnect(move |s: SocketRef| async move {
                    reg2.lock().expect("registry").remove(&s.id.to_string());
                });
            }
        };
        io.ns(
            "/",
            on_connect.with(refuse_unauthorised(app.clone(), registry.clone())),
        );
        tokio::spawn(forward_events(app.clone(), io.clone()));
        tokio::spawn(sweep(app, io, registry));
        Live { svc }
    })
    .await
}

/// Connect middleware: refuse before the namespace connect is acknowledged, like returning
/// False from Flask-SocketIO's connect handler.
fn refuse_unauthorised(
    app: Arc<App>,
    registry: Registry,
) -> impl Fn(
    SocketRef,
) -> std::pin::Pin<Box<dyn std::future::Future<Output = Result<(), anyhow::Error>> + Send>>
+ Clone
+ Send
+ Sync
+ 'static {
    move |s: SocketRef| {
        let (app, registry) = (app.clone(), registry.clone());
        Box::pin(async move {
            let parts = s.req_parts().clone();
            match authorize(&app, &parts).await {
                Some((_, conn)) => {
                    registry
                        .lock()
                        .expect("registry")
                        .insert(s.id.to_string(), conn);
                    Ok(())
                }
                None => Err(anyhow::anyhow!("Connection rejected by server")),
            }
        })
    }
}

/// `authorize_live_connection` with the handshake request's cookie and address.
async fn authorize(
    app: &Arc<App>,
    parts: &axum::http::request::Parts,
) -> Option<(&'static str, Conn)> {
    let mut cx = Ctx::for_socket(app.clone(), parts);
    if !crate::auth::client_ip_trusted(&cx.remote_addr) {
        return None;
    }
    if !cx.session.contains("user_id") {
        return None;
    }
    match crate::user_sessions::ensure(&mut cx).await {
        Ok(true) => {}
        Ok(false) => return None,
        Err(e) => {
            tracing::error!("Live feed authorisation failed; refusing connection: {e:#}");
            return None;
        }
    }
    if !crate::rbac::has_permission(&mut cx, "dashboard:read")
        .await
        .ok()?
    {
        return None;
    }
    let room = if crate::rbac::has_permission(&mut cx, "history:read")
        .await
        .ok()?
    {
        LIVE_PAYLOAD_ROOM
    } else {
        LIVE_ROOM
    };
    let id = |v: Option<&Json>| {
        v.filter(|v| crate::pyjson::truthy(v))
            .map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_string))
    };
    let conn = Conn {
        user_id: id(cx.session.peek("user_id")).unwrap_or_default(),
        session_id: id(cx.session.peek("session_id")),
        started_at: cx
            .session
            .peek(crate::user_sessions::SESSION_STARTED_AT)
            .and_then(Json::as_f64),
        room,
    };
    Some((room, conn))
}

/// `connection_room` for an established socket.
async fn connection_room(app: &App, c: &Conn) -> anyhow::Result<Option<&'static str>> {
    let Some(user) = crate::models::User::get(&app.db, &c.user_id).await? else {
        return Ok(None);
    };
    if !user.aktiv() {
        return Ok(None);
    }
    let mut r = app.redis.clone();
    if let Some(sid) = &c.session_id
        && crate::user_sessions::session_revoked(&mut r, sid).await?
    {
        return Ok(None);
    }
    if crate::user_sessions::session_superseded(
        &mut r,
        &c.user_id,
        c.session_id.as_deref(),
        c.started_at,
    )
    .await?
    {
        return Ok(None);
    }
    if app.rbac_mode() == "off" {
        return Ok(Some(LIVE_PAYLOAD_ROOM));
    }
    let perms = crate::rbac::resolve_permissions(&app.db, &user)
        .await
        .unwrap_or_default();
    if !perms.contains("dashboard:read") {
        return Ok(None);
    }
    Ok(Some(if perms.contains("history:read") {
        LIVE_PAYLOAD_ROOM
    } else {
        LIVE_ROOM
    }))
}

async fn sweep(app: Arc<App>, io: SocketIo, registry: Registry) {
    loop {
        tokio::time::sleep(Duration::from_secs(REVALIDATE_SECONDS)).await;
        let snapshot: Vec<(String, Conn)> = registry
            .lock()
            .expect("registry")
            .iter()
            .map(|(k, c)| {
                (
                    k.clone(),
                    Conn {
                        user_id: c.user_id.clone(),
                        session_id: c.session_id.clone(),
                        started_at: c.started_at,
                        room: c.room,
                    },
                )
            })
            .collect();
        for (sid, conn) in snapshot {
            let room = match connection_room(&app, &conn).await {
                Ok(r) => r,
                Err(e) => {
                    tracing::error!("Live feed revalidation failed; disconnecting socket: {e:#}");
                    None
                }
            };
            let socket = sid
                .parse()
                .ok()
                .and_then(|id| io.of("/").and_then(|ns| ns.get_socket(id)));
            match room {
                None => {
                    registry.lock().expect("registry").remove(&sid);
                    if let Some(s) = socket {
                        let _ = s.disconnect();
                    }
                }
                Some(room) if room != conn.room => {
                    if let Some(s) = socket {
                        s.leave(conn.room);
                        s.join(room);
                    }
                    if let Some(c) = registry.lock().expect("registry").get_mut(&sid) {
                        c.room = room;
                    }
                }
                _ => {}
            }
        }
    }
}

/// Forward `log_to_web` events from every process to the rooms (payloads to history readers).
async fn forward_events(app: Arc<App>, io: SocketIo) {
    loop {
        let res: anyhow::Result<()> = async {
            let client = redis::Client::open(app.config.redis_url.as_str())?;
            let mut pubsub = client.get_async_pubsub().await?;
            pubsub.subscribe(crate::live::CHANNEL).await?;
            let mut stream = pubsub.on_message();
            while let Some(msg) = futures_util::StreamExt::next(&mut stream).await {
                // A bad message is skipped; it must not end the subscription.
                let raw: String = match msg.get_payload() {
                    Ok(raw) => raw,
                    Err(e) => {
                        tracing::warn!("unreadable live event skipped: {e}");
                        continue;
                    }
                };
                let Some((full, redacted)) = live_event(&raw) else {
                    tracing::warn!("live event that is not a JSON object skipped");
                    continue;
                };
                let _ = io.to(LIVE_PAYLOAD_ROOM).emit("new_log", &full).await;
                let _ = io.to(LIVE_ROOM).emit("new_log", &redacted).await;
            }
            Ok(())
        }
        .await;
        if let Err(e) = res {
            tracing::warn!("live event subscription lost: {e:#}");
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

/// A `hookwise:live` message as (event for payload readers, event without the payload); None
/// for anything that is not a JSON object.
fn live_event(raw: &str) -> Option<(Json, Json)> {
    let full = crate::pyjson::loads(raw).ok().filter(Json::is_object)?;
    let mut redacted = full.clone();
    redacted["payload"] = Json::Null;
    Some((full, redacted))
}

/// python-engineio's origin check: unset SOCKETIO_ALLOWED_ORIGINS means the page's own origin.
fn origin_allowed(req: &Request) -> bool {
    let Some(origin) = req.headers().get("origin").and_then(|v| v.to_str().ok()) else {
        return true;
    };
    let raw = std::env::var("SOCKETIO_ALLOWED_ORIGINS").unwrap_or_default();
    let raw = raw.trim();
    if raw == "*" {
        return true;
    }
    let configured: Vec<String> = raw
        .split(',')
        .map(|o| o.trim().to_string())
        .filter(|o| !o.is_empty())
        .collect();
    if !configured.is_empty() {
        return configured.iter().any(|o| o == origin);
    }
    let h = |k: &str| {
        req.headers()
            .get(k)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string)
    };
    let Some(host) = h("host") else { return false };
    let mut allowed = vec![format!("http://{host}")];
    if h("x-forwarded-proto").is_some() || h("x-forwarded-host").is_some() {
        let scheme = h("x-forwarded-proto")
            .unwrap_or_else(|| "http".into())
            .split(',')
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        let fhost = h("x-forwarded-host")
            .unwrap_or(host)
            .split(',')
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
        allowed.push(format!("{scheme}://{fhost}"));
    }
    allowed.iter().any(|o| o == origin)
}

/// Answer a `/socket.io/` request (polling or WebSocket upgrade).
pub async fn handle(app: Arc<App>, req: Request) -> Response {
    if !origin_allowed(&req) {
        let mut r = (
            axum::http::StatusCode::BAD_REQUEST,
            "\"Not an accepted origin.\"",
        )
            .into_response();
        r.headers_mut().insert(
            "content-type",
            axum::http::HeaderValue::from_static("text/plain"),
        );
        return r;
    }
    let live = live(app).await;
    // A POST lasts as long as its body; a GET waits for events.
    let limit = if req.method() == axum::http::Method::POST {
        crate::web::BODY_TIMEOUT
    } else {
        std::time::Duration::MAX
    };
    match tokio::time::timeout(limit, live.svc.clone().oneshot(req)).await {
        Ok(Ok(resp)) => resp.map(Body::new),
        Ok(Err(e)) => {
            tracing::error!("socket.io service failed: {e}");
            axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
        Err(_) => axum::http::StatusCode::REQUEST_TIMEOUT.into_response(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    #[test]
    fn live_events_skip_non_objects() {
        for raw in ["[1]", "\"x\"", "null", "3", "not json"] {
            assert!(super::live_event(raw).is_none(), "{raw}");
        }
        let (full, redacted) = super::live_event(r#"{"message":"m","payload":{"a":1}}"#).unwrap();
        assert_eq!(full["payload"], json!({"a": 1}));
        assert_eq!(redacted, json!({"message": "m", "payload": null}));
    }
}
