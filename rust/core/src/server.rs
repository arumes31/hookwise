//! The `hookwise` binary's entry points (ADR-007): `serve` replaces gunicorn + Flask-SocketIO;
//! the CLI subcommands replace `flask <command>`.

use std::net::SocketAddr;

use axum::Router;
use axum::extract::Request;

/// HTTP server on 0.0.0.0:$PORT (default 5000), answering exactly what Flask answered.
pub async fn serve() -> anyhow::Result<()> {
    let app = crate::port::app().await;
    crate::startup::prepare_database(&app).await?;
    let port: u16 = std::env::var("PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(5000);
    let router = Router::new().fallback(|req: Request| crate::port::handle(req));
    let listener = tokio::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], port))).await?;
    tracing::info!("Listening at: http://0.0.0.0:{port}");
    axum::serve(listener, router.into_make_service_with_connect_info::<SocketAddr>())
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

pub async fn shutdown_signal() {
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("a SIGTERM handler");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    {
        let _ = tokio::signal::ctrl_c().await;
    }
}

const USAGE: &str = "Usage: hookwise <command>\n\nCommands:\n  serve                    Run the web app (default)\n  worker                   Run the background worker\n  beat                     Run the scheduler\n  migrate                  Upgrade the database schema to head\n  bootstrap-admin [--reset-password]\n  clear-cw-cache\n  rotate-encryption-key\n";

/// Run one subcommand; returns the process exit code.
pub async fn run(args: &[String]) -> i32 {
    let command = args.first().map(String::as_str).unwrap_or("serve");
    let result: anyhow::Result<i32> = async {
        match command {
            "serve" => serve().await.map(|()| 0),
            "worker" => crate::startup::run_worker().await.map(|()| 0),
            "beat" => crate::startup::run_beat().await.map(|()| 0),
            "migrate" => {
                let app = crate::port::app().await;
                crate::startup::migrate(&app).await.map(|()| 0)
            }
            "bootstrap-admin" | "clear-cw-cache" | "rotate-encryption-key" => {
                let app = crate::port::app().await;
                let outcome = match command {
                    "bootstrap-admin" => crate::cli::bootstrap_admin(&app, args.iter().any(|a| a == "--reset-password")).await,
                    "clear-cw-cache" => crate::cli::clear_cw_cache(&app).await,
                    _ => crate::cli::rotate_encryption_key(&app).await,
                };
                for line in &outcome.out {
                    println!("{line}");
                }
                for line in &outcome.err {
                    eprintln!("{line}");
                }
                Ok(outcome.code)
            }
            "-h" | "--help" | "help" => {
                print!("{USAGE}");
                Ok(0)
            }
            other => {
                eprint!("{USAGE}\nError: No such command '{other}'.\n");
                Ok(2)
            }
        }
    }
    .await;
    match result {
        Ok(code) => code,
        Err(e) => {
            eprintln!("Error: {e:#}");
            1
        }
    }
}
