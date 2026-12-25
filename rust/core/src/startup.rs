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
    crate::migrate::ensure_head(&app.db).await?;
    // create_app: `BOOTSTRAP_ADMIN=true` creates the admin (never resets it) in every process.
    if std::env::var("BOOTSTRAP_ADMIN")
        .unwrap_or_else(|_| "false".into())
        .to_lowercase()
        == "true"
    {
        crate::cli::init_admin(app, false).await?;
    }
    rbac_bootstrap(app).await;
    Ok(())
}

/// `_register_rbac`: after the upgrade, so a fresh database gets its RBAC tables first.
pub async fn rbac_bootstrap(app: &App) {
    if let Err(e) = crate::rbac::bootstrap(&app.db).await {
        tracing::error!("RBAC-Bootstrap fehlgeschlagen; Legacy-Fallback aktiv: {e:#}");
    }
}

/// Refuses while the Python release's Celery queue (Redis db 0) still holds jobs: the Rust worker
/// never reads them, so switching before rust/cutover.sh drained it would lose them.
pub async fn ensure_celery_drained(app: &App) -> anyhow::Result<()> {
    if std::env::var("HOOKWISE_IGNORE_CELERY_QUEUE")
        .unwrap_or_default()
        .to_lowercase()
        == "true"
    {
        return Ok(());
    }
    let (queued, unacked): (u64, u64) = redis::pipe()
        .llen("celery")
        .hlen("unacked")
        .query_async(&mut app.redis.clone())
        .await
        .map_err(|e| anyhow::anyhow!("cannot read the Celery queue from Redis: {e}"))?;
    if queued > 0 || unacked > 0 {
        anyhow::bail!(
            "the Celery queue of the Python release still holds jobs (celery={queued}, unacked={unacked}); \
             the Rust worker cannot run them. Switch with rust/cutover.sh, which drains the queue first, \
             or set HOOKWISE_IGNORE_CELERY_QUEUE=true to start anyway (those jobs will never run)"
        );
    }
    Ok(())
}

/// With `DATABASE_APP_USER` the app itself cannot change the schema, so this connects as the user of
/// `DATABASE_URL` and then gives the app's role access to what the migrations created.
pub async fn migrate(app: &App) -> anyhow::Result<()> {
    let Some(role) = &app.config.database_app_user else {
        return crate::migrate::upgrade(&app.db).await;
    };
    let owner = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        // sqlx logs slow statements in full, and one of these sets the role's password.
        .connect_with(sqlx::ConnectOptions::disable_statement_logging(
            app.config.owner_options()?,
        ))
        .await?;
    crate::migrate::upgrade(&owner).await?;
    crate::migrate::ensure_app_role(&owner, role, &app.config.app_role_password()).await?;
    owner.close().await;
    Ok(())
}

/// Worker and beat start like the web app did (create_app): upgrade or require head first.
pub async fn run_worker() -> anyhow::Result<()> {
    let app = crate::port::app().await?;
    ensure_celery_drained(&app).await?;
    prepare_database(&app).await?;
    crate::worker::run_worker().await
}

pub async fn run_beat() -> anyhow::Result<()> {
    let app = crate::port::app().await?;
    prepare_database(&app).await?;
    crate::worker::run_beat().await
}
