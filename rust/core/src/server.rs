//! The `hookwise` binary's entry points (ADR-007): `serve` replaces gunicorn + Flask-SocketIO;
//! the CLI subcommands replace `flask <command>`.

use std::net::SocketAddr;

use axum::Router;
use axum::extract::{ConnectInfo, Request};
use hyper::server::conn::http1;
use hyper_util::rt::{TokioIo, TokioTimer};
use hyper_util::service::TowerToHyperService;

/// How long a client may take for the headers of a request, also on an idle connection. Above
/// nginx's 60 s keep-alive, so that the proxy closes an idle connection first.
const HEADER_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(75);

/// HTTP server on 0.0.0.0:$PORT (default 5000), answering exactly what Flask answered.
pub async fn serve() -> anyhow::Result<()> {
    let app = crate::port::app().await?;
    crate::startup::prepare_database(&app).await?;
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(5000);
    let router = Router::new().fallback(|req: Request| crate::port::handle(req));
    let listener = tokio::net::TcpListener::bind(SocketAddr::from(([0, 0, 0, 0], port))).await?;
    tracing::info!("Listening at: http://0.0.0.0:{port}");
    serve_connections(listener, router, HEADER_TIMEOUT, shutdown_signal()).await;
    Ok(())
}

/// `axum::serve` with a header timeout, which axum 0.8 cannot set.
async fn serve_connections(
    mut listener: tokio::net::TcpListener,
    router: Router,
    header_timeout: std::time::Duration,
    shutdown: impl Future<Output = ()>,
) {
    let mut http = http1::Builder::new();
    http.timer(TokioTimer::new())
        .header_read_timeout(header_timeout);
    // Every connection holds a receiver until it ends, so `closed` below waits for all of them.
    let (stop, _) = tokio::sync::watch::channel(());
    let mut shutdown = std::pin::pin!(shutdown);
    loop {
        let (stream, addr) = tokio::select! {
            c = axum::serve::Listener::accept(&mut listener) => c,
            () = &mut shutdown => break,
        };
        let app = router.clone().layer(axum::Extension(ConnectInfo(addr)));
        let conn = http
            .serve_connection(TokioIo::new(stream), TowerToHyperService::new(app))
            .with_upgrades();
        let mut stopping = stop.subscribe();
        tokio::spawn(async move {
            let mut conn = std::pin::pin!(conn);
            let ended = tokio::select! {
                r = conn.as_mut() => r,
                _ = stopping.changed() => {
                    conn.as_mut().graceful_shutdown();
                    conn.await
                }
            };
            if let Err(e) = ended {
                tracing::debug!("connection closed: {e}");
            }
        });
    }
    drop(listener);
    let _ = stop.send(());
    stop.closed().await;
}

pub async fn shutdown_signal() {
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("a SIGTERM handler");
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

/// Container healthchecks (replacing the python/celery probes): `web` asks /health, `worker`
/// and `beat` check the heartbeat keys those processes refresh.
pub async fn healthcheck(what: &str) -> i32 {
    match what {
        "web" => {
            let port = std::env::var("PORT").unwrap_or_else(|_| "5000".into());
            let ok = async {
                let mut s = tokio::net::TcpStream::connect(format!("127.0.0.1:{port}"))
                    .await
                    .ok()?;
                use tokio::io::{AsyncReadExt, AsyncWriteExt};
                s.write_all(
                    b"GET /health HTTP/1.1\r\nHost: localhost\r\nConnection: close\r\n\r\n",
                )
                .await
                .ok()?;
                let mut buf = vec![0u8; 64];
                let n = s.read(&mut buf).await.ok()?;
                Some(buf[..n].starts_with(b"HTTP/1.1 200"))
            };
            match tokio::time::timeout(std::time::Duration::from_secs(3), ok).await {
                Ok(Some(true)) => 0,
                _ => 1,
            }
        }
        "worker" | "beat" => {
            let Ok(cfg) = crate::app::Config::from_env() else {
                return 1;
            };
            let Ok(client) = redis::Client::open(cfg.redis_url.as_str()) else {
                return 1;
            };
            // redis 1.x added default timeouts (1 s connect, 500 ms response); 0.32 had none.
            let unbounded = redis::AsyncConnectionConfig::new()
                .set_connection_timeout(None)
                .set_response_timeout(None);
            let Ok(mut conn) = client
                .get_multiplexed_async_connection_with_config(&unbounded)
                .await
            else {
                return 1;
            };
            let key = format!("hookwise:{what}:heartbeat");
            let exists: redis::RedisResult<bool> =
                redis::AsyncCommands::exists(&mut conn, key).await;
            if exists.unwrap_or(false) { 0 } else { 1 }
        }
        _ => 2,
    }
}

/// Cutover gate (ADR-005): every stored routing-rule regex must compile under PCRE2. Patterns
/// that only the Python `regex` module understood (fuzzy matching, `\p{...}` sets it adds, ...)
/// are listed and the command exits 1.
pub async fn check_regexes(app: &crate::app::App) -> anyhow::Result<i32> {
    use sqlx::Row;
    let rows = sqlx::query("SELECT id, name, routing_rules FROM webhook_config WHERE routing_rules IS NOT NULL AND routing_rules <> '' ORDER BY id").fetch_all(&app.db).await?;
    let (mut checked, mut bad) = (0, 0);
    for row in rows {
        let (id, name, raw): (String, String, String) =
            (row.get("id"), row.get("name"), row.get("routing_rules"));
        let Ok(serde_json::Value::Array(rules)) = crate::pyjson::loads(&raw) else {
            continue;
        };
        for (i, rule) in rules.iter().enumerate() {
            let Some(pattern) = rule.get("regex").filter(|v| !v.is_null()) else {
                continue;
            };
            let pattern = crate::pyjson::py_str(pattern);
            checked += 1;
            if let Some(err) = crate::routing::regex_compile_error(&pattern) {
                bad += 1;
                println!(
                    "endpoint {id} ({name}) rule {}: {} does not compile under PCRE2: {err}",
                    i + 1,
                    crate::pyrepr::repr_str(&pattern)
                );
            }
        }
    }
    println!("checked {checked} routing regexes, {bad} incompatible");
    Ok(if bad == 0 { 0 } else { 1 })
}

/// Cutover gate (ADR-005), Rust side: read the JSON lines `rust/cutover_regex_sample.py` printed
/// in the Python image and repeat each rule evaluation with PCRE2. Returns 1 on any difference.
pub fn compare_regexes(input: impl std::io::BufRead) -> i32 {
    let (mut checked, mut differ, mut unreadable) = (0, 0, 0);
    for line in input.lines() {
        let Ok(line) = line else {
            unreadable += 1;
            continue;
        };
        if line.trim().is_empty() {
            continue;
        }
        let Ok(rec) = serde_json::from_str::<serde_json::Value>(&line) else {
            unreadable += 1;
            continue;
        };
        let (Some(pattern), Some(value), Some(python)) = (
            rec["pattern"].as_str(),
            rec["value"].as_str(),
            rec["matched"].as_bool(),
        ) else {
            unreadable += 1;
            continue;
        };
        checked += 1;
        let rust = crate::routing::routing_regex_matches(pattern, value);
        if rust != python {
            differ += 1;
            println!(
                "endpoint {} rule {}: {} on {} matched={python} in Python, matched={rust} under PCRE2",
                rec["config_id"].as_str().unwrap_or("?"),
                rec["rule"],
                crate::pyrepr::repr_str(pattern),
                crate::pyrepr::repr_str(&value.chars().take(120).collect::<String>()),
            );
        }
    }
    println!("compared {checked} rule evaluations: {differ} differ, {unreadable} unreadable lines");
    if differ == 0 && unreadable == 0 { 0 } else { 1 }
}

const USAGE: &str = "Usage: hookwise <command>\n\nCommands:\n  serve                    Run the web app (default)\n  worker                   Run the background worker\n  beat                     Run the scheduler\n  migrate                  Upgrade the database schema to head\n  bootstrap-admin [--reset-password]\n  clear-cw-cache\n  rotate-encryption-key\n  check-regexes [--compare]  Cutover check: stored routing regexes under PCRE2\n  healthcheck web|worker|beat\n";

/// Run one subcommand; returns the process exit code.
pub async fn run(args: &[String]) -> i32 {
    let command = args.first().map(String::as_str).unwrap_or("serve");
    let result: anyhow::Result<i32> = async {
        match command {
            "serve" => serve().await.map(|()| 0),
            "worker" => crate::startup::run_worker().await.map(|()| 0),
            "beat" => crate::startup::run_beat().await.map(|()| 0),
            "migrate" => {
                let app = crate::port::app().await?;
                crate::startup::ensure_celery_drained(&app).await?;
                crate::startup::migrate(&app).await.map(|()| 0)
            }
            "bootstrap-admin" | "clear-cw-cache" | "rotate-encryption-key" => {
                let app = crate::port::app().await?;
                crate::startup::rbac_bootstrap(&app).await;
                let outcome = match command {
                    "bootstrap-admin" => {
                        crate::cli::bootstrap_admin(
                            &app,
                            args.iter().any(|a| a == "--reset-password"),
                        )
                        .await
                    }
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
            "check-regexes" if args.iter().any(|a| a == "--compare") => {
                Ok(compare_regexes(std::io::stdin().lock()))
            }
            "check-regexes" => {
                let app = crate::port::app().await?;
                check_regexes(&app).await
            }
            "healthcheck" => {
                Ok(healthcheck(args.get(1).map(String::as_str).unwrap_or("web")).await)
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn compare_flags_engine_differences() {
        let same = "{\"config_id\":\"c\",\"rule\":1,\"pattern\":\"^db-\\\\d+$\",\"value\":\"DB-12\",\"matched\":true}\n";
        assert_eq!(super::compare_regexes(same.as_bytes()), 0);
        let differs = "{\"config_id\":\"c\",\"rule\":1,\"pattern\":\"(?:web){e<=1}\",\"value\":\"wab\",\"matched\":true}\n";
        assert_eq!(super::compare_regexes(differs.as_bytes()), 1);
    }

    #[tokio::test]
    async fn slow_headers_end_the_connection_and_a_stop_waits_for_requests() {
        let started = Arc::new(tokio::sync::Notify::new());
        let done = Arc::new(AtomicBool::new(false));
        let seen = (started.clone(), done.clone());
        let router = Router::new().fallback(move |req: Request| {
            let (started, done) = seen.clone();
            async move {
                if req.uri().path() == "/slow" {
                    started.notify_one();
                    tokio::time::sleep(Duration::from_millis(500)).await;
                    done.store(true, Ordering::SeqCst);
                }
                let ConnectInfo(peer) = req.extensions().get::<ConnectInfo<SocketAddr>>().unwrap();
                peer.ip().to_string()
            }
        });
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
        let server = tokio::spawn(serve_connections(
            listener,
            router,
            Duration::from_millis(300),
            async move { stopped.await.unwrap() },
        ));
        let answer = async |sent: &'static [u8]| {
            let mut s = tokio::net::TcpStream::connect(addr).await.unwrap();
            s.write_all(sent).await.unwrap();
            let mut got = Vec::new();
            // The server ends the connection; a reset counts as well.
            let read = s.read_to_end(&mut got);
            let _ = tokio::time::timeout(Duration::from_secs(10), read)
                .await
                .expect("the connection stayed open");
            String::from_utf8(got).unwrap()
        };
        let full = answer(b"GET / HTTP/1.1\r\nHost: x\r\nConnection: close\r\n\r\n").await;
        assert!(full.starts_with("HTTP/1.1 200") && full.ends_with("127.0.0.1"));
        for slow in [&b""[..], b"GET / HTTP/1.1\r\nHost: x\r\n"] {
            assert!(!answer(slow).await.contains("200 OK"));
        }
        let (last, answered_first) =
            tokio::join!(answer(b"GET /slow HTTP/1.1\r\nHost: x\r\n\r\n"), async {
                started.notified().await;
                stop.send(()).unwrap();
                tokio::time::timeout(Duration::from_secs(10), server)
                    .await
                    .expect("the server did not stop")
                    .unwrap();
                done.load(Ordering::SeqCst)
            });
        assert!(answered_first && last.starts_with("HTTP/1.1 200"));
    }
}
