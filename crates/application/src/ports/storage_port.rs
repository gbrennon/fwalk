use crate::ApplicationError;
use domain::{
    DocumentKind, DocumentSummary, ProfileSummary, ProjectIdentity, RenderBudget, RenderedContext,
};

pub trait StoragePort {
    fn resolve_default_path(&self) -> Result<String, ApplicationError>;

    fn initialize(&self, database: &str) -> Result<(), ApplicationError>;

    fn add_document(
        &self,
        database: &str,
        kind: DocumentKind,
        slug: &str,
        title: &str,
        body: &str,
    ) -> Result<(), ApplicationError>;

    fn list_documents(&self, database: &str) -> Result<Vec<DocumentSummary>, ApplicationError>;

    fn show_document(
        &self,
        database: &str,
        slug: &str,
    ) -> Result<(DocumentSummary, String), ApplicationError>;

    fn update_document(
        &self,
        database: &str,
        slug: &str,
        title: Option<&str>,
        body: Option<&str>,
    ) -> Result<(), ApplicationError>;

    fn update_document_enabled(
        &self,
        database: &str,
        slug: &str,
        enabled: bool,
    ) -> Result<(), ApplicationError>;

    fn delete_document(&self, database: &str, slug: &str) -> Result<(), ApplicationError>;

    fn create_profile(&self, database: &str, name: &str) -> Result<(), ApplicationError>;

    fn list_profiles(&self, database: &str) -> Result<Vec<ProfileSummary>, ApplicationError>;

    fn show_profile(&self, database: &str, name: &str) -> Result<ProfileSummary, ApplicationError>;

    fn add_document_to_profile(
        &self,
        database: &str,
        profile: &str,
        slug: &str,
    ) -> Result<(), ApplicationError>;

    fn remove_document_from_profile(
        &self,
        database: &str,
        profile: &str,
        slug: &str,
    ) -> Result<(), ApplicationError>;

    fn activate_profile(&self, database: &str, name: &str) -> Result<(), ApplicationError>;

    fn render_context(
        &self,
        database: &str,
        profile: Option<&str>,
        budget: RenderBudget,
    ) -> Result<RenderedContext, ApplicationError>;

    fn render_project_context(
        &self,
        database: &str,
        repository_root: &str,
        budget: RenderBudget,
    ) -> Result<RenderedContext, ApplicationError>;

    fn link_project(
        &self,
        database: &str,
        identity: &ProjectIdentity,
        profile: &str,
    ) -> Result<(), ApplicationError>;

    fn list_project_links(
        &self,
        database: &str,
    ) -> Result<Vec<(String, String, String)>, ApplicationError>;

    fn unlink_project(&self, database: &str, repository_root: &str)
    -> Result<(), ApplicationError>;
}
