//! The entry point every HTTP request goes through (server.rs routes all of them here).

use std::sync::Arc;

use axum::extract::Request;
use axum::response::{IntoResponse, Response};
use tokio::sync::OnceCell;

use crate::app::App;

static APP: OnceCell<Arc<App>> = OnceCell::const_new();

/// Build the app once (config, pools, templates). The RBAC bootstrap runs after the database
/// is prepared (`startup::rbac_bootstrap`), as `create_app` ran it after the upgrade.
pub async fn app() -> anyhow::Result<Arc<App>> {
    APP.get_or_try_init(App::start).await.cloned()
}

/// Answer one HTTP request the way the Flask app did.
pub async fn handle(req: Request) -> Response {
    // `serve` builds the app before it listens, so this only fails if that changes.
    let app = match app().await {
        Ok(app) => app,
        Err(e) => {
            tracing::error!("starting HookWise failed: {e:#}");
            return axum::http::StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };
    // Flask-SocketIO's engine.io middleware answered /socket.io/ before Flask routing.
    if req.uri().path().starts_with("/socket.io") {
        return crate::socketio::handle(app, req).await;
    }
    crate::web::handle(app, req).await
}
