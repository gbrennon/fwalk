use domain::{Diagnostic, DocumentKind, RenderBudget};
use infrastructure::{
    HostSessionStartEvent, HostSessionStartResponse, SessionStartContextAdapter, Store,
};
use serde_json::json;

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
    let response = adapter.handle(HostSessionStartEvent::new(
        "test-host",
        Some("/repository".to_string()),
    ));

    assert!(response.continue_signal());
    assert!(
        response
            .system_context()
            .expect("system context")
            .contains("Follow the rules.")
    );
    assert!(response.diagnostics().is_empty());
}

#[test]
fn adapter_fails_open_for_malformed_session_event() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let store = Store::open_existing(&directory.path().join("missing.sqlite3"));
    let adapter = SessionStartContextAdapter::new(store, RenderBudget::default());

    let response = adapter.handle(HostSessionStartEvent::new(" ", None));

    assert!(response.continue_signal());
    assert!(response.system_context().is_none());
    assert_eq!(response.diagnostics()[0].code(), "malformed_session_event");
}

#[test]
fn response_serializes_its_stable_json_contract() {
    let response = HostSessionStartResponse::new(
        true,
        Some("Follow the rules.".to_string()),
        vec![Diagnostic::new("missing", "document is unavailable")],
    );

    let serialized = serde_json::to_value(&response).expect("serialize host response");

    assert_eq!(
        serialized,
        json!({
            "continue_signal": true,
            "system_context": "Follow the rules.",
            "diagnostics": [{
                "code": "missing",
                "message": "document is unavailable",
            }],
        })
    );
}
