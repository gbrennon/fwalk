use super::{AgentKind, ProxyError};
use crate::{GitRepositoryIdentityResolver, Store, StoreError};
use application::{ApplicationError, ProxyPort};
use domain::RenderBudget;
use std::ffi::OsString;
use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitStatus};
use tempfile::NamedTempFile;

pub struct AgentProxy;

impl AgentProxy {
    pub fn launch(
        _kind: AgentKind,
        real_executable: &Path,
        args: &[OsString],
        cwd: &Path,
    ) -> Result<ExitStatus, ProxyError> {
        let prompt_file = match Self::prepare_prompt(cwd) {
            Ok(file) => file,
            Err(error) => {
                eprintln!("fwalk proxy: context unavailable; launching unchanged: {error}");
                None
            }
        };
        let mut command = Command::new(real_executable);
        command.args(args).current_dir(cwd);
        if let Some(file) = prompt_file.as_ref() {
            command
                .arg("--append-system-prompt")
                .arg(file.path().as_os_str());
        }
        command.status().map_err(ProxyError::from)
    }

    fn prepare_prompt(cwd: &Path) -> Result<Option<NamedTempFile>, StoreError> {
        let database_path = Store::resolve_default_path()?;
        let identity = GitRepositoryIdentityResolver::new(cwd).current()?;
        let store = Store::open_existing(&database_path);
        let context =
            store.render_project_context(identity.repository_root(), RenderBudget::default())?;
        if context.text().is_empty() {
            return Ok(None);
        }
        let mut file = tempfile::Builder::new()
            .prefix("fwalk-prompt-")
            .tempfile()
            .map_err(|error| StoreError::Io(error.to_string()))?;
        file.write_all(context.text().as_bytes())
            .map_err(|error| StoreError::Io(error.to_string()))?;
        file.flush()
            .map_err(|error| StoreError::Io(error.to_string()))?;
        Ok(Some(file))
    }
}

impl ProxyPort for AgentProxy {
    fn run_proxy(
        &self,
        agent: &str,
        real_executable: &str,
        args: &[OsString],
        cwd: &str,
    ) -> Result<ExitStatus, ApplicationError> {
        let kind = agent.parse::<AgentKind>().map_err(ApplicationError::new)?;
        Self::launch(kind, Path::new(real_executable), args, Path::new(cwd))
            .map_err(|error| ApplicationError::new(error.to_string()))
    }
}
