use clap::Parser;
use std::path::PathBuf;

#[path = "commands/mod.rs"]
mod commands;

pub use commands::{
    AddDocument, CliRunner, Command, ContextCommand, ContextOptions, DocumentCommand, OutputFormat,
    ProfileCommand, UpdateDocument,
};

#[derive(Parser)]
#[command(
    name = "fwalk",
    version,
    about = "Manage global instructions, specs, and plans"
)]
pub struct CommandLine {
    #[arg(long, global = true, help = "Maintenance/testing database override")]
    database: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

impl CommandLine {
    pub fn into_parts(self) -> (Option<PathBuf>, Command) {
        (self.database, self.command)
    }
}
