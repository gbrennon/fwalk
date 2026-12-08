use application::ContextRenderer;
use domain::RenderBudget;
use infrastructure::Store;
use rusqlite::Connection;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

#[test]
fn incompatible_schema_fails_open_without_partial_context() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let database_path = directory.path().join("invalid.sqlite3");
    let connection = Connection::open(&database_path).expect("create fixture");
    connection
        .execute("CREATE TABLE schema_version(version INTEGER NOT NULL)", [])
        .expect("create schema version");
    connection
        .execute("INSERT INTO schema_version(version) VALUES (99)", [])
        .expect("insert incompatible version");

    let store = Store::open_existing(&database_path);
    let rendered = store
        .render_active_context(None, RenderBudget::default())
        .expect("incompatible schema is non-fatal");

    assert!(rendered.text().is_empty());
    assert!(rendered.documents().is_empty());
    assert_eq!(rendered.diagnostics()[0].code(), "schema_incompatible");
}

#[test]
fn locked_database_fails_open_as_database_unavailable() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let database_path = directory.path().join("locked.sqlite3");
    Store::initialize(&database_path).expect("initialize database");
    let (sender, receiver) = mpsc::channel();
    let lock_path = database_path.clone();
    let lock_thread = thread::spawn(move || {
        let connection = Connection::open(lock_path).expect("open lock connection");
        connection
            .execute_batch("BEGIN EXCLUSIVE")
            .expect("acquire exclusive lock");
        sender.send(()).expect("signal lock");
        thread::sleep(Duration::from_secs(6));
        connection
            .execute_batch("ROLLBACK")
            .expect("release exclusive lock");
    });
    receiver.recv().expect("receive lock signal");

    let rendered = Store::open_existing(&database_path)
        .render_active_context(None, RenderBudget::default())
        .expect("locked database is non-fatal");

    lock_thread.join().expect("join lock thread");
    assert!(rendered.text().is_empty());
    assert!(rendered.documents().is_empty());
    assert_eq!(rendered.diagnostics()[0].code(), "database_unavailable");
}
