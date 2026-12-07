mod add_document;
mod cli_args;
mod command;
mod context_command;
mod context_options;
mod document_command;
mod output_format;
mod profile_command;
mod update_document;

use self::{
    add_document::AddDocument, cli_args::Cli, command::Command, context_command::ContextCommand,
    context_options::ContextOptions, document_command::DocumentCommand,
    output_format::OutputFormat, profile_command::ProfileCommand, update_document::UpdateDocument,
};
use crate::{RenderBudget, Store, StoreError};
use clap::Parser;
use serde::Serialize;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

pub struct CliRunner;

impl CliRunner {
    pub fn run() -> Result<(), StoreError> {
        let cli = Cli::parse();
        let path = match cli.database {
            Some(path) => path,
            None => Store::resolve_default_path()?,
        };
        Self::run_command(&path, cli.command)
    }

    fn run_command(path: &Path, command: Command) -> Result<(), StoreError> {
        match command {
            Command::Init => Self::initialize(path)?,
            command @ (Command::Document { .. }
            | Command::Profile { .. }
            | Command::Context { .. }) => Self::run_subcommand(path, command)?,
        }
        Ok(())
    }

    fn initialize(path: &Path) -> Result<(), StoreError> {
        Store::initialize(path)?;
        println!("initialized {}", path.display());
        Ok(())
    }

    fn run_subcommand(path: &Path, command: Command) -> Result<(), StoreError> {
        match command {
            Command::Document { command } => Self::run_document(path, command),
            Command::Profile { command } => Self::run_profile(path, command),
            Command::Context { command } => Self::run_context(path, command),
            Command::Init => unreachable!("init command handled separately"),
        }
    }

    fn run_document(path: &Path, command: DocumentCommand) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        match command {
            command @ (DocumentCommand::Add(_)
            | DocumentCommand::Show { .. }
            | DocumentCommand::List
            | DocumentCommand::Update(_)) => Self::run_document_content(&store, command)?,
            command @ (DocumentCommand::Enable { .. }
            | DocumentCommand::Disable { .. }
            | DocumentCommand::Delete { .. }) => Self::run_document_state(&store, command)?,
        }
        Ok(())
    }

    fn run_document_content(store: &Store, command: DocumentCommand) -> Result<(), StoreError> {
        match command {
            command @ (DocumentCommand::Add(_) | DocumentCommand::Show { .. }) => {
                Self::run_document_add_or_show(store, command)
            }
            command @ (DocumentCommand::List | DocumentCommand::Update(_)) => {
                Self::run_document_list_or_update(store, command)
            }
            _ => unreachable!("document state command routed separately"),
        }
    }

    fn run_document_add_or_show(store: &Store, command: DocumentCommand) -> Result<(), StoreError> {
        match command {
            DocumentCommand::Add(input) => Self::add_document(store, input),
            DocumentCommand::Show { slug } => Self::print_json(&store.show_document(&slug)?),
            _ => unreachable!("document list/update command routed separately"),
        }
    }

    fn add_document(store: &Store, input: AddDocument) -> Result<(), StoreError> {
        let body = Self::read_body(input.file.as_ref())?;
        store.add_document(input.kind, &input.slug, &input.title, &body)?;
        println!("added document {}", input.slug);
        Ok(())
    }

    fn run_document_list_or_update(
        store: &Store,
        command: DocumentCommand,
    ) -> Result<(), StoreError> {
        match command {
            DocumentCommand::List => Self::print_json(&store.list_documents()?),
            DocumentCommand::Update(input) => Self::update_document(store, input),
            _ => unreachable!("document add/show command routed separately"),
        }
    }

    fn update_document(store: &Store, input: UpdateDocument) -> Result<(), StoreError> {
        let body = input.file.as_ref().map(Self::read_file).transpose()?;
        store.update_document(&input.slug, input.title.as_deref(), body.as_deref())?;
        println!("updated document {}", input.slug);
        Ok(())
    }

    fn run_document_state(store: &Store, command: DocumentCommand) -> Result<(), StoreError> {
        match command {
            DocumentCommand::Enable { slug } => {
                store.update_document_enabled(&slug, true)?;
                println!("enabled document {}", slug);
            }
            DocumentCommand::Disable { slug } => {
                store.update_document_enabled(&slug, false)?;
                println!("disabled document {}", slug);
            }
            DocumentCommand::Delete { slug } => {
                store.delete_document(&slug)?;
                println!("deleted document {}", slug);
            }
            _ => unreachable!("document content command routed separately"),
        }
        Ok(())
    }

    fn run_profile(path: &Path, command: ProfileCommand) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        match command {
            command @ (ProfileCommand::Create { .. }
            | ProfileCommand::Show { .. }
            | ProfileCommand::List) => Self::run_profile_catalog(&store, command)?,
            command @ (ProfileCommand::Add { .. }
            | ProfileCommand::Remove { .. }
            | ProfileCommand::Activate { .. }) => Self::run_profile_membership(&store, command)?,
        }
        Ok(())
    }

    fn run_profile_catalog(store: &Store, command: ProfileCommand) -> Result<(), StoreError> {
        match command {
            ProfileCommand::Create { name } => Self::create_profile(store, &name)?,
            command @ (ProfileCommand::Show { .. } | ProfileCommand::List) => {
                Self::show_or_list_profiles(store, command)?
            }
            _ => unreachable!("profile membership command routed separately"),
        }
        Ok(())
    }

    fn create_profile(store: &Store, name: &str) -> Result<(), StoreError> {
        store.create_profile(name)?;
        println!("created profile {}", name);
        Ok(())
    }

    fn show_or_list_profiles(store: &Store, command: ProfileCommand) -> Result<(), StoreError> {
        match command {
            ProfileCommand::Show { name } => Self::print_json(&store.show_profile(&name)?),
            ProfileCommand::List => Self::print_json(&store.list_profiles()?),
            _ => unreachable!("profile create/membership command routed separately"),
        }
    }

    fn run_profile_membership(store: &Store, command: ProfileCommand) -> Result<(), StoreError> {
        match command {
            ProfileCommand::Add { profile, slug } => {
                store.add_document_to_profile(&profile, &slug)?;
                println!("added {} to {}", slug, profile);
            }
            ProfileCommand::Remove { profile, slug } => {
                store.remove_document_from_profile(&profile, &slug)?;
                println!("removed {} from {}", slug, profile);
            }
            ProfileCommand::Activate { name } => {
                store.activate_profile(&name)?;
                println!("activated profile {}", name);
            }
            _ => unreachable!("profile catalog command routed separately"),
        }
        Ok(())
    }

    fn run_context(path: &Path, command: ContextCommand) -> Result<(), StoreError> {
        let (options, preview) = match command {
            ContextCommand::Preview(options) => (options, true),
            ContextCommand::Render(options) => (options, false),
        };
        let store = Store::open_existing(path);
        let rendered = crate::ContextRenderer::render_active_context(
            &store,
            options.profile.as_deref(),
            RenderBudget::bytes(options.limit_bytes),
        )?;
        Self::render_context(&options, preview, &rendered)
    }

    fn render_context(
        options: &ContextOptions,
        preview: bool,
        rendered: &crate::RenderedContext,
    ) -> Result<(), StoreError> {
        match options.format {
            OutputFormat::Json => Self::print_json(rendered),
            OutputFormat::Text => Self::print_text_context(preview, rendered),
        }
    }

    fn print_text_context(
        preview: bool,
        rendered: &crate::RenderedContext,
    ) -> Result<(), StoreError> {
        if preview {
            println!("profile: {}", rendered.profile().unwrap_or("<none>"));
            println!("documents: {}", rendered.documents().len());
        }
        if !rendered.text().is_empty() {
            print!("{}", rendered.text());
        }
        for diagnostic in rendered.diagnostics() {
            eprintln!("{}: {}", diagnostic.code(), diagnostic.message());
        }
        Ok(())
    }

    fn read_body(file: Option<&PathBuf>) -> Result<String, StoreError> {
        match file {
            Some(path) => Self::read_file(path),
            None => {
                let mut body = String::new();
                io::stdin()
                    .read_to_string(&mut body)
                    .map_err(|error| StoreError::Io(error.to_string()))?;
                Ok(body)
            }
        }
    }

    fn read_file(path: &PathBuf) -> Result<String, StoreError> {
        fs::read_to_string(path).map_err(|error| StoreError::Io(error.to_string()))
    }

    fn print_json<T: Serialize>(value: &T) -> Result<(), StoreError> {
        let output = serde_json::to_string_pretty(value)
            .map_err(|error| StoreError::Io(error.to_string()))?;
        println!("{output}");
        Ok(())
    }
}
