use super::{ContextCommand, DocumentCommand, ProfileCommand};
use clap::Subcommand;

#[derive(Subcommand)]
pub(crate) enum Command {
    Init,
    Document {
        #[command(subcommand)]
        command: DocumentCommand,
    },
    Profile {
        #[command(subcommand)]
        command: ProfileCommand,
    },
    Context {
        #[command(subcommand)]
        command: ContextCommand,
    },
}
