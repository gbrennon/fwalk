use super::{ContextCommand, DocumentCommand, ProfileCommand};
use clap::Subcommand;
use std::ffi::OsString;
use std::path::PathBuf;

#[derive(Subcommand)]
pub enum Command {
    Init {
        #[arg(short = 'g', long)]
        global: bool,
    },
    Document {
        #[command(subcommand)]
        command: DocumentCommand,
    },
    Link {
        profile: String,
    },
    Links,
    Unlink,
    Profile {
        #[command(subcommand)]
        command: ProfileCommand,
    },
    Context {
        #[command(subcommand)]
        command: ContextCommand,
    },
    Exec {
        #[arg(long)]
        profile: Option<String>,
        #[arg(last = true)]
        args: Vec<OsString>,
    },
    Verify {
        #[arg(long)]
        json: bool,
    },
    #[command(hide = true)]
    Proxy {
        #[arg(long, value_parser = ["pi", "omp"])]
        agent: String,
        #[arg(long)]
        real_executable: PathBuf,
        #[arg(last = true)]
        args: Vec<OsString>,
    },
}
