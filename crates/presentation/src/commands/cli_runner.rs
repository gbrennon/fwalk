use super::{
    AddDocument, Command, ContextCommand, DocumentCommand, OutputFormat, ProfileCommand,
    UpdateDocument,
};
use crate::command_line::CommandLine;
use application::{ApplicationError, CliPort, DocumentInput};
use clap::Parser;
use domain::{RenderBudget, RenderedContext};
use serde::Serialize;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::Path;

pub struct CliRunner {
    _private: (),
}

impl CliRunner {
    pub fn run<S: CliPort>(service: S) -> Result<(), ApplicationError> {
        let (database_override, command) = CommandLine::parse().into_parts();
        match command {
            Command::Proxy {
                agent,
                real_executable,
                args,
            } => Self::run_proxy(&service, &agent, &real_executable, &args),
            Command::Init { global: true } => Self::initialize_global(&service),
            command => {
                let database = match database_override {
                    Some(path) => path.to_string_lossy().into_owned(),
                    None => service.resolve_default_path()?,
                };
                Self::run_command(&service, &database, command)
            }
        }
    }

    fn run_command<S: CliPort>(
        service: &S,
        database: &str,
        command: Command,
    ) -> Result<(), ApplicationError> {
        match command {
            Command::Init { global: false } => Self::initialize(service, database),
            Command::Document { command } => Self::run_document(service, database, command),
            Command::Profile { command } => Self::run_profile(service, database, command),
            Command::Context { command } => Self::run_context(service, database, command),
            command => Self::run_project_command(service, database, command),
        }
    }

    fn initialize_global<S: CliPort>(service: &S) -> Result<(), ApplicationError> {
        let report = service.initialize_global()?;
        println!("installed: {}", report.installed().join(", "));
        println!("skipped: {}", report.skipped().join(", "));
        println!("reload your shell with: {}", report.reload_command());
        Ok(())
    }

    fn run_proxy<S: CliPort>(
        service: &S,
        agent: &str,
        real_executable: &Path,
        args: &[std::ffi::OsString],
    ) -> Result<(), ApplicationError> {
        let cwd = env::current_dir()?;
        let status = service.run_proxy(
            agent,
            &real_executable.to_string_lossy(),
            args,
            &cwd.to_string_lossy(),
        )?;
        Self::finish_child(status);
        Ok(())
    }

    fn finish_child(status: std::process::ExitStatus) {
        match status.code() {
            Some(0) => {}
            Some(code) => std::process::exit(code),
            None => std::process::exit(1),
        }
    }

    fn initialize<S: CliPort>(service: &S, database: &str) -> Result<(), ApplicationError> {
        service.initialize(database)?;
        println!("initialized {database}");
        Ok(())
    }

    fn run_project_command<S: CliPort>(
        service: &S,
        database: &str,
        command: Command,
    ) -> Result<(), ApplicationError> {
        match command {
            Command::Link { profile } => Self::run_link(service, database, &profile),
            Command::Links => Self::run_links(service, database),
            Command::Unlink => Self::run_unlink(service, database),
            _ => unreachable!("project command dispatch received non-project command"),
        }
    }

    fn run_document<S: CliPort>(
        service: &S,
        database: &str,
        command: DocumentCommand,
    ) -> Result<(), ApplicationError> {
        match command {
            DocumentCommand::Add(input) => Self::add_document(service, database, input),
            DocumentCommand::Update(input) => Self::update_document(service, database, input),
            DocumentCommand::Show { .. } | DocumentCommand::List => {
                Self::show_document(service, database, command)
            }
            DocumentCommand::Enable { .. }
            | DocumentCommand::Disable { .. }
            | DocumentCommand::Delete { .. } => {
                Self::apply_document_state(service, database, command)
            }
        }
    }

    fn add_document<S: CliPort>(
        service: &S,
        database: &str,
        input: AddDocument,
    ) -> Result<(), ApplicationError> {
        let (kind, slug, title, file) = input.into_parts();
        let body = Self::read_body(file.as_deref())?;
        let document = DocumentInput::new(kind, slug, title, body);
        service.add_document(database, &document)?;
        println!("added document {}", document.slug());
        Ok(())
    }

    fn update_document<S: CliPort>(
        service: &S,
        database: &str,
        input: UpdateDocument,
    ) -> Result<(), ApplicationError> {
        let (slug, title, file) = input.into_parts();
        let body = file.as_deref().map(Self::read_file).transpose()?;
        service.update_document(database, &slug, title.as_deref(), body.as_deref())?;
        println!("updated document {slug}");
        Ok(())
    }

    fn show_document<S: CliPort>(
        service: &S,
        database: &str,
        command: DocumentCommand,
    ) -> Result<(), ApplicationError> {
        match command {
            DocumentCommand::Show { slug } => {
                Self::print_json(&service.show_document(database, &slug)?)
            }
            DocumentCommand::List => Self::print_json(&service.list_documents(database)?),
            _ => unreachable!("document query dispatch received a mutation"),
        }
    }

    fn apply_document_state<S: CliPort>(
        service: &S,
        database: &str,
        command: DocumentCommand,
    ) -> Result<(), ApplicationError> {
        match command {
            DocumentCommand::Enable { slug } => {
                Self::apply_document_enabled(service, database, &slug, true)
            }
            DocumentCommand::Disable { slug } => {
                Self::apply_document_enabled(service, database, &slug, false)
            }
            DocumentCommand::Delete { slug } => Self::delete_document(service, database, &slug),
            _ => unreachable!("document state dispatch received a different command"),
        }
    }

    fn apply_document_enabled<S: CliPort>(
        service: &S,
        database: &str,
        slug: &str,
        enabled: bool,
    ) -> Result<(), ApplicationError> {
        service.update_document_enabled(database, slug, enabled)?;
        let state = match enabled {
            true => "enabled",
            false => "disabled",
        };
        println!("{state} document {slug}");
        Ok(())
    }

    fn delete_document<S: CliPort>(
        service: &S,
        database: &str,
        slug: &str,
    ) -> Result<(), ApplicationError> {
        service.delete_document(database, slug)?;
        println!("deleted document {slug}");
        Ok(())
    }

    fn run_profile<S: CliPort>(
        service: &S,
        database: &str,
        command: ProfileCommand,
    ) -> Result<(), ApplicationError> {
        match command {
            ProfileCommand::Create { name } => Self::create_profile(service, database, &name),
            ProfileCommand::Activate { name } => Self::activate_profile(service, database, &name),
            ProfileCommand::Show { .. } | ProfileCommand::List => {
                Self::show_profile(service, database, command)
            }
            ProfileCommand::Add { .. } | ProfileCommand::Remove { .. } => {
                Self::update_profile_documents(service, database, command)
            }
        }
    }

    fn create_profile<S: CliPort>(
        service: &S,
        database: &str,
        name: &str,
    ) -> Result<(), ApplicationError> {
        service.create_profile(database, name)?;
        println!("created profile {name}");
        Ok(())
    }

    fn activate_profile<S: CliPort>(
        service: &S,
        database: &str,
        name: &str,
    ) -> Result<(), ApplicationError> {
        service.activate_profile(database, name)?;
        println!("activated profile {name}");
        Ok(())
    }

    fn show_profile<S: CliPort>(
        service: &S,
        database: &str,
        command: ProfileCommand,
    ) -> Result<(), ApplicationError> {
        match command {
            ProfileCommand::Show { name } => {
                Self::print_json(&service.show_profile(database, &name)?)
            }
            ProfileCommand::List => Self::print_json(&service.list_profiles(database)?),
            _ => unreachable!("profile query dispatch received a mutation"),
        }
    }

    fn update_profile_documents<S: CliPort>(
        service: &S,
        database: &str,
        command: ProfileCommand,
    ) -> Result<(), ApplicationError> {
        match command {
            ProfileCommand::Add { profile, slug } => {
                service.add_document_to_profile(database, &profile, &slug)?;
                println!("added {slug} to {profile}");
            }
            ProfileCommand::Remove { profile, slug } => {
                service.remove_document_from_profile(database, &profile, &slug)?;
                println!("removed {slug} from {profile}");
            }
            _ => unreachable!("profile document dispatch received a different command"),
        }
        Ok(())
    }

    fn run_context<S: CliPort>(
        service: &S,
        database: &str,
        command: ContextCommand,
    ) -> Result<(), ApplicationError> {
        let (options, preview) = match command {
            ContextCommand::Preview(options) => (options, true),
            ContextCommand::Render(options) => (options, false),
        };
        let (profile, format, limit_bytes) = options.into_parts();
        let rendered = service.render_context(
            database,
            profile.as_deref(),
            RenderBudget::bytes(limit_bytes),
        )?;
        Self::render_context_output(rendered, preview, format)
    }

    fn render_context_output(
        rendered: RenderedContext,
        preview: bool,
        format: OutputFormat,
    ) -> Result<(), ApplicationError> {
        match format {
            OutputFormat::Json => Self::print_json(&rendered),
            OutputFormat::Text => Self::print_text_context(&rendered, preview),
        }
    }

    fn print_text_context(
        rendered: &RenderedContext,
        preview: bool,
    ) -> Result<(), ApplicationError> {
        Self::print_preview(rendered, preview);
        print!("{}", rendered.text());
        rendered.diagnostics().iter().for_each(|diagnostic| {
            eprintln!("{}: {}", diagnostic.code(), diagnostic.message());
        });
        Ok(())
    }

    fn print_preview(rendered: &RenderedContext, preview: bool) {
        let _ = preview.then(|| {
            println!("profile: {}", rendered.profile().unwrap_or("<none>"));
            println!("documents: {}", rendered.documents().len());
        });
    }

    fn read_body(file: Option<&Path>) -> Result<String, ApplicationError> {
        match file {
            Some(path) => Self::read_file(path),
            None => {
                let mut body = String::new();
                io::stdin().read_to_string(&mut body)?;
                Ok(body)
            }
        }
    }

    fn read_file(path: &Path) -> Result<String, ApplicationError> {
        fs::read_to_string(path).map_err(ApplicationError::from)
    }

    fn print_json<T: Serialize>(value: &T) -> Result<(), ApplicationError> {
        let output = serde_json::to_string_pretty(value)?;
        println!("{output}");
        Ok(())
    }

    fn run_link<S: CliPort>(
        service: &S,
        database: &str,
        profile: &str,
    ) -> Result<(), ApplicationError> {
        let project = service.link_project(database, profile)?;
        println!("linked {project} to profile {profile}");
        Ok(())
    }

    fn run_links<S: CliPort>(service: &S, database: &str) -> Result<(), ApplicationError> {
        service.list_project_links(database)?.into_iter().for_each(
            |(project_key, repository_root, profile)| {
                println!("{project_key}\t{profile}\t{repository_root}");
            },
        );
        Ok(())
    }

    fn run_unlink<S: CliPort>(service: &S, database: &str) -> Result<(), ApplicationError> {
        let project = service.unlink_project(database)?;
        println!("unlinked {project}");
        Ok(())
    }
}
