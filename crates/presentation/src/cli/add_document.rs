use clap::Args;
use domain::DocumentKind;
use std::path::PathBuf;

#[derive(Args)]
pub struct AddDocument {
    #[arg(long)]
    kind: DocumentKind,
    #[arg(long)]
    slug: String,
    #[arg(long)]
    title: String,
    #[arg(long)]
    file: Option<PathBuf>,
}

impl AddDocument {
    pub fn into_parts(self) -> (DocumentKind, String, String, Option<PathBuf>) {
        (self.kind, self.slug, self.title, self.file)
    }
}
