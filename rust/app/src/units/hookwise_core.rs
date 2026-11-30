//! Glue from the front door to `hookwise-core`: the core runs the whole Flask request cycle
//! (routing, auth, session, templates), so every wired route is handed over unchanged.

use std::collections::HashMap;

use axum::extract::Request;
use axum::response::Response;

/// `route` is the route as wired (`GET /users/{id}`, or `*`), `params` its path parameters.
pub async fn handle(_route: &str, _params: HashMap<String, String>, req: Request) -> Response {
    hookwise_core::port::handle(req).await
}
