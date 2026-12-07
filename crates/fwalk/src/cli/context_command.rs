use super::ContextOptions;
use clap::Subcommand;

#[derive(Subcommand)]
pub(crate) enum ContextCommand {
    Preview(ContextOptions),
    Render(ContextOptions),
}
