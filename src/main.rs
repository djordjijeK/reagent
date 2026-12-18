use std::path::Path;

use clap::Parser;
use reagent::cli::{Cli, Command};
use reagent::commands;
use reagent::config::Config;
use reagent::llm::LlmClient;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let config = Config::load(Path::new("reagent.toml"))?;
    let provider = config.into_provider(cli.provider)?;
    let llm_client = LlmClient::new(provider)?;

    match cli.command {
        Command::Ask { prompt } => commands::ask(&llm_client, prompt).await?,
        Command::Doctor => commands::doctor(&llm_client).await?,
    }

    Ok(())
}
