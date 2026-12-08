use application::{ApplicationError, ApplicationService};
use infrastructure::{AgentProxy, GitRepositoryIdentityResolver, GlobalInstaller, SqliteStorage};

use crate::CliRunner;

pub struct CompositionRoot;

impl CompositionRoot {
    pub fn run() {
        let result = std::env::current_dir()
            .map_err(ApplicationError::from)
            .and_then(|repository_cwd| {
                let service = ApplicationService::new(
                    SqliteStorage::new(),
                    GlobalInstaller::new(),
                    AgentProxy,
                    GitRepositoryIdentityResolver::new(repository_cwd),
                );
                CliRunner::run(service)
            });
        if let Err(error) = result {
            eprintln!("fwalk: {error}");
            std::process::exit(1);
        }
    }
}
