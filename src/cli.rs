use clap::{Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(about = "A ReAct agent harness")]
pub struct Cli {
    /// Provider from reagent.toml, instead of the default one
    #[arg(long, global = true)]
    pub provider: Option<String>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Ask the model one question
    Ask { prompt: String },

    /// Check the model server and the model capabilities
    Doctor,
}
