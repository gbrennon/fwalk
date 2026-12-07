use crate::DocumentKind;
use clap::Args;
use std::path::PathBuf;

#[derive(Args)]
pub(crate) struct AddDocument {
    #[arg(long)]
    pub(crate) kind: DocumentKind,
    #[arg(long)]
    pub(crate) slug: String,
    #[arg(long)]
    pub(crate) title: String,
    #[arg(long)]
    pub(crate) file: Option<PathBuf>,
}
