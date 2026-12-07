use super::Command;
use clap::Parser;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "fwalk",
    version,
    about = "Manage global instructions, specs, and plans"
)]
pub(crate) struct Cli {
    #[arg(long, global = true, help = "Maintenance/testing database override")]
    pub(crate) database: Option<PathBuf>,
    #[command(subcommand)]
    pub(crate) command: Command,
}
