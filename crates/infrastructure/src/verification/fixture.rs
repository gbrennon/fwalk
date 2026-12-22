use super::proxy_invocation::ProxyInvocation;
use super::proxy_run::{ProxyRun, run_proxy};
use crate::Store;
use domain::{DocumentKind, ProjectIdentity, RenderBudget, RenderedContext};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

pub const EXPECTED_EXIT_CODE: i32 = 23;
pub const EXPECTED_INPUT: &str = "verification-input\n";
pub const EXPECTED_STDOUT: &str = "fake-stdout\n";
pub const EXPECTED_STDERR: &str = "fake-stderr\n";

pub struct Fixture {
    _directory: TempDir,
    pub repository: PathBuf,
    pub nested: PathBuf,
    pub fake_agent: PathBuf,
    pub home: PathBuf,
    pub data_home: PathBuf,
    pub config_home: PathBuf,
}

impl Fixture {
    pub fn create() -> Result<Self, String> {
        let directory = tempfile::tempdir().map_err(|error| error.to_string())?;
        let repository = directory.path().join("repository");
        let nested = repository.join("src");
        fs::create_dir_all(&nested).map_err(|error| error.to_string())?;
        initialize_git(&repository)?;
        let home = directory.path().join("home");
        let data_home = directory.path().join("data");
        let config_home = directory.path().join("config");
        fs::create_dir_all(&home).map_err(|error| error.to_string())?;
        populate_store(&data_home.join("gbrennon/fwalk.sqlite3"), &repository)?;
        let fake_agent = directory.path().join("fake-agent.sh");
        fs::write(&fake_agent, fake_agent_script()).map_err(|error| error.to_string())?;
        Ok(Self {
            _directory: directory,
            repository,
            nested,
            fake_agent,
            home,
            data_home,
            config_home,
        })
    }

    pub fn expected_context(&self) -> Result<RenderedContext, String> {
        let database = self.data_home.join("gbrennon/fwalk.sqlite3");
        let store = Store::open(&database).map_err(|error| error.to_string())?;
        let identity = project_identity(&self.repository)?;
        store
            .render_project_context(identity.repository_root(), RenderBudget::default())
            .map_err(|error| error.to_string())
    }

    pub fn run_proxy(&self, name: &str, profile: Option<&str>) -> Result<ProxyRun, String> {
        let output_dir = self
            .data_home
            .parent()
            .ok_or_else(|| "fixture data directory has no parent".to_string())?
            .join(name);
        fs::create_dir_all(&output_dir).map_err(|error| error.to_string())?;
        let invocation = ProxyInvocation {
            cwd: self.nested.clone(),
            fake_agent: self.fake_agent.clone(),
            profile: profile.map(str::to_string),
            home: self.home.clone(),
            data_home: self.data_home.clone(),
            config_home: self.config_home.clone(),
            output_dir,
        };
        run_proxy(&invocation)
    }
}

fn initialize_git(repository: &Path) -> Result<(), String> {
    let status = std::process::Command::new("git")
        .args(["init", "--quiet"])
        .current_dir(repository)
        .status()
        .map_err(|error| error.to_string())?;
    status
        .success()
        .then_some(())
        .ok_or_else(|| "git init failed".to_string())
}

fn populate_store(database: &Path, repository: &Path) -> Result<(), String> {
    Store::initialize(database).map_err(|error| error.to_string())?;
    let store = Store::open(database).map_err(|error| error.to_string())?;
    add_documents(&store)?;
    configure_profiles(&store)?;
    let identity = project_identity(repository)?;
    store
        .link_project(&identity, "project")
        .map_err(|error| error.to_string())
}

fn add_documents(store: &Store) -> Result<(), String> {
    for (kind, slug, title, body) in [
        (
            DocumentKind::Instruction,
            "instructions",
            "Instructions",
            "instructions marker",
        ),
        (DocumentKind::Spec, "spec", "Specification", "spec marker"),
        (DocumentKind::Plan, "plan", "Plan", "plan marker"),
        (
            DocumentKind::Instruction,
            "disabled",
            "Disabled",
            "disabled marker",
        ),
        (
            DocumentKind::Instruction,
            "global",
            "Global",
            "global marker",
        ),
    ] {
        store
            .add_document(kind, slug, title, body)
            .map_err(|error| error.to_string())?;
    }
    store
        .update_document_enabled("disabled", false)
        .map_err(|error| error.to_string())
}

fn configure_profiles(store: &Store) -> Result<(), String> {
    store
        .create_profile("global")
        .and_then(|_| store.create_profile("project"))
        .map_err(|error| error.to_string())?;
    store
        .add_document_to_profile("global", "global")
        .map_err(|error| error.to_string())?;
    for slug in ["instructions", "spec", "plan", "disabled"] {
        store
            .add_document_to_profile("project", slug)
            .map_err(|error| error.to_string())?;
    }
    store
        .activate_profile("global")
        .map_err(|error| error.to_string())
}

fn project_identity(repository: &Path) -> Result<ProjectIdentity, String> {
    ProjectIdentity::from_root(
        repository
            .canonicalize()
            .map_err(|error| error.to_string())?,
    )
    .map_err(|error| error.to_string())
}

const FAKE_AGENT_TEMPLATE: &str = r##"#!/bin/sh
set -eu
printf '%s\n' startup >> "$FAKE_EVENTS"
prompt=''
while [ "$#" -gt 0 ]; do
  if [ "$1" = '--append-system-prompt' ]; then
    prompt="$2"
    shift 2
  else
    shift
  fi
done
if [ -n "$prompt" ]; then
  printf '%s\n' context_received >> "$FAKE_EVENTS"
  printf '%s\n' "$prompt" > "$FAKE_PROMPT_PATH"
  cat "$prompt" > "$FAKE_PROMPT"
fi
printf '%s\n' first_repository_tool >> "$FAKE_EVENTS"
cat > "$FAKE_STDIN"
printf '%s\n' __EXPECTED_STDOUT__
printf '%s\n' __EXPECTED_STDERR__ >&2
exit __EXPECTED_EXIT__
"##;

fn fake_agent_script() -> String {
    FAKE_AGENT_TEMPLATE
        .replace("__EXPECTED_STDOUT__", EXPECTED_STDOUT.trim_end())
        .replace("__EXPECTED_STDERR__", EXPECTED_STDERR.trim_end())
        .replace("__EXPECTED_EXIT__", &EXPECTED_EXIT_CODE.to_string())
}
