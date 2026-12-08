use clap::Parser;
use std::path::PathBuf;

mod add_document;
mod cli_runner;
mod command;
mod context_command;
mod context_options;
mod document_command;
mod output_format;
mod profile_command;
mod update_document;

pub use add_document::AddDocument;
pub use cli_runner::CliRunner;
pub use command::Command;
pub use context_command::ContextCommand;
pub use context_options::ContextOptions;
pub use document_command::DocumentCommand;
pub use output_format::OutputFormat;
pub use profile_command::ProfileCommand;
pub use update_document::UpdateDocument;

#[derive(Parser)]
#[command(
    name = "fwalk",
    version,
    about = "Manage global instructions, specs, and plans"
)]
pub struct Cli {
    #[arg(long, global = true, help = "Maintenance/testing database override")]
    database: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

impl Cli {
    pub fn into_parts(self) -> (Option<PathBuf>, Command) {
        (self.database, self.command)
    }
}
