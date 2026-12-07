use super::{AddDocument, UpdateDocument};
use clap::Subcommand;

#[derive(Subcommand)]
pub(crate) enum DocumentCommand {
    Add(AddDocument),
    Show { slug: String },
    List,
    Update(UpdateDocument),
    Enable { slug: String },
    Disable { slug: String },
    Delete { slug: String },
}
