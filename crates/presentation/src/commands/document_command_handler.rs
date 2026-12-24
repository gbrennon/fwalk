use super::{AddDocument, DocumentCommand, UpdateDocument};
use crate::serialization::DocumentSummaryDto;
use application::{ApplicationError, ApplicationService, DocumentInput};
use serde::Serialize;
use std::io;
use std::path::Path;

pub struct DocumentCommandHandler<'a> {
    service: &'a ApplicationService,
    database: &'a str,
}

impl<'a> DocumentCommandHandler<'a> {
    pub fn new(service: &'a ApplicationService, database: &'a str) -> Self {
        Self { service, database }
    }

    pub fn run(&self, command: DocumentCommand) -> Result<(), ApplicationError> {
        match command {
            DocumentCommand::Add(input) => self.add(input),
            DocumentCommand::Update(input) => self.update(input),
            DocumentCommand::Show { .. } | DocumentCommand::List => self.show(command),
            DocumentCommand::Enable { .. }
            | DocumentCommand::Disable { .. }
            | DocumentCommand::Delete { .. } => self.apply_state(command),
        }
    }

    fn add(&self, input: AddDocument) -> Result<(), ApplicationError> {
        let (kind, slug, title, file) = input.into_parts();
        let body = self.read_body(file.as_deref())?;
        let document = DocumentInput::new(kind, slug, title, body);
        self.service.add_document(self.database, &document)?;
        println!("added document {}", document.slug());
        Ok(())
    }

    fn update(&self, input: UpdateDocument) -> Result<(), ApplicationError> {
        let (slug, title, file) = input.into_parts();
        let body = file
            .as_deref()
            .map(|path| self.read_file(path))
            .transpose()?;
        self.service
            .update_document(self.database, &slug, title.as_deref(), body.as_deref())?;
        println!("updated document {slug}");
        Ok(())
    }

    fn show(&self, command: DocumentCommand) -> Result<(), ApplicationError> {
        match command {
            DocumentCommand::Show { slug } => {
                let (summary, body) = self.service.show_document(self.database, &slug)?;
                self.print_json(&(DocumentSummaryDto::from(&summary), body))
            }
            DocumentCommand::List => {
                let summaries = self.service.list_documents(self.database)?;
                let summaries = summaries
                    .iter()
                    .map(DocumentSummaryDto::from)
                    .collect::<Vec<_>>();
                self.print_json(&summaries)
            }
            _ => unreachable!("document query dispatch received a mutation"),
        }
    }

    fn apply_state(&self, command: DocumentCommand) -> Result<(), ApplicationError> {
        match command {
            DocumentCommand::Enable { slug } => self.set_enabled(&slug, true),
            DocumentCommand::Disable { slug } => self.set_enabled(&slug, false),
            DocumentCommand::Delete { slug } => self.delete(&slug),
            _ => unreachable!("document state dispatch received a different command"),
        }
    }

    fn set_enabled(&self, slug: &str, enabled: bool) -> Result<(), ApplicationError> {
        self.service
            .update_document_enabled(self.database, slug, enabled)?;
        let state = if enabled { "enabled" } else { "disabled" };
        println!("{state} document {slug}");
        Ok(())
    }

    fn delete(&self, slug: &str) -> Result<(), ApplicationError> {
        self.service.delete_document(self.database, slug)?;
        println!("deleted document {slug}");
        Ok(())
    }

    fn read_body(&self, file: Option<&Path>) -> Result<String, ApplicationError> {
        match file {
            Some(path) => self.read_file(path),
            None => io::read_to_string(io::stdin()).map_err(ApplicationError::from),
        }
    }

    fn read_file(&self, path: &Path) -> Result<String, ApplicationError> {
        std::fs::read_to_string(path).map_err(ApplicationError::from)
    }

    fn print_json<T: Serialize>(&self, value: &T) -> Result<(), ApplicationError> {
        let output = serde_json::to_string_pretty(value)?;
        println!("{output}");
        Ok(())
    }
}
