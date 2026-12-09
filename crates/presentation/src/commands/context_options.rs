use super::OutputFormat;
use clap::Args;
use domain::RenderBudget;

#[derive(Args)]
pub struct ContextOptions {
    #[arg(long)]
    profile: Option<String>,
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    format: OutputFormat,
    #[arg(long, default_value_t = RenderBudget::default().max_bytes())]
    limit_bytes: usize,
}

impl ContextOptions {
    pub fn into_parts(self) -> (Option<String>, OutputFormat, usize) {
        (self.profile, self.format, self.limit_bytes)
    }
}
