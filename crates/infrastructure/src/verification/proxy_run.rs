use super::fixture::EXPECTED_INPUT;
use super::proxy_invocation::ProxyInvocation;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Child, Command, Output, Stdio};
use std::thread::{self, JoinHandle};

pub struct ProxyRun {
    pub status: Option<i32>,
    pub events: Vec<String>,
    pub prompt: String,
    pub prompt_path: Option<PathBuf>,
    pub stdin: String,
    pub stdout: String,
    pub stderr: String,
}

pub fn run_proxy(invocation: &ProxyInvocation) -> Result<ProxyRun, String> {
    let mut child = spawn_proxy(invocation)?;
    let input_writer = write_input(&mut child)?;
    let output = child
        .wait_with_output()
        .map_err(|error| error.to_string())?;
    let input_result = input_writer
        .join()
        .map_err(|_| "fake proxy stdin writer panicked".to_string())?;
    input_result?;
    collect_proxy_run(invocation, output)
}

fn spawn_proxy(invocation: &ProxyInvocation) -> Result<Child, String> {
    let executable = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut command = Command::new(executable);
    command.arg("exec");
    if let Some(profile) = &invocation.profile {
        command.args(["--profile", profile]);
    }
    command
        .args(["--", "/bin/sh"])
        .arg(&invocation.fake_agent)
        .args(["--model", "verification"])
        .current_dir(&invocation.cwd)
        .env("HOME", &invocation.home)
        .env("XDG_DATA_HOME", &invocation.data_home)
        .env("XDG_CONFIG_HOME", &invocation.config_home)
        .env("FAKE_EVENTS", invocation.output_dir.join("events"))
        .env("FAKE_PROMPT", invocation.output_dir.join("prompt"))
        .env(
            "FAKE_PROMPT_PATH",
            invocation.output_dir.join("prompt-path"),
        )
        .env("FAKE_STDIN", invocation.output_dir.join("stdin"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| error.to_string())
}

fn write_input(child: &mut Child) -> Result<JoinHandle<Result<(), String>>, String> {
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| "fake proxy stdin unavailable".to_string())?;
    Ok(thread::spawn(move || {
        stdin
            .write_all(EXPECTED_INPUT.as_bytes())
            .map_err(|error| error.to_string())
    }))
}

fn collect_proxy_run(invocation: &ProxyInvocation, output: Output) -> Result<ProxyRun, String> {
    let prompt_path = fs::read_to_string(invocation.output_dir.join("prompt-path"))
        .ok()
        .map(|path| PathBuf::from(path.trim()));
    Ok(ProxyRun {
        status: output.status.code(),
        events: read_events(&invocation.output_dir.join("events"))?,
        prompt: fs::read_to_string(invocation.output_dir.join("prompt")).unwrap_or_default(),
        prompt_path,
        stdin: fs::read_to_string(invocation.output_dir.join("stdin")).unwrap_or_default(),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

fn read_events(path: &std::path::Path) -> Result<Vec<String>, String> {
    Ok(fs::read_to_string(path)
        .map_err(|error| error.to_string())?
        .lines()
        .map(str::to_string)
        .collect())
}
