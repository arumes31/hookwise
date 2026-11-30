//! Run the Rust worker (default) or beat (`beat`) until stopped: `cargo run --example worker -- [beat]`.

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    if std::env::args().nth(1).as_deref() == Some("beat") {
        hookwise_core::worker::run_beat().await
    } else {
        hookwise_core::worker::run_worker().await
    }
}
