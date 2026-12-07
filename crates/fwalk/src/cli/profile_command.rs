use clap::Subcommand;

#[derive(Subcommand)]
pub(crate) enum ProfileCommand {
    Create { name: String },
    Show { name: String },
    List,
    Add { profile: String, slug: String },
    Remove { profile: String, slug: String },
    Activate { name: String },
}
