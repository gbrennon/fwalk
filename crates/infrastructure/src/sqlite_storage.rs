use application::{ApplicationError, ContextRenderer, DocumentInput, StoragePort};
use domain::{DocumentSummary, ProfileSummary, ProjectIdentity, RenderBudget, RenderedContext};
use std::path::Path;

use crate::Store;

pub struct SqliteStorage {
    _private: (),
}

impl SqliteStorage {
    pub fn new() -> Self {
        Self { _private: () }
    }

    fn map_error(error: impl std::fmt::Display) -> ApplicationError {
        ApplicationError::new(error.to_string())
    }

    fn store(database: &str) -> Result<Store, ApplicationError> {
        Store::open(Path::new(database)).map_err(Self::map_error)
    }
}

impl Default for SqliteStorage {
    fn default() -> Self {
        Self::new()
    }
}

impl StoragePort for SqliteStorage {
    fn resolve_default_path(&self) -> Result<String, ApplicationError> {
        Store::resolve_default_path()
            .map(|path| path.to_string_lossy().into_owned())
            .map_err(Self::map_error)
    }

    fn initialize(&self, database: &str) -> Result<(), ApplicationError> {
        Store::initialize(Path::new(database)).map_err(Self::map_error)
    }

    fn add_document(&self, database: &str, input: &DocumentInput) -> Result<(), ApplicationError> {
        Self::store(database)?
            .add_document(
                input.kind().clone(),
                input.slug(),
                input.title(),
                input.body(),
            )
            .map_err(Self::map_error)
    }

    fn list_documents(&self, database: &str) -> Result<Vec<DocumentSummary>, ApplicationError> {
        Self::store(database)?
            .list_documents()
            .map_err(Self::map_error)
    }

    fn show_document(
        &self,
        database: &str,
        slug: &str,
    ) -> Result<(DocumentSummary, String), ApplicationError> {
        Self::store(database)?
            .show_document(slug)
            .map_err(Self::map_error)
    }

    fn update_document(
        &self,
        database: &str,
        slug: &str,
        title: Option<&str>,
        body: Option<&str>,
    ) -> Result<(), ApplicationError> {
        Self::store(database)?
            .update_document(slug, title, body)
            .map_err(Self::map_error)
    }

    fn update_document_enabled(
        &self,
        database: &str,
        slug: &str,
        enabled: bool,
    ) -> Result<(), ApplicationError> {
        Self::store(database)?
            .update_document_enabled(slug, enabled)
            .map_err(Self::map_error)
    }

    fn delete_document(&self, database: &str, slug: &str) -> Result<(), ApplicationError> {
        Self::store(database)?
            .delete_document(slug)
            .map_err(Self::map_error)
    }

    fn create_profile(&self, database: &str, name: &str) -> Result<(), ApplicationError> {
        Self::store(database)?
            .create_profile(name)
            .map_err(Self::map_error)
    }

    fn list_profiles(&self, database: &str) -> Result<Vec<ProfileSummary>, ApplicationError> {
        Self::store(database)?
            .list_profiles()
            .map_err(Self::map_error)
    }

    fn show_profile(&self, database: &str, name: &str) -> Result<ProfileSummary, ApplicationError> {
        Self::store(database)?
            .show_profile(name)
            .map_err(Self::map_error)
    }

    fn add_document_to_profile(
        &self,
        database: &str,
        profile: &str,
        slug: &str,
    ) -> Result<(), ApplicationError> {
        Self::store(database)?
            .add_document_to_profile(profile, slug)
            .map_err(Self::map_error)
    }

    fn remove_document_from_profile(
        &self,
        database: &str,
        profile: &str,
        slug: &str,
    ) -> Result<(), ApplicationError> {
        Self::store(database)?
            .remove_document_from_profile(profile, slug)
            .map_err(Self::map_error)
    }

    fn activate_profile(&self, database: &str, name: &str) -> Result<(), ApplicationError> {
        Self::store(database)?
            .activate_profile(name)
            .map_err(Self::map_error)
    }

    fn render_context(
        &self,
        database: &str,
        profile: Option<&str>,
        budget: RenderBudget,
    ) -> Result<RenderedContext, ApplicationError> {
        Store::open_existing(Path::new(database))
            .render_active_context(profile, budget)
            .map_err(Self::map_error)
    }

    fn render_project_context(
        &self,
        database: &str,
        repository_root: &str,
        budget: RenderBudget,
    ) -> Result<RenderedContext, ApplicationError> {
        Store::open_existing(Path::new(database))
            .render_project_context(Path::new(repository_root), budget)
            .map_err(Self::map_error)
    }

    fn link_project(
        &self,
        database: &str,
        identity: &ProjectIdentity,
        profile: &str,
    ) -> Result<(), ApplicationError> {
        Self::store(database)?
            .link_project(identity, profile)
            .map_err(Self::map_error)
    }

    fn list_project_links(
        &self,
        database: &str,
    ) -> Result<Vec<(String, String, String)>, ApplicationError> {
        Self::store(database)?
            .list_project_links()
            .map(|links| {
                links
                    .into_iter()
                    .map(|(project_key, root, profile)| {
                        (project_key, root.to_string_lossy().into_owned(), profile)
                    })
                    .collect()
            })
            .map_err(Self::map_error)
    }

    fn unlink_project(
        &self,
        database: &str,
        repository_root: &str,
    ) -> Result<(), ApplicationError> {
        Self::store(database)?
            .unlink_project(Path::new(repository_root))
            .map_err(Self::map_error)
    }
}
