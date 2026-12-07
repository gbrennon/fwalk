use crate::{DocumentKind, RenderBudget, Store, StoreError};
use clap::{Args, Parser, Subcommand, ValueEnum};
use serde::Serialize;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

#[derive(Parser)]
#[command(
    name = "fwalk",
    version,
    about = "Manage global instructions, specs, and plans"
)]
struct Cli {
    #[arg(long, global = true, help = "Maintenance/testing database override")]
    database: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Init,
    Document {
        #[command(subcommand)]
        command: DocumentCommand,
    },
    Profile {
        #[command(subcommand)]
        command: ProfileCommand,
    },
    Context {
        #[command(subcommand)]
        command: ContextCommand,
    },
}

#[derive(Subcommand)]
enum DocumentCommand {
    Add(AddDocument),
    Show { slug: String },
    List,
    Update(UpdateDocument),
    Enable { slug: String },
    Disable { slug: String },
    Delete { slug: String },
}

#[derive(Args)]
struct AddDocument {
    #[arg(long)]
    kind: DocumentKind,
    #[arg(long)]
    slug: String,
    #[arg(long)]
    title: String,
    #[arg(long)]
    file: Option<PathBuf>,
}

#[derive(Args)]
struct UpdateDocument {
    slug: String,
    #[arg(long)]
    title: Option<String>,
    #[arg(long)]
    file: Option<PathBuf>,
}

#[derive(Subcommand)]
enum ProfileCommand {
    Create { name: String },
    Show { name: String },
    List,
    Add { profile: String, slug: String },
    Remove { profile: String, slug: String },
    Activate { name: String },
}

#[derive(Subcommand)]
enum ContextCommand {
    Preview(ContextOptions),
    Render(ContextOptions),
}

#[derive(Args)]
struct ContextOptions {
    #[arg(long)]
    profile: Option<String>,
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    format: OutputFormat,
    #[arg(long, default_value_t = RenderBudget::default().max_bytes)]
    limit_bytes: usize,
}

#[derive(Clone, Copy, ValueEnum)]
enum OutputFormat {
    Json,
    Text,
}

pub fn run() -> Result<(), StoreError> {
    let cli = Cli::parse();
    let path = match cli.database {
        Some(path) => path,
        None => Store::resolve_default_path()?,
    };
    match cli.command {
        Command::Init => {
            Store::initialize(&path)?;
            println!("initialized {}", path.display());
        }
        Command::Document { command } => run_document(&path, command)?,
        Command::Profile { command } => run_profile(&path, command)?,
        Command::Context { command } => run_context(&path, command)?,
    }
    Ok(())
}

fn run_document(path: &Path, command: DocumentCommand) -> Result<(), StoreError> {
    let store = Store::open(path)?;
    match command {
        DocumentCommand::Add(input) => {
            let body = read_body(input.file.as_ref())?;
            store.add_document(input.kind, &input.slug, &input.title, &body)?;
            println!("added document {}", input.slug);
        }
        DocumentCommand::Show { slug } => print_json(&store.show_document(&slug)?)?,
        DocumentCommand::List => print_json(&store.list_documents()?)?,
        DocumentCommand::Update(input) => {
            let body = input.file.as_ref().map(read_file).transpose()?;
            store.update_document(&input.slug, input.title.as_deref(), body.as_deref())?;
            println!("updated document {}", input.slug);
        }
        DocumentCommand::Enable { slug } => {
            store.set_document_enabled(&slug, true)?;
            println!("enabled document {}", slug);
        }
        DocumentCommand::Disable { slug } => {
            store.set_document_enabled(&slug, false)?;
            println!("disabled document {}", slug);
        }
        DocumentCommand::Delete { slug } => {
            store.delete_document(&slug)?;
            println!("deleted document {}", slug);
        }
    }
    Ok(())
}

fn run_profile(path: &Path, command: ProfileCommand) -> Result<(), StoreError> {
    let store = Store::open(path)?;
    match command {
        ProfileCommand::Create { name } => {
            store.create_profile(&name)?;
            println!("created profile {}", name);
        }
        ProfileCommand::Show { name } => print_json(&store.show_profile(&name)?)?,
        ProfileCommand::List => print_json(&store.list_profiles()?)?,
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
    if matches!(options.format, OutputFormat::Json) {
        print_json(&rendered)?;
    } else {
        if preview {
            println!(
                "profile: {}",
                rendered.profile.as_deref().unwrap_or("<none>")
            );
            println!("documents: {}", rendered.documents.len());
        }
        if !rendered.text.is_empty() {
            print!("{}", rendered.text);
        }
        for diagnostic in rendered.diagnostics {
            eprintln!("{}: {}", diagnostic.code, diagnostic.message);
        }
    }
    Ok(())
}

fn read_body(file: Option<&PathBuf>) -> Result<String, StoreError> {
    match file {
        Some(path) => read_file(path),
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
    let output =
        serde_json::to_string_pretty(value).map_err(|error| StoreError::Io(error.to_string()))?;
    println!("{output}");
    Ok(())
}
