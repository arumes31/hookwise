//! Run one worker task in-process, as the worker would run a queued job:
//! `cargo run --example run_task -- <task name> '<json args>' ['<json kwargs>'] [retries]`.
//! A retry the task asks for is scheduled in `hookwise:jobs:scheduled`, a polled result stored.

use serde_json::{Value as Json, json};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let task = argv
        .first()
        .ok_or_else(|| anyhow::anyhow!("usage: run_task <task> [args] [kwargs] [retries]"))?;
    let args: Json = argv
        .get(1)
        .map_or(Ok(json!([])), |a| hookwise_core::pyjson::loads(a))?;
    let kwargs: Json = argv
        .get(2)
        .map_or(Ok(json!({})), |a| hookwise_core::pyjson::loads(a))?;
    let retries: i64 = argv.get(3).map_or(Ok(0), |r| r.parse())?;
    let app = hookwise_core::app::App::start().await?;
    let mut job = hookwise_core::jobs::job(
        task,
        args.as_array().cloned().unwrap_or_default(),
        kwargs.as_object().cloned().unwrap_or_default(),
    );
    job["retries"] = json!(retries);
    hookwise_core::worker::execute(&app, &job).await;
    Ok(())
}
