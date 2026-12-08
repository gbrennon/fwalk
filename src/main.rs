use application::{ApplicationError, ApplicationService};
use infrastructure::{AgentProxy, GitRepositoryIdentityResolver, GlobalInstaller, SqliteStorage};
use presentation::CliRunner;

fn main() {
    if let Err(error) = run() {
        eprintln!("fwalk: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), ApplicationError> {
    let repository_cwd = std::env::current_dir()?;
    let service = ApplicationService::new(
        SqliteStorage::new(),
        GlobalInstaller::new(),
        AgentProxy,
        GitRepositoryIdentityResolver::new(repository_cwd),
    );
    CliRunner::run(service)
}
