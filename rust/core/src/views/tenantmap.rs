//! Not ported yet: every endpoint of this module still falls back to the Python app.

use crate::web::{Ctx, Resp, Result};

/// The endpoints this module answers; None for any other endpoint.
pub async fn dispatch(endpoint: &str, cx: &mut Ctx) -> Option<Result<Resp>> {
    let _ = (endpoint, cx);
    None
}
