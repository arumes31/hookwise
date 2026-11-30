//! Start-up steps shared by the subcommands. The migration and worker parts are filled in when
//! the migrations (src/migrate.rs) and worker (src/worker/) ports are merged.

use crate::app::App;

/// `AUTO_DB_UPGRADE` (default true, off under TESTING): upgrade at start, else require head.
pub async fn prepare_database(app: &App) -> anyhow::Result<()> {
    let auto = std::env::var("AUTO_DB_UPGRADE").unwrap_or_else(|_| "true".into()).to_lowercase() == "true"
        && std::env::var("TESTING").unwrap_or_else(|_| "false".into()).to_lowercase() != "true";
    if auto {
        migrate(app).await?;
    }
    Ok(())
}

pub async fn migrate(_app: &App) -> anyhow::Result<()> {
    anyhow::bail!("schema migrations are not merged into this build yet")
}

pub async fn run_worker() -> anyhow::Result<()> {
    anyhow::bail!("the worker is not merged into this build yet")
}

pub async fn run_beat() -> anyhow::Result<()> {
    anyhow::bail!("the scheduler is not merged into this build yet")
}
