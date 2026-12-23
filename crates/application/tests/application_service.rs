use application::{
    ApplicationError, ApplicationService, DocumentInput, RepositoryIdentityPort, StoragePort,
};
use domain::{
    DocumentKind, DocumentSummary, ProfileSummary, ProjectIdentity, RenderBudget, RenderedContext,
};
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

#[test]
fn add_document_uses_application_storage_port() {
    let called = Rc::new(Cell::new(false));
    let fixture = RecordingFixture {
        called: Some(Rc::clone(&called)),
        ..RecordingFixture::default()
    };
    let service = ApplicationService::new(fixture, RecordingFixture::default());

    service
        .add_document(
            "database",
            &DocumentInput::new(
                DocumentKind::Instruction,
                "rules".to_string(),
                "Rules".to_string(),
                "Follow the rules.".to_string(),
            ),
        )
        .expect("application service should add a document");

    assert!(called.get());
}

#[test]
fn render_agent_context_with_cwd_uses_project_mapping() {
    let project_called = Rc::new(Cell::new(false));
    let expected = RenderedContext::new((
        Some("project".to_string()),
        Vec::new(),
        "project context".to_string(),
        Vec::new(),
    ));
    let storage = RecordingFixture {
        project_called: Some(Rc::clone(&project_called)),
        project_context: Some(expected),
        ..RecordingFixture::default()
    };
    let identity = IdentityFixture {
        identity: ProjectIdentity::from_root(PathBuf::from("/tmp/project"))
            .expect("project identity"),
    };
    let service = ApplicationService::new(storage, identity);

    let rendered = service
        .render_agent_context(
            "database",
            None,
            RenderBudget::default(),
            "/tmp/project/src",
        )
        .expect("project context");

    assert_eq!(rendered.profile(), Some("project"));
    assert!(project_called.get());
}

struct IdentityFixture {
    identity: ProjectIdentity,
}

impl RepositoryIdentityPort for IdentityFixture {
    fn current(&self, _: Option<&str>) -> Result<ProjectIdentity, ApplicationError> {
        Ok(self.identity.clone())
    }
}

#[derive(Default)]
struct RecordingFixture {
    called: Option<Rc<Cell<bool>>>,
    project_called: Option<Rc<Cell<bool>>>,
    project_context: Option<RenderedContext>,
}

impl StoragePort for RecordingFixture {
    fn resolve_default_path(&self) -> Result<String, ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn initialize(&self, _: &str) -> Result<(), ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn add_document(&self, _: &str, _: &DocumentInput) -> Result<(), ApplicationError> {
        self.called
            .as_ref()
            .expect("storage fixture flag")
            .set(true);
        Ok(())
    }

    fn list_documents(&self, _: &str) -> Result<Vec<DocumentSummary>, ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn show_document(
        &self,
        _: &str,
        _: &str,
    ) -> Result<(DocumentSummary, String), ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn update_document(
        &self,
        _: &str,
        _: &str,
        _: Option<&str>,
        _: Option<&str>,
    ) -> Result<(), ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn update_document_enabled(&self, _: &str, _: &str, _: bool) -> Result<(), ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn delete_document(&self, _: &str, _: &str) -> Result<(), ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn create_profile(&self, _: &str, _: &str) -> Result<(), ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn list_profiles(&self, _: &str) -> Result<Vec<ProfileSummary>, ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn show_profile(&self, _: &str, _: &str) -> Result<ProfileSummary, ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn add_document_to_profile(&self, _: &str, _: &str, _: &str) -> Result<(), ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn remove_document_from_profile(
        &self,
        _: &str,
        _: &str,
        _: &str,
    ) -> Result<(), ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn activate_profile(&self, _: &str, _: &str) -> Result<(), ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn render_context(
        &self,
        _: &str,
        _: Option<&str>,
        _: RenderBudget,
    ) -> Result<RenderedContext, ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn render_project_context(
        &self,
        _: &str,
        _: &str,
        _: RenderBudget,
    ) -> Result<RenderedContext, ApplicationError> {
        self.project_called
            .as_ref()
            .expect("project storage flag")
            .set(true);
        Ok(self
            .project_context
            .clone()
            .expect("project context fixture"))
    }

    fn link_project(&self, _: &str, _: &ProjectIdentity, _: &str) -> Result<(), ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn list_project_links(
        &self,
        _: &str,
    ) -> Result<Vec<(String, String, String)>, ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn unlink_project(&self, _: &str, _: &str) -> Result<(), ApplicationError> {
        Err(ApplicationError::new("unused"))
    }
}

impl RepositoryIdentityPort for RecordingFixture {
    fn current(&self, _: Option<&str>) -> Result<ProjectIdentity, ApplicationError> {
        Err(ApplicationError::new("unused"))
    }
}
