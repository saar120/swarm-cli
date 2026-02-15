mod agent;
mod app;
mod config;
mod input;
mod swarm;
mod ui;

use clap::Parser;
use color_eyre::Result;
use config::CliArgs;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;

    let args = CliArgs::parse();

    // Log to file so we don't interfere with the TUI
    let log_file = std::fs::File::create(
        dirs::data_local_dir()
            .unwrap_or_else(|| std::path::PathBuf::from("."))
            .join("swarm-dashboard.log"),
    )
    .unwrap_or_else(|_| {
        std::fs::File::create("/tmp/swarm-dashboard.log").expect("Failed to create log file")
    });

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive("swarm_dashboard=debug".parse().unwrap()))
        .with_writer(log_file)
        .with_ansi(false)
        .init();

    tracing::info!("Starting Swarm Dashboard v{}", env!("CARGO_PKG_VERSION"));

    let mut app = app::App::new(args).await?;
    app.run().await?;

    Ok(())
}
