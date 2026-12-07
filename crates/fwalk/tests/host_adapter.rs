use fwalk::{DocumentKind, HostSessionStartEvent, RenderBudget, SessionStartContextAdapter, Store};

#[test]
fn adapter_returns_context_for_valid_session_start_event() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let database_path = directory.path().join("fwalk.sqlite3");
    Store::initialize(&database_path).expect("initialize database");
    let store = Store::open(&database_path).expect("open database");
    store
        .add_document(
            DocumentKind::Instruction,
            "rules",
            "Rules",
            "Follow the rules.",
        )
        .expect("add document");
    store.create_profile("coding").expect("create profile");
    store
        .add_document_to_profile("coding", "rules")
        .expect("add document to profile");
    store.activate_profile("coding").expect("activate profile");

    let adapter = SessionStartContextAdapter::new(store, RenderBudget::default());
    let response = adapter.handle(HostSessionStartEvent {
        host: "test-host".to_string(),
        cwd: Some("/repository".to_string()),
    });

    assert!(response.continue_signal);
    assert!(
        response
            .system_context
            .expect("system context")
            .contains("Follow the rules.")
    );
    assert!(response.diagnostics.is_empty());
}

#[test]
fn adapter_fails_open_for_malformed_session_event() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let store = Store::open_existing(&directory.path().join("missing.sqlite3"));
    let adapter = SessionStartContextAdapter::new(store, RenderBudget::default());

    let response = adapter.handle(HostSessionStartEvent {
        host: " ".to_string(),
        cwd: None,
    });

    assert!(response.continue_signal);
    assert!(response.system_context.is_none());
    assert_eq!(response.diagnostics[0].code(), "malformed_session_event");
}
