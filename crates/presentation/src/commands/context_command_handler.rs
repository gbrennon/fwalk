use super::{ContextCommand, OutputFormat};
use crate::serialization::RenderedContextDto;
use application::{ApplicationError, ApplicationService};
use domain::{RenderBudget, RenderedContext};
use serde::Serialize;

pub struct ContextCommandHandler<'a> {
    service: &'a ApplicationService,
    database: &'a str,
}

impl<'a> ContextCommandHandler<'a> {
    pub fn new(service: &'a ApplicationService, database: &'a str) -> Self {
        Self { service, database }
    }

    pub fn run(&self, command: ContextCommand) -> Result<(), ApplicationError> {
        let (options, preview) = match command {
            ContextCommand::Preview(options) => (options, true),
            ContextCommand::Render(options) => (options, false),
        };
        let (profile, format, limit_bytes) = options.into_parts();
        let rendered = self.service.render_context(
            self.database,
            profile.as_deref(),
            RenderBudget::bytes(limit_bytes),
        )?;
        self.render_output(rendered, preview, format)
    }

    fn render_output(
        &self,
        rendered: RenderedContext,
        preview: bool,
        format: OutputFormat,
    ) -> Result<(), ApplicationError> {
        match format {
            OutputFormat::Json => self.print_json(&RenderedContextDto::from(&rendered)),
            OutputFormat::Text => self.print_text(&rendered, preview),
        }
    }

    fn print_text(
        &self,
        rendered: &RenderedContext,
        preview: bool,
    ) -> Result<(), ApplicationError> {
        self.print_preview(rendered, preview);
        print!("{}", rendered.text());
        rendered
            .diagnostics()
            .iter()
            .for_each(|diagnostic| eprintln!("{}: {}", diagnostic.code(), diagnostic.message()));
        Ok(())
    }

    fn print_preview(&self, rendered: &RenderedContext, preview: bool) {
        if preview {
            println!("profile: {}", rendered.profile().unwrap_or("<none>"));
            println!("documents: {}", rendered.documents().len());
        }
    }

    fn print_json<T: Serialize>(&self, value: &T) -> Result<(), ApplicationError> {
        let output = serde_json::to_string_pretty(value)?;
        println!("{output}");
        Ok(())
    }
}
