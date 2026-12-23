use serde_json::Value;
use std::process::Command;

#[test]
fn verify_command_reports_agent_verifiable_proxy_contract() {
    let output = Command::new(env!("CARGO_BIN_EXE_fwalk"))
        .args(["verify", "--json"])
        .output()
        .expect("run capability verifier");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: Value = serde_json::from_slice(&output.stdout).expect("JSON verification report");
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["status"], "passed");
    assert_eq!(report["host_protocol"], "fake_process_proxy");
    assert_eq!(report["real_host_injection_proven"], false);
    assert_eq!(report["checks"]["injection_before_first_tool_event"], true);
    assert_eq!(report["checks"]["deterministic_artifact_selection"], true);
    assert_eq!(report["checks"]["streams_preserved"], true);
    assert_eq!(report["checks"]["exit_status_preserved"], true);
    assert_eq!(report["checks"]["repository_unchanged"], true);
    assert_eq!(report["checks"]["prompt_file_removed"], true);
    assert_eq!(
        report["selection"]["slugs"],
        serde_json::json!(["instructions", "spec", "plan"])
    );
    assert_eq!(report["child_exit"]["code"], 23);
}
