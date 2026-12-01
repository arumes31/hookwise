//! `hookwise`: the web app, worker, scheduler and admin commands in one binary (ADR-007).
//! `hookwise` with no command serves HTTP on $PORT (default 5000), as gunicorn did.

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt()
        .with_ansi(std::io::IsTerminal::is_terminal(&std::io::stderr()))
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()),
        )
        .init();
    let args: Vec<String> = std::env::args().skip(1).collect();
    std::process::exit(hookwise_core::server::run(&args).await);
}
