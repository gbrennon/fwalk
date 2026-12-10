use super::{AgentKind, ProxyError};
use crate::{GitRepositoryIdentityResolver, Store, StoreError};
use domain::RenderBudget;
use std::ffi::OsString;
use std::io::Write;
use std::path::Path;
use std::process::{Command, ExitStatus};
use tempfile::NamedTempFile;

pub struct AgentProxy;

impl AgentProxy {
    pub fn launch(
        &self,
        _kind: AgentKind,
        real_executable: &Path,
        args: &[OsString],
        cwd: &Path,
    ) -> Result<ExitStatus, ProxyError> {
        let prompt_file = match self.prepare_prompt(cwd) {
            Ok(file) => file,
            Err(error) => {
                eprintln!("fwalk proxy: context unavailable; launching unchanged: {error}");
                None
            }
        };
        let mut command = Command::new(real_executable);
        command.args(args).current_dir(cwd);
        self.append_prompt_argument(&mut command, prompt_file.as_ref());
        command.status().map_err(ProxyError::from)
    }

    fn prepare_prompt(&self, cwd: &Path) -> Result<Option<NamedTempFile>, StoreError> {
        let context = self.load_project_context(cwd)?;
        Self::write_prompt_file(context.text())
    }

    fn load_project_context(&self, cwd: &Path) -> Result<domain::RenderedContext, StoreError> {
        let database_path = Store::resolve_default_path()?;
        let identity = GitRepositoryIdentityResolver::new(cwd).current()?;
        let store = Store::open_existing(&database_path);
        store.render_project_context(identity.repository_root(), RenderBudget::default())
    }

    fn write_prompt_file(text: &str) -> Result<Option<NamedTempFile>, StoreError> {
        if text.is_empty() {
            return Ok(None);
        }
        let mut file = tempfile::Builder::new()
            .prefix("fwalk-prompt-")
            .tempfile()
            .map_err(|error| StoreError::Io(error.to_string()))?;
        file.write_all(text.as_bytes())
            .map_err(|error| StoreError::Io(error.to_string()))?;
        file.flush()
            .map_err(|error| StoreError::Io(error.to_string()))?;
        Ok(Some(file))
    }

    fn append_prompt_argument(&self, command: &mut Command, prompt: Option<&NamedTempFile>) {
        if let Some(file) = prompt {
            command
                .arg("--append-system-prompt")
                .arg(file.path().as_os_str());
        }
    }
}
