use super::Command;
use clap::Parser;
use std::path::PathBuf;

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
