use clap::Args;
use std::path::PathBuf;

#[derive(Args)]
pub struct UpdateDocument {
    slug: String,
    #[arg(long)]
    title: Option<String>,
    #[arg(long)]
    file: Option<PathBuf>,
}

impl UpdateDocument {
    pub fn into_parts(self) -> (String, Option<String>, Option<PathBuf>) {
        (self.slug, self.title, self.file)
    }
}
