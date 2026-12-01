//! Start-up steps shared by the subcommands.

use crate::app::App;

/// `AUTO_DB_UPGRADE` (default true, off under TESTING): upgrade at start; otherwise the
/// schema must already be at head (ADR-002).
pub async fn prepare_database(app: &App) -> anyhow::Result<()> {
    let auto = std::env::var("AUTO_DB_UPGRADE")
        .unwrap_or_else(|_| "true".into())
        .to_lowercase()
        == "true"
        && std::env::var("TESTING")
            .unwrap_or_else(|_| "false".into())
            .to_lowercase()
            != "true";
    if auto {
        migrate(app).await?;
    }
    crate::migrate::ensure_head(&app.db).await
}

pub async fn migrate(app: &App) -> anyhow::Result<()> {
    crate::migrate::upgrade(&app.db).await
}

/// Worker and beat start like the web app did (create_app): upgrade or require head first.
pub async fn run_worker() -> anyhow::Result<()> {
    let app = crate::port::app().await;
    prepare_database(&app).await?;
    crate::worker::run_worker().await
}

pub async fn run_beat() -> anyhow::Result<()> {
    let app = crate::port::app().await;
    prepare_database(&app).await?;
    crate::worker::run_beat().await
}
