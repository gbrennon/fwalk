use application::ContextRenderer;
use domain::{DocumentKind, DocumentSummary, ProfileSummary, RenderBudget};
use infrastructure::Store;
use tempfile::TempDir;

fn initialized_store() -> (TempDir, Store) {
    let directory = tempfile::tempdir().expect("temporary directory");
    let database_path = directory.path().join("fwalk.sqlite3");
    Store::initialize(&database_path).expect("initialize database");
    let store = Store::open(&database_path).expect("open database");
    (directory, store)
}

#[test]
fn renders_only_active_profile_documents_in_profile_order() {
    let (_directory, store) = initialized_store();

    store
        .add_document(
            DocumentKind::Plan,
            "release-plan",
            "Release plan",
            "Ship the release.",
        )
        .expect("add plan");
    store
        .add_document(
            DocumentKind::Instruction,
            "agent-rules",
            "Agent rules",
            "Use the global store.",
        )
        .expect("add instructions");
    store
        .add_document(
            DocumentKind::Spec,
            "product-spec",
            "Product spec",
            "The product is local-first.",
        )
        .expect("add spec");
    store
        .add_document(
            DocumentKind::Spec,
            "unselected",
            "Unselected",
            "Do not render me.",
        )
        .expect("add unselected document");

    store.create_profile("coding").expect("create profile");
    store
        .add_document_to_profile("coding", "product-spec")
        .expect("add spec to profile");
    store
        .add_document_to_profile("coding", "agent-rules")
        .expect("add instructions to profile");
    store
        .add_document_to_profile("coding", "release-plan")
        .expect("add plan to profile");
    store.activate_profile("coding").expect("activate profile");

    let rendered = store
        .render_active_context(None, RenderBudget::default())
        .expect("render active context");

    assert_eq!(
        rendered
            .documents()
            .iter()
            .map(|document| document.slug())
            .collect::<Vec<_>>(),
        ["product-spec", "agent-rules", "release-plan"]
    );
    assert!(!rendered.text().contains("unselected"));
    assert!(rendered.text().contains("kind=spec"));
    assert!(rendered.text().contains("title=Product spec"));
    assert!(rendered.text().contains("The product is local-first."));
}

#[test]
fn over_budget_returns_no_partial_context() {
    let (_directory, store) = initialized_store();
    store
        .add_document(DocumentKind::Instruction, "large", "Large", "0123456789")
        .expect("add document");
    store.create_profile("coding").expect("create profile");
    store
        .add_document_to_profile("coding", "large")
        .expect("add document to profile");
    store.activate_profile("coding").expect("activate profile");

    let rendered = store
        .render_active_context(Some("coding"), RenderBudget::bytes(5))
        .expect("render should return structured diagnostic");

    assert!(rendered.text().is_empty());
    assert!(rendered.documents().is_empty());
    assert!(
        rendered
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.code() == "context_over_budget")
    );
}

#[test]
fn missing_database_fails_open_with_diagnostic() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let store = Store::open_existing(&directory.path().join("missing.sqlite3"));

    let rendered = store
        .render_active_context(None, RenderBudget::default())
        .expect("missing database is non-fatal");

    assert!(rendered.text().is_empty());
    assert!(rendered.documents().is_empty());
    assert!(
        rendered
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.code() == "database_missing")
    );
}

#[test]
fn summary_accessors_expose_public_metadata() {
    let document = DocumentSummary::new((
        7,
        "rules".to_string(),
        "Rules".to_string(),
        DocumentKind::Instruction,
        true,
        11,
        12,
    ));
    assert_eq!(document.id(), 7);
    assert_eq!(document.slug(), "rules");
    assert_eq!(document.details().0, "Rules");
    assert_eq!(document.details().1, &DocumentKind::Instruction);
    assert!(document.details().2);
    assert_eq!(document.details().3, 11);
    assert_eq!(document.details().4, 12);

    let profile = ProfileSummary::new((3, "coding".to_string(), vec!["rules".to_string()], 21, 22));
    assert_eq!(profile.id(), 3);
    assert_eq!(profile.name(), "coding");
    assert_eq!(profile.document_slugs(), ["rules"]);
    assert_eq!(profile.timestamps(), (21, 22));
}
