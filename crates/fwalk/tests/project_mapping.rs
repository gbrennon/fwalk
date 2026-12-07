use fwalk::{DocumentKind, ProjectIdentity, Store, StoreError};
use std::path::PathBuf;
struct ProjectMappingTests;

#[test]
fn project_identity_uses_root_basename() {
    let identity =
        ProjectIdentity::from_root(PathBuf::from("/work/my-app")).expect("project identity");

    assert_eq!(identity.project_key(), "my-app");
    assert_eq!(identity.repository_root(), PathBuf::from("/work/my-app"));
}

#[test]
fn project_identity_uses_basename_with_trailing_separator() {
    let identity =
        ProjectIdentity::from_root(PathBuf::from("/work/my-app/")).expect("project identity");

    assert_eq!(identity.project_key(), "my-app");
}

#[test]
fn project_identity_rejects_empty_root() {
    let error = ProjectIdentity::from_root(PathBuf::new()).expect_err("empty root must fail");

    assert!(matches!(error, StoreError::InvalidInput(_)));
}

#[test]
fn project_identity_rejects_root_without_basename() {
    let error = ProjectIdentity::from_root(PathBuf::from("/")).expect_err("root must fail");

    assert!(matches!(error, StoreError::InvalidInput(_)));
}

#[test]
fn linking_same_profile_is_idempotent_and_other_profile_conflicts() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let database_path = directory.path().join("fwalk.sqlite3");
    Store::initialize(&database_path).expect("initialize database");
    let store = Store::open(&database_path).expect("open database");
    store
        .add_document(DocumentKind::Instruction, "rules", "Rules", "Follow rules.")
        .expect("add document");
    store.create_profile("coding").expect("create profile");
    store.create_profile("review").expect("create profile");
    let identity =
        ProjectIdentity::from_root(PathBuf::from("/work/my-app")).expect("project identity");

    store.link_project(&identity, "coding").expect("first link");
    store
        .link_project(&identity, "coding")
        .expect("same link is idempotent");
    let conflict = store
        .link_project(&identity, "review")
        .expect_err("different profile must conflict");

    assert!(matches!(conflict, StoreError::Conflict(_)));
    assert_eq!(
        store
            .profile_for_project(identity.repository_root())
            .expect("lookup profile"),
        Some("coding".to_string())
    );
}

#[test]
fn unlink_removes_exact_project_mapping() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let database_path = directory.path().join("fwalk.sqlite3");
    Store::initialize(&database_path).expect("initialize database");
    let store = Store::open(&database_path).expect("open database");
    store.create_profile("coding").expect("create profile");
    let identity =
        ProjectIdentity::from_root(PathBuf::from("/work/my-app")).expect("project identity");
    store
        .link_project(&identity, "coding")
        .expect("link project");

    store
        .unlink_project(identity.repository_root())
        .expect("unlink project");

    assert_eq!(
        store
            .profile_for_project(identity.repository_root())
            .expect("lookup profile"),
        None
    );
}

#[test]
fn project_render_ignores_global_active_profile() {
    let _suite = ProjectMappingTests;
    let directory = tempfile::tempdir().expect("temporary directory");
    let database_path = directory.path().join("fwalk.sqlite3");
    Store::initialize(&database_path).expect("initialize database");
    let store = Store::open(&database_path).expect("open database");
    store
        .add_document(
            DocumentKind::Instruction,
            "project-rules",
            "Project rules",
            "project marker",
        )
        .expect("add project document");
    store
        .add_document(
            DocumentKind::Instruction,
            "global-rules",
            "Global rules",
            "global marker",
        )
        .expect("add global document");
    store
        .create_profile("project")
        .expect("create project profile");
    store
        .create_profile("global")
        .expect("create global profile");
    store
        .add_document_to_profile("project", "project-rules")
        .expect("add project document to profile");
    store
        .add_document_to_profile("global", "global-rules")
        .expect("add global document to profile");
    store
        .activate_profile("global")
        .expect("activate global profile");
    let identity =
        ProjectIdentity::from_root(PathBuf::from("/work/my-app")).expect("project identity");
    store
        .link_project(&identity, "project")
        .expect("link project");

    let context = store
        .render_project_context(identity.repository_root(), fwalk::RenderBudget::default())
        .expect("render project context");

    assert_eq!(
        context
            .documents()
            .iter()
            .map(|document| document.slug())
            .collect::<Vec<_>>(),
        vec!["project-rules"]
    );
    assert!(context.text().contains("project marker"));
    assert!(!context.text().contains("global marker"));
}
