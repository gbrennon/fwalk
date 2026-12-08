pub mod cli;
mod composition_root;

pub use cli::{Cli, CliRunner};
pub use composition_root::CompositionRoot;

pub fn run() {
    CompositionRoot::run();
}
