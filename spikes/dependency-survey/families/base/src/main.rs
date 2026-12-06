use clap::Parser;
use serde::{Deserialize, Serialize};
#[derive(Parser, Deserialize, Serialize)]
struct Args {
    #[arg(long)]
    name: String,
}
fn main() {
    tracing_subscriber::fmt().with_env_filter("info").init();
    let a = Args::try_parse_from(["x", "--name", "n"]).unwrap();
    let rt = tokio::runtime::Runtime::new().unwrap();
    let s = rt.block_on(async { serde_json::to_string(&a).unwrap() });
    tracing::info!(%s, "base");
}
