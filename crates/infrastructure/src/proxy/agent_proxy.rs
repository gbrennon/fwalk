use domain::RenderedContext;
use std::ffi::OsString;
use std::path::Path;
use std::process::{Command, ExitStatus};
use tempfile::NamedTempFile;

use super::ProxyError;

pub struct AgentProxy;

impl AgentProxy {
    pub fn launch(
        &self,
        real_executable: &Path,
        args: &[OsString],
        cwd: &Path,
        context: &RenderedContext,
    ) -> Result<ExitStatus, ProxyError> {
        for diagnostic in context.diagnostics() {
            eprintln!(
                "fwalk proxy: {}: {}",
                diagnostic.code(),
                diagnostic.message()
            );
        }

        let prompt_file = self.write_prompt_file(context.text())?;
        let mut command = Command::new(real_executable);
        command.args(args).current_dir(cwd);
        if let Some(file) = prompt_file.as_ref() {
            command
                .arg("--append-system-prompt")
                .arg(file.path().as_os_str());
        }
        command.status().map_err(ProxyError::from)
    }

    fn write_prompt_file(&self, text: &str) -> Result<Option<NamedTempFile>, ProxyError> {
        if text.is_empty() {
            return Ok(None);
        }
        let file = tempfile::Builder::new()
            .prefix("fwalk-prompt-")
            .tempfile()
            .map_err(ProxyError::from)?;
        std::fs::write(file.path(), text).map_err(ProxyError::from)?;
        Ok(Some(file))
    }
}
