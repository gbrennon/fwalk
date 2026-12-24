pub mod command_line;
mod composition_root;
mod serialization;

pub use command_line::{CliRunner, CommandLine};
pub use composition_root::CompositionRoot;

pub fn run() {
    CompositionRoot::run();
}
