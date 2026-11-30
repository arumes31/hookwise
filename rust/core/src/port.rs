//! The unit's entry point for the front door: one Rust app answering every wired route.

use std::sync::Arc;

use axum::extract::Request;
use axum::response::Response;
use tokio::sync::OnceCell;

use crate::app::App;

static APP: OnceCell<Arc<App>> = OnceCell::const_new();

/// Build the app once (config, pools, templates, RBAC bootstrap).
pub async fn app() -> Arc<App> {
    APP.get_or_init(|| async {
        let app = App::start().await.expect("starting HookWise");
        if let Err(e) = crate::rbac::bootstrap(&app.db).await {
            tracing::error!("RBAC-Bootstrap fehlgeschlagen; Legacy-Fallback aktiv: {e:#}");
        }
        app
    })
    .await
    .clone()
}

/// Answer one HTTP request the way the Flask app did.
pub async fn handle(req: Request) -> Response {
    // Flask-SocketIO's engine.io middleware answered /socket.io/ before Flask routing.
    if req.uri().path().starts_with("/socket.io") {
        return crate::socketio::handle(app().await, req).await;
    }
    crate::web::handle(app().await, req).await
}
