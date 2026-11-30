//! Views by module, one file each (see rust/core/PORTING.md for who owns which endpoints).

pub mod dashboard;
<<<<<<< HEAD
pub mod endpoints_processing;
=======
pub mod dashboard_api;
>>>>>>> feat/rust-port
pub mod endpoints;
pub mod endpoints_bulk;
pub mod forwarding;
pub mod history;
pub mod history_ops;
pub mod ingest;
pub mod ops;
pub mod settings;
pub mod static_files;
pub mod tenantmap;
pub mod users;

use crate::web::{Ctx, Resp, Result};

/// Ask each module in turn; None when no module answers the endpoint yet.
pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Option<Result<Resp>> {
    if let Some(r) = dashboard::dispatch(endpoint, cx).await {
        return Some(r);
    }
    if let Some(r) = endpoints::dispatch(endpoint, cx).await {
        return Some(r);
    }
    if let Some(r) = endpoints_processing::dispatch(endpoint, cx).await {
        return Some(r);
    }
    if let Some(r) = history::dispatch(endpoint, cx).await {
        return Some(r);
    }
    if let Some(r) = users::dispatch(endpoint, cx).await {
        return Some(r);
    }
    if let Some(r) = settings::dispatch(endpoint, cx).await {
        return Some(r);
    }
    if let Some(r) = tenantmap::dispatch(endpoint, cx).await {
        return Some(r);
    }
    if let Some(r) = forwarding::dispatch(endpoint, cx).await {
        return Some(r);
    }
    ingest::dispatch(endpoint, cx).await
}
