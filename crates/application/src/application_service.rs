use crate::ports::{ContextRenderer, RepositoryIdentityPort, StoragePort};
use crate::{ApplicationError, DocumentInput, SessionStartContextPort};
use domain::{DocumentSummary, ProfileSummary, RenderBudget, RenderedContext};

pub struct ApplicationService {
    storage: Box<dyn StoragePort>,
    repository_identity: Box<dyn RepositoryIdentityPort>,
}

impl ApplicationService {
    pub fn new<S, R>(storage: S, repository_identity: R) -> Self
    where
        S: StoragePort + 'static,
        R: RepositoryIdentityPort + 'static,
    {
        Self {
            storage: Box::new(storage),
            repository_identity: Box::new(repository_identity),
        }
    }

    pub fn resolve_default_path(&self) -> Result<String, ApplicationError> {
        self.storage.resolve_default_path()
    }

    pub fn initialize(&self, database: &str) -> Result<(), ApplicationError> {
        self.storage.initialize(database)
    }

    pub fn add_document(
        &self,
        database: &str,
        input: &DocumentInput,
    ) -> Result<(), ApplicationError> {
        self.storage.add_document(database, input)
    }

    pub fn list_documents(&self, database: &str) -> Result<Vec<DocumentSummary>, ApplicationError> {
        self.storage.list_documents(database)
    }

    pub fn show_document(
        &self,
        database: &str,
        slug: &str,
    ) -> Result<(DocumentSummary, String), ApplicationError> {
        self.storage.show_document(database, slug)
    }

    pub fn update_document(
        &self,
        database: &str,
        slug: &str,
        title: Option<&str>,
        body: Option<&str>,
    ) -> Result<(), ApplicationError> {
        self.storage.update_document(database, slug, title, body)
    }

    pub fn update_document_enabled(
        &self,
        database: &str,
        slug: &str,
        enabled: bool,
    ) -> Result<(), ApplicationError> {
        self.storage
            .update_document_enabled(database, slug, enabled)
    }

    pub fn delete_document(&self, database: &str, slug: &str) -> Result<(), ApplicationError> {
        self.storage.delete_document(database, slug)
    }

    pub fn create_profile(&self, database: &str, name: &str) -> Result<(), ApplicationError> {
        self.storage.create_profile(database, name)
    }

    pub fn list_profiles(&self, database: &str) -> Result<Vec<ProfileSummary>, ApplicationError> {
        self.storage.list_profiles(database)
    }

    pub fn show_profile(
        &self,
        database: &str,
        name: &str,
    ) -> Result<ProfileSummary, ApplicationError> {
        self.storage.show_profile(database, name)
    }

    pub fn add_document_to_profile(
        &self,
        database: &str,
        profile: &str,
        slug: &str,
    ) -> Result<(), ApplicationError> {
        self.storage
            .add_document_to_profile(database, profile, slug)
    }

    pub fn remove_document_from_profile(
        &self,
        database: &str,
        profile: &str,
        slug: &str,
    ) -> Result<(), ApplicationError> {
        self.storage
            .remove_document_from_profile(database, profile, slug)
    }

    pub fn activate_profile(&self, database: &str, name: &str) -> Result<(), ApplicationError> {
        self.storage.activate_profile(database, name)
    }

    pub fn render_context(
        &self,
        database: &str,
        profile: Option<&str>,
        budget: RenderBudget,
    ) -> Result<RenderedContext, ApplicationError> {
        self.storage.render_context(database, profile, budget)
    }

    pub fn render_agent_context(
        &self,
        database: &str,
        profile: Option<&str>,
        budget: RenderBudget,
        cwd: &str,
    ) -> Result<RenderedContext, ApplicationError> {
        if let Some(profile) = profile {
            return self.storage.render_context(database, Some(profile), budget);
        }

        let identity = self.repository_identity.current(Some(cwd))?;
        let repository_root = identity.repository_root().to_string_lossy().into_owned();
        self.storage
            .render_project_context(database, &repository_root, budget)
    }

    pub fn link_project(&self, database: &str, profile: &str) -> Result<String, ApplicationError> {
        let identity = self.repository_identity.current(None)?;
        self.storage.link_project(database, &identity, profile)?;
        Ok(identity.project_key().to_string())
    }

    pub fn list_project_links(
        &self,
        database: &str,
    ) -> Result<Vec<(String, String, String)>, ApplicationError> {
        self.storage.list_project_links(database)
    }

    pub fn unlink_project(&self, database: &str) -> Result<String, ApplicationError> {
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
        cwd: Option<&str>,
    ) -> Result<RenderedContext, ApplicationError> {
        let Some(cwd) = cwd else {
            return self.render_active_context(profile, budget);
        };
        let database = self.storage.resolve_default_path()?;
        self.render_agent_context(&database, profile, budget, cwd)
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
