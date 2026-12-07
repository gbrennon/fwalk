use super::ContextOptions;
use clap::Subcommand;

#[derive(Subcommand)]
pub enum ContextCommand {
    Preview(ContextOptions),
    Render(ContextOptions),
}
