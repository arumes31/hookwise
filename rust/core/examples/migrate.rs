//! `DATABASE_URL=... cargo run --example migrate`: upgrade the database to `migrate::HEAD` and print the revision.
//! Used by rust/harness/migrate-check.sh until the binary gets its `migrate` subcommand (ADR-007).

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let url = std::env::var("DATABASE_URL")?;
    let db = sqlx::PgPool::connect(&url).await?;
    hookwise_core::migrate::upgrade(&db).await?;
    hookwise_core::migrate::ensure_head(&db).await?;
    println!(
        "{}",
        hookwise_core::migrate::current(&db)
            .await?
            .unwrap_or_default()
    );
    Ok(())
}
