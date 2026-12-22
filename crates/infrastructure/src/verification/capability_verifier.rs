use super::fixture::{
    EXPECTED_EXIT_CODE, EXPECTED_INPUT, EXPECTED_STDERR, EXPECTED_STDOUT, Fixture,
};
use super::snapshot::{changed_paths, snapshot};
use serde_json::{Map, Value, json};

pub fn run() -> Value {
    match execute() {
        Ok(report) => report,
        Err(error) => failure_report(error),
    }
}

fn execute() -> Result<Value, String> {
    let fixture = Fixture::create()?;
    let expected = fixture.expected_context()?;
    let before = snapshot(&fixture.repository)?;
    let first = fixture.run_proxy("verify-one", Some("project"))?;
    let second = fixture.run_proxy("verify-two", None)?;
    let changed = changed_paths(&before, &snapshot(&fixture.repository)?);
    let slugs = expected
        .documents()
        .iter()
        .map(|document| document.slug().to_string())
        .collect::<Vec<_>>();
    let checks = checks(&expected, &slugs, &first, &second, &changed);
    let status = if checks.values().all(|value| value == &Value::Bool(true)) {
        "passed"
    } else {
        "failed"
    };
    Ok(json!({
        "schema_version": 1,
        "status": status,
        "host_protocol": "fake_process_proxy",
        "real_host_injection_proven": false,
        "checks": checks,
        "events": event_json(&first.events),
        "selection": {
            "profile": expected.profile(),
            "slugs": slugs,
            "payload": expected.text(),
        },
        "streams": {
            "stdin_received": first.stdin,
            "stdout": first.stdout,
            "stderr": first.stderr,
        },
        "child_exit": { "code": first.status, "signal": Value::Null },
        "repository": { "changed_paths": changed },
        "diagnostics": expected.diagnostics().iter().map(|diagnostic| json!({
            "code": diagnostic.code(),
            "message": diagnostic.message(),
        })).collect::<Vec<_>>(),
    }))
}

fn checks(
    expected: &domain::RenderedContext,
    slugs: &[String],
    first: &super::proxy_run::ProxyRun,
    second: &super::proxy_run::ProxyRun,
    changed: &[String],
) -> Map<String, Value> {
    let mut checks = Map::new();
    checks.insert(
        "deterministic_artifact_selection".to_string(),
        json!(
            slugs == ["instructions", "spec", "plan"]
                && first.prompt == expected.text()
                && second.prompt == expected.text()
                && first.prompt == second.prompt
                && !first.prompt.contains("disabled marker")
                && !first.prompt.contains("global marker")
        ),
    );
    checks.insert(
        "injection_before_first_tool_event".to_string(),
        json!(context_precedes_tool(&first.events) && context_precedes_tool(&second.events)),
    );
    checks.insert(
        "prompt_file_removed".to_string(),
        json!(prompt_removed(first) && prompt_removed(second)),
    );
    checks.insert(
        "repository_unchanged".to_string(),
        json!(changed.is_empty()),
    );
    checks.insert(
        "streams_preserved".to_string(),
        json!(streams_preserved(first, second)),
    );
    checks.insert(
        "exit_status_preserved".to_string(),
        json!(
            first.status == Some(EXPECTED_EXIT_CODE) && second.status == Some(EXPECTED_EXIT_CODE)
        ),
    );
    checks
}

fn context_precedes_tool(events: &[String]) -> bool {
    let context = events.iter().position(|event| event == "context_received");
    let tool = events
        .iter()
        .position(|event| event == "first_repository_tool");
    matches!((context, tool), (Some(context), Some(tool)) if context < tool)
}

fn prompt_removed(run: &super::proxy_run::ProxyRun) -> bool {
    run.prompt_path.as_ref().is_some_and(|path| !path.exists())
}

fn streams_preserved(
    first: &super::proxy_run::ProxyRun,
    second: &super::proxy_run::ProxyRun,
) -> bool {
    [first, second].into_iter().all(|run| {
        run.stdin == EXPECTED_INPUT
            && run.stdout == EXPECTED_STDOUT
            && run.stderr == EXPECTED_STDERR
    })
}

fn event_json(events: &[String]) -> Vec<Value> {
    events
        .iter()
        .enumerate()
        .map(|(sequence, kind)| json!({ "sequence": sequence, "kind": kind }))
        .collect()
}

fn failure_report(error: String) -> Value {
    json!({
        "schema_version": 1,
        "status": "failed",
        "host_protocol": "fake_process_proxy",
        "real_host_injection_proven": false,
        "checks": { "setup": false },
        "events": [],
        "selection": { "profile": Value::Null, "slugs": [], "payload": "" },
        "streams": { "stdin_received": "", "stdout": "", "stderr": "" },
        "child_exit": { "code": Value::Null, "signal": Value::Null },
        "repository": { "changed_paths": [] },
        "diagnostics": [{ "code": "verification_failed", "message": error }],
    })
}
