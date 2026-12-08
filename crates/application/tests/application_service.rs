use application::{
    ApplicationError, ApplicationService, CliPort, DocumentInput, InstallSummary, InstallerPort,
    ProxyPort, RepositoryIdentityPort, StoragePort,
};
use domain::{
    DocumentKind, DocumentSummary, ProfileSummary, ProjectIdentity, RenderBudget, RenderedContext,
};
use std::cell::Cell;
use std::ffi::OsString;
use std::process::ExitStatus;
use std::rc::Rc;

#[test]
fn add_document_uses_application_storage_port() {
    let called = Rc::new(Cell::new(false));
    let fixture = RecordingFixture {
        called: Some(Rc::clone(&called)),
    };
    let service = ApplicationService::new(
        fixture,
        RecordingFixture::default(),
        RecordingFixture::default(),
        RecordingFixture::default(),
    );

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

#[derive(Default)]
struct RecordingFixture {
    called: Option<Rc<Cell<bool>>>,
}

impl StoragePort for RecordingFixture {
    fn resolve_default_path(&self) -> Result<String, ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn initialize(&self, _: &str) -> Result<(), ApplicationError> {
        Err(ApplicationError::new("unused"))
    }

    fn add_document(
        &self,
        _: &str,
        _: DocumentKind,
        _: &str,
        _: &str,
        _: &str,
    ) -> Result<(), ApplicationError> {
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
        Err(ApplicationError::new("unused"))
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

impl InstallerPort for RecordingFixture {
    fn initialize_global(&self) -> Result<InstallSummary, ApplicationError> {
        Err(ApplicationError::new("unused"))
    }
}

impl ProxyPort for RecordingFixture {
    fn run_proxy(
        &self,
        _: &str,
        _: &str,
        _: &[OsString],
        _: &str,
    ) -> Result<ExitStatus, ApplicationError> {
        Err(ApplicationError::new("unused"))
    }
}

impl RepositoryIdentityPort for RecordingFixture {
    fn current(&self, _: Option<&str>) -> Result<ProjectIdentity, ApplicationError> {
        Err(ApplicationError::new("unused"))
    }
}
