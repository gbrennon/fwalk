use super::{
    AddDocument, Cli, Command, ContextCommand, DocumentCommand, OutputFormat, ProfileCommand,
    UpdateDocument,
};
use crate::{
    AgentKind, AgentProxy, GitRepositoryIdentityResolver, GlobalInstaller, RenderBudget, Store,
    StoreError,
};
use clap::Parser;
use serde::Serialize;
use std::env;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

pub struct CliRunner {
    _private: (),
}

impl CliRunner {
    pub fn run() -> Result<(), StoreError> {
        let (database, command) = Cli::parse().into_parts();
        match command {
            Command::Proxy {
                agent,
                real_executable,
                args,
            } => Self::run_proxy(agent, &real_executable, &args),
            Command::Init { global: true } => Self::initialize_global(),
            command => {
                let path = match database {
                    Some(path) => path,
                    None => Store::resolve_default_path()?,
                };
                Self::run_command(&path, command)
            }
        }
    }

    fn run_command(path: &Path, command: Command) -> Result<(), StoreError> {
        match command {
            Command::Init { global: false } => Self::initialize(path),
            Command::Document { command } => Self::run_document(path, command),
            Command::Profile { command } => Self::run_profile(path, command),
            Command::Context { command } => Self::run_context(path, command),
            command => Self::run_project_command(path, command),
        }
    }
    fn initialize_global() -> Result<(), StoreError> {
        let home = Self::home_directory()?;
        let data_home = Self::configured_directory("XDG_DATA_HOME", home.join(".local/share"));
        let config_home = Self::configured_directory("XDG_CONFIG_HOME", home.join(".config"));
        let executable = env::current_exe().map_err(|error| StoreError::Io(error.to_string()))?;
        let report = GlobalInstaller::install(&home, &data_home, &config_home, &executable)
            .map_err(|error| StoreError::Io(error.to_string()))?;
        println!("installed: {}", report.installed().join(", "));
        println!("skipped: {}", report.skipped().join(", "));
        println!("reload your shell with: {}", report.reload_command());
        Ok(())
    }

    fn run_proxy(
        agent: AgentKind,
        real_executable: &Path,
        args: &[std::ffi::OsString],
    ) -> Result<(), StoreError> {
        let cwd = env::current_dir().map_err(|error| StoreError::Io(error.to_string()))?;
        let status = AgentProxy::launch(agent, real_executable, args, &cwd)
            .map_err(|error| StoreError::Io(error.to_string()))?;
        Self::finish_child(status)
    }

    fn finish_child(status: std::process::ExitStatus) -> Result<(), StoreError> {
        match status.code() {
            Some(0) => Ok(()),
            Some(code) => std::process::exit(code),
            None => std::process::exit(1),
        }
    }

    fn home_directory() -> Result<PathBuf, StoreError> {
        env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| StoreError::Io("HOME must be set".to_string()))
    }

    fn configured_directory(variable: &str, fallback: PathBuf) -> PathBuf {
        env::var_os(variable)
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or(fallback)
    }

    fn initialize(path: &Path) -> Result<(), StoreError> {
        Store::initialize(path)?;
        println!("initialized {}", path.display());
        Ok(())
    }

    fn run_project_command(path: &Path, command: Command) -> Result<(), StoreError> {
        match command {
            Command::Link { profile } => Self::run_link(path, &profile),
            Command::Links => Self::run_links(path),
            Command::Unlink => Self::run_unlink(path),
            _ => unreachable!("project command dispatch received non-project command"),
        }
    }
}

impl CliRunner {
    fn run_document(path: &Path, command: DocumentCommand) -> Result<(), StoreError> {
        match command {
            DocumentCommand::Add(input) => Self::add_document(path, input),
            DocumentCommand::Update(input) => Self::update_document(path, input),
            DocumentCommand::Show { .. } | DocumentCommand::List => {
                Self::show_document(path, command)
            }
            DocumentCommand::Enable { .. }
            | DocumentCommand::Disable { .. }
            | DocumentCommand::Delete { .. } => Self::apply_document_state(path, command),
        }
    }

    fn add_document(path: &Path, input: AddDocument) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        let (kind, slug, title, file) = input.into_parts();
        let body = Self::read_body(file.as_ref())?;
        store.add_document(kind, &slug, &title, &body)?;
        println!("added document {}", slug);
        Ok(())
    }

    fn update_document(path: &Path, input: UpdateDocument) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        let (slug, title, file) = input.into_parts();
        let body = file.as_ref().map(Self::read_file).transpose()?;
        store.update_document(&slug, title.as_deref(), body.as_deref())?;
        println!("updated document {}", slug);
        Ok(())
    }

    fn show_document(path: &Path, command: DocumentCommand) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        match command {
            DocumentCommand::Show { slug } => Self::print_json(&store.show_document(&slug)?),
            DocumentCommand::List => Self::print_json(&store.list_documents()?),
            _ => unreachable!("document query dispatch received a mutation"),
        }
    }

    fn apply_document_state(path: &Path, command: DocumentCommand) -> Result<(), StoreError> {
        match command {
            DocumentCommand::Enable { slug } => Self::apply_document_enabled(path, &slug, true),
            DocumentCommand::Disable { slug } => Self::apply_document_enabled(path, &slug, false),
            DocumentCommand::Delete { slug } => Self::delete_document(path, &slug),
            _ => unreachable!("document state dispatch received a different command"),
        }
    }

    fn apply_document_enabled(path: &Path, slug: &str, enabled: bool) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        store.update_document_enabled(slug, enabled)?;
        let state = match enabled {
            true => "enabled",
            false => "disabled",
        };
        println!("{state} document {slug}");
        Ok(())
    }

    fn delete_document(path: &Path, slug: &str) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        store.delete_document(slug)?;
        println!("deleted document {slug}");
        Ok(())
    }

    fn run_profile(path: &Path, command: ProfileCommand) -> Result<(), StoreError> {
        match command {
            ProfileCommand::Create { name } => Self::create_profile(path, &name),
            ProfileCommand::Activate { name } => Self::activate_profile(path, &name),
            ProfileCommand::Show { .. } | ProfileCommand::List => Self::show_profile(path, command),
            ProfileCommand::Add { .. } | ProfileCommand::Remove { .. } => {
                Self::update_profile_documents(path, command)
            }
        }
    }

    fn create_profile(path: &Path, name: &str) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        store.create_profile(name)?;
        println!("created profile {name}");
        Ok(())
    }

    fn activate_profile(path: &Path, name: &str) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        store.activate_profile(name)?;
        println!("activated profile {name}");
        Ok(())
    }

    fn show_profile(path: &Path, command: ProfileCommand) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        match command {
            ProfileCommand::Show { name } => Self::print_json(&store.show_profile(&name)?),
            ProfileCommand::List => Self::print_json(&store.list_profiles()?),
            _ => unreachable!("profile query dispatch received a mutation"),
        }
    }

    fn update_profile_documents(path: &Path, command: ProfileCommand) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        match command {
            ProfileCommand::Add { profile, slug } => {
                store.add_document_to_profile(&profile, &slug)?;
                println!("added {slug} to {profile}");
            }
            ProfileCommand::Remove { profile, slug } => {
                store.remove_document_from_profile(&profile, &slug)?;
                println!("removed {slug} from {profile}");
            }
            _ => unreachable!("profile document dispatch received a different command"),
        }
        Ok(())
    }

    fn run_context(path: &Path, command: ContextCommand) -> Result<(), StoreError> {
        let (options, preview) = match command {
            ContextCommand::Preview(options) => (options, true),
            ContextCommand::Render(options) => (options, false),
        };
        let (profile, format, limit_bytes) = options.into_parts();
        let store = Store::open_existing(path);
        let rendered = crate::ContextRenderer::render_active_context(
            &store,
            profile.as_deref(),
            RenderBudget::bytes(limit_bytes),
        )?;
        Self::render_context_output(rendered, preview, format)
    }

    fn render_context_output(
        rendered: crate::RenderedContext,
        preview: bool,
        format: OutputFormat,
    ) -> Result<(), StoreError> {
        match format {
            OutputFormat::Json => Self::print_json(&rendered),
            OutputFormat::Text => Self::print_text_context(&rendered, preview),
        }
    }

    fn print_text_context(
        rendered: &crate::RenderedContext,
        preview: bool,
    ) -> Result<(), StoreError> {
        Self::print_context_preview(rendered, preview);
        Self::print_context_body(rendered);
        Self::print_context_diagnostics(rendered);
        Ok(())
    }

    fn print_context_preview(rendered: &crate::RenderedContext, preview: bool) {
        let _printed = preview.then(|| {
            println!("profile: {}", rendered.profile().unwrap_or("<none>"));
            println!("documents: {}", rendered.documents().len());
        });
    }

    fn print_context_body(rendered: &crate::RenderedContext) {
        match rendered.text().is_empty() {
            true => {}
            false => print!("{}", rendered.text()),
        }
    }

    fn print_context_diagnostics(rendered: &crate::RenderedContext) {
        rendered.diagnostics().iter().for_each(|diagnostic| {
            eprintln!("{}: {}", diagnostic.code(), diagnostic.message());
        });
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

    fn current_repository() -> Result<crate::ProjectIdentity, StoreError> {
        let cwd = std::env::current_dir().map_err(|error| StoreError::Io(error.to_string()))?;
        GitRepositoryIdentityResolver::new(cwd).current()
    }

    fn run_link(path: &Path, profile: &str) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        let identity = Self::current_repository()?;
        store.link_project(&identity, profile)?;
        println!("linked {} to profile {}", identity.project_key(), profile);
        Ok(())
    }

    fn run_links(path: &Path) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        store.list_project_links()?.into_iter().for_each(
            |(project_key, repository_root, profile)| {
                println!("{project_key}\t{profile}\t{}", repository_root.display());
            },
        );
        Ok(())
    }

    fn run_unlink(path: &Path) -> Result<(), StoreError> {
        let store = Store::open(path)?;
        let identity = Self::current_repository()?;
        store.unlink_project(identity.repository_root())?;
        println!("unlinked {}", identity.project_key());
        Ok(())
    }
}
