use anyhow::Result;
use clap::Parser;
use log::info;
use dotenvy::dotenv;

mod agent;
mod config;
mod mqtt;
mod llm;

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// Path to configuration file
    #[arg(short, long, default_value = "config.toml")]
    config: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    // Load .env file if it exists
    dotenv().ok();
    
    // Initialize logger
    env_logger::init();

    let args = Args::parse();
    info!("Starting MQclaw v{}", env!("CARGO_PKG_VERSION"));

    // Load configuration
    let cfg = config::load_config(&args.config)?;
    info!("Configuration loaded");

    // Initialize agent
    let agent = agent::Agent::new(cfg).await?;

    // Run agent loop
    agent.run().await?;

    Ok(())
}
