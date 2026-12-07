use super::OutputFormat;
use crate::RenderBudget;
use clap::Args;

#[derive(Args)]
pub(crate) struct ContextOptions {
    #[arg(long)]
    pub(crate) profile: Option<String>,
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    pub(crate) format: OutputFormat,
    #[arg(long, default_value_t = RenderBudget::default().max_bytes())]
    pub(crate) limit_bytes: usize,
}
