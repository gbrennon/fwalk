use application::{ApplicationError, ApplicationService};
use infrastructure::{AgentProxy, GitRepositoryIdentityResolver, SqliteStorage};

use crate::CliRunner;

pub struct CompositionRoot;

impl CompositionRoot {
    pub fn run() {
        let result = std::env::current_dir()
            .map_err(ApplicationError::from)
            .map(|repository_cwd| {
                let service = ApplicationService::new(
                    SqliteStorage::new(),
                    GitRepositoryIdentityResolver::new(repository_cwd),
                );
                CliRunner::new(service, AgentProxy).run()
            })
            .and_then(|result| result);
        if let Err(error) = result {
            eprintln!("fwalk: {error}");
            std::process::exit(1);
        }
    }
}
