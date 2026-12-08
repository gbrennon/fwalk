use crate::ports::{
    CliPort, ContextRenderer, InstallerPort, ProxyPort, RepositoryIdentityPort, StoragePort,
};
use crate::{ApplicationError, DocumentInput, InstallSummary, SessionStartContextPort};
use domain::{DocumentSummary, ProfileSummary, RenderBudget, RenderedContext};
use std::ffi::OsString;
use std::process::ExitStatus;

pub struct ApplicationService {
    storage: Box<dyn StoragePort>,
    installer: Box<dyn InstallerPort>,
    proxy: Box<dyn ProxyPort>,
    repository_identity: Box<dyn RepositoryIdentityPort>,
}

impl ApplicationService {
    pub fn new<S, I, P, R>(storage: S, installer: I, proxy: P, repository_identity: R) -> Self
    where
        S: StoragePort + 'static,
        I: InstallerPort + 'static,
        P: ProxyPort + 'static,
        R: RepositoryIdentityPort + 'static,
    {
        Self {
            storage: Box::new(storage),
            installer: Box::new(installer),
            proxy: Box::new(proxy),
            repository_identity: Box::new(repository_identity),
        }
    }
}

impl CliPort for ApplicationService {
    fn resolve_default_path(&self) -> Result<String, ApplicationError> {
        self.storage.resolve_default_path()
    }

    fn initialize(&self, database: &str) -> Result<(), ApplicationError> {
        self.storage.initialize(database)
    }

    fn initialize_global(&self) -> Result<InstallSummary, ApplicationError> {
        self.installer.initialize_global()
    }

    fn run_proxy(
        &self,
        agent: &str,
        real_executable: &str,
        args: &[OsString],
        cwd: &str,
    ) -> Result<ExitStatus, ApplicationError> {
        self.proxy.run_proxy(agent, real_executable, args, cwd)
    }

    fn add_document(&self, database: &str, input: &DocumentInput) -> Result<(), ApplicationError> {
        self.storage.add_document(
            database,
            input.kind().clone(),
            input.slug(),
            input.title(),
            input.body(),
        )
    }

    fn list_documents(&self, database: &str) -> Result<Vec<DocumentSummary>, ApplicationError> {
        self.storage.list_documents(database)
    }

    fn show_document(
        &self,
        database: &str,
        slug: &str,
    ) -> Result<(DocumentSummary, String), ApplicationError> {
        self.storage.show_document(database, slug)
    }

    fn update_document(
        &self,
        database: &str,
        slug: &str,
        title: Option<&str>,
        body: Option<&str>,
    ) -> Result<(), ApplicationError> {
        self.storage.update_document(database, slug, title, body)
    }

    fn update_document_enabled(
        &self,
        database: &str,
        slug: &str,
        enabled: bool,
    ) -> Result<(), ApplicationError> {
        self.storage
            .update_document_enabled(database, slug, enabled)
    }

    fn delete_document(&self, database: &str, slug: &str) -> Result<(), ApplicationError> {
        self.storage.delete_document(database, slug)
    }

    fn create_profile(&self, database: &str, name: &str) -> Result<(), ApplicationError> {
        self.storage.create_profile(database, name)
    }

    fn list_profiles(&self, database: &str) -> Result<Vec<ProfileSummary>, ApplicationError> {
        self.storage.list_profiles(database)
    }

    fn show_profile(&self, database: &str, name: &str) -> Result<ProfileSummary, ApplicationError> {
        self.storage.show_profile(database, name)
    }

    fn add_document_to_profile(
        &self,
        database: &str,
        profile: &str,
        slug: &str,
    ) -> Result<(), ApplicationError> {
        self.storage
            .add_document_to_profile(database, profile, slug)
    }

    fn remove_document_from_profile(
        &self,
        database: &str,
        profile: &str,
        slug: &str,
    ) -> Result<(), ApplicationError> {
        self.storage
            .remove_document_from_profile(database, profile, slug)
    }

    fn activate_profile(&self, database: &str, name: &str) -> Result<(), ApplicationError> {
        self.storage.activate_profile(database, name)
    }

    fn render_context(
        &self,
        database: &str,
        profile: Option<&str>,
        budget: RenderBudget,
    ) -> Result<RenderedContext, ApplicationError> {
        self.storage.render_context(database, profile, budget)
    }

    fn link_project(&self, database: &str, profile: &str) -> Result<String, ApplicationError> {
        let identity = self.repository_identity.current(None)?;
        self.storage.link_project(database, &identity, profile)?;
        Ok(identity.project_key().to_string())
    }

    fn list_project_links(
        &self,
        database: &str,
    ) -> Result<Vec<(String, String, String)>, ApplicationError> {
        self.storage.list_project_links(database)
    }

    fn unlink_project(&self, database: &str) -> Result<String, ApplicationError> {
        let identity = self.repository_identity.current(None)?;
        self.storage
            .unlink_project(database, &identity.repository_root().to_string_lossy())?;
        Ok(identity.project_key().to_string())
    }
}

impl ContextRenderer for ApplicationService {
    fn render_active_context(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
    ) -> Result<RenderedContext, ApplicationError> {
        let database = self.storage.resolve_default_path()?;
        self.storage.render_context(&database, profile, budget)
    }

    fn render_active_context_with_cwd(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
        _cwd: Option<&str>,
    ) -> Result<RenderedContext, ApplicationError> {
        self.render_active_context(profile, budget)
    }
}

impl SessionStartContextPort for ApplicationService {
    fn render_for_session_start(
        &self,
        profile: Option<&str>,
        budget: RenderBudget,
        cwd: Option<&str>,
    ) -> Result<RenderedContext, ApplicationError> {
        self.render_active_context_with_cwd(profile, budget, cwd)
    }
}
