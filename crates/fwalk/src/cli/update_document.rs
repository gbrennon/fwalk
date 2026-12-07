use clap::Args;
use std::path::PathBuf;

#[derive(Args)]
pub(crate) struct UpdateDocument {
    pub(crate) slug: String,
    #[arg(long)]
    pub(crate) title: Option<String>,
    #[arg(long)]
    pub(crate) file: Option<PathBuf>,
}
