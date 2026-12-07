mod application;
mod cli;
mod domain;
mod host;
mod project;
mod proxy;
mod repository;
mod storage;

pub use application::{ContextRenderer, SessionStartContextPort};
pub use domain::{
    Diagnostic, DocumentKind, DocumentSummary, ProfileSummary, RenderBudget, RenderedContext,
    RenderedDocument,
};
pub use host::{HostSessionStartEvent, HostSessionStartResponse, SessionStartContextAdapter};
pub use project::ProjectIdentity;
pub use proxy::{AgentKind, AgentProxy, ProxyError};
pub use repository::GitRepositoryIdentityResolver;
pub use storage::{Store, StoreError};

pub fn run_cli() -> Result<(), StoreError> {
    cli::CliRunner::run()
}
