//! UBUNDENT CLI Binary

use clap::Parser;
use tracing_subscriber::{fmt, EnvFilter};
use ubundent_cli::{run_cli, Cli};

fn main() -> anyhow::Result<()> {
    // Initialize tracing
    fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .with_target(false)
        .init();

    let cli = Cli::parse();
    run_cli(cli)
}
