pub mod cli;
mod composition_root;

pub use cli::{Cli, CliRunner};
pub use command_line::{CliRunner, CommandLine};
pub use composition_root::CompositionRoot;

pub fn run() {
    CompositionRoot::run();
}
