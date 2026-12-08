pub use application::{
    ApplicationError, ApplicationService, CliPort, ContextRenderer, InstallSummary, InstallerPort,
    ProxyPort, RepositoryIdentityPort, SessionStartContextPort, StoragePort,
};
pub use domain::{
    Diagnostic, DocumentKind, DocumentSummary, ProfileSummary, ProjectIdentity,
    ProjectIdentityError, RenderBudget, RenderedContext, RenderedDocument,
};
pub use infrastructure::{
    AgentKind, AgentProxy, GitRepositoryIdentityResolver, GlobalInstaller, HostSessionStartEvent,
    HostSessionStartResponse, InstallError, InstallReport, ProxyError, SessionStartContextAdapter,
    SqliteStorage, Store, StoreError,
};
pub use presentation::{Cli, CliRunner};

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
