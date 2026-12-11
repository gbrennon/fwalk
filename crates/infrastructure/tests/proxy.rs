use domain::{DocumentKind, ProjectIdentity, RenderBudget, RenderedContext};
use infrastructure::{AgentProxy, Store};
use std::ffi::OsString;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::process::Command;

struct ProxyTests;

impl ProxyTests {
    fn initialize_repository(root: &Path) {
        fs::create_dir_all(root.join("src")).expect("create repository directory");
        let status = Command::new("git")
            .args(["init", "--quiet"])
            .current_dir(root)
            .status()
            .expect("run git init");
        assert!(status.success());
    }

    fn write_executable(path: &Path, content: &str) {
        fs::write(path, content).expect("write executable");
        fs::set_permissions(path, fs::Permissions::from_mode(0o700)).expect("chmod executable");
    }

    fn run_proxy(
        agent: &Path,
        cwd: &Path,
        args: &[&str],
        context: &RenderedContext,
    ) -> std::process::ExitStatus {
        let proxy = AgentProxy;
        proxy
            .launch(
                agent,
                &args.iter().map(OsString::from).collect::<Vec<_>>(),
                cwd,
                context,
            )
            .expect("proxy launch")
    }
}

#[test]
fn proxy_injects_exact_mapping_and_fails_open() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let home = directory.path().join("home");
    let data_home = directory.path().join("data");
    let output_dir = directory.path().join("output");
    fs::create_dir_all(&home).expect("create home");
    fs::create_dir_all(&output_dir).expect("create output directory");
    unsafe {
        std::env::set_var("HOME", &home);
        std::env::set_var("XDG_DATA_HOME", &data_home);
        std::env::set_var("FAKE_ARGS", output_dir.join("args"));
        std::env::set_var("FAKE_PROMPT", output_dir.join("prompt"));
        std::env::set_var("FAKE_CWD", output_dir.join("cwd"));
    }

    let repository = directory.path().join("mapped-app");
    ProxyTests::initialize_repository(&repository);
    let nested = repository.join("src");
    let database = data_home.join("gbrennon/fwalk.sqlite3");
    Store::initialize(&database).expect("initialize database");
    let store = Store::open(&database).expect("open database");
    store
        .add_document(
            DocumentKind::Instruction,
            "rules",
            "Rules",
            "unique mapped context marker",
        )
        .expect("add document");
    store.create_profile("coding").expect("create profile");
    store
        .add_document_to_profile("coding", "rules")
        .expect("add document to profile");
    store
        .link_project(
            &ProjectIdentity::from_root(repository.canonicalize().expect("canonical root"))
                .expect("identity"),
            "coding",
        )
        .expect("link project");

    let agent = directory.path().join("fake-agent.sh");
    ProxyTests::write_executable(
        &agent,
        "#!/bin/sh\n: > \"$FAKE_ARGS\"\npwd > \"$FAKE_CWD\"\nfor arg in \"$@\"; do printf '%s\\n' \"$arg\" >> \"$FAKE_ARGS\"; done\nprompt=\nwhile [ \"$#\" -gt 0 ]; do\n  if [ \"$1\" = \"--append-system-prompt\" ]; then prompt=\"$2\"; shift 2; else shift; fi\ndone\n: > \"$FAKE_PROMPT\"\nif [ -n \"$prompt\" ]; then cat \"$prompt\" > \"$FAKE_PROMPT\"; fi\nexit 23\n",
    );

    let mapped = store
        .render_project_context(
            &repository.canonicalize().expect("canonical repository"),
            RenderBudget::default(),
        )
        .expect("mapped context");
    let status = ProxyTests::run_proxy(&agent, &nested, &["--model", "local"], &mapped);
    assert_eq!(status.code(), Some(23));
    let expected_cwd = nested.canonicalize().expect("canonical nested cwd");
    assert_eq!(
        fs::read_to_string(output_dir.join("cwd"))
            .expect("fake cwd")
            .trim(),
        expected_cwd.display().to_string()
    );
    let args = fs::read_to_string(output_dir.join("args")).expect("fake args");
    assert!(args.contains("--model"));
    assert!(args.contains("local"));
    assert!(args.contains("--append-system-prompt"));
    let prompt = fs::read_to_string(output_dir.join("prompt")).expect("fake prompt");
    assert!(prompt.contains("unique mapped context marker"));

    store
        .update_document("rules", None, Some(&"x".repeat(128 * 1024 + 1)))
        .expect("make context exceed budget");
    let over_budget = store
        .render_project_context(
            &repository.canonicalize().expect("canonical repository"),
            RenderBudget::default(),
        )
        .expect("over-budget context");
    let over_budget_status = ProxyTests::run_proxy(&agent, &nested, &["--unchanged"], &over_budget);
    assert_eq!(over_budget_status.code(), Some(23));
    assert!(
        !fs::read_to_string(output_dir.join("args"))
            .expect("over-budget args")
            .contains("--append-system-prompt")
    );

    let unlinked_repository = directory.path().join("unlinked-app");
    ProxyTests::initialize_repository(&unlinked_repository);
    let unlinked_context = store
        .render_project_context(
            &unlinked_repository
                .canonicalize()
                .expect("unlinked repository"),
            RenderBudget::default(),
        )
        .expect("unlinked context");
    assert_eq!(
        unlinked_context
            .diagnostics()
            .first()
            .expect("unlinked diagnostic")
            .code(),
        "project_unlinked"
    );
    let unlinked_status = ProxyTests::run_proxy(
        &agent,
        &unlinked_repository,
        &["--unlinked"],
        &unlinked_context,
    );
    assert_eq!(unlinked_status.code(), Some(23));
    assert!(
        !fs::read_to_string(output_dir.join("args"))
            .expect("unlinked args")
            .contains("--append-system-prompt")
    );
}

#[test]
fn proxy_reports_missing_real_executable() {
    let directory = tempfile::tempdir().expect("temporary directory");
    let proxy = AgentProxy;
    let context = RenderedContext::new((None, Vec::new(), String::new(), Vec::new()));
    let error = proxy
        .launch(
            &directory.path().join("missing-agent"),
            &[],
            directory.path(),
            &context,
        )
        .expect_err("missing executable must fail");
    assert!(error.to_string().contains("proxy I/O error"));
}
