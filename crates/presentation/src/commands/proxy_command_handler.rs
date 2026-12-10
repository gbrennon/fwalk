use application::ApplicationError;
use infrastructure::{AgentKind, AgentProxy};
use std::ffi::OsString;
use std::path::Path;
use std::process::ExitStatus;

pub struct ProxyCommandHandler<'a> {
    proxy: &'a AgentProxy,
}

impl<'a> ProxyCommandHandler<'a> {
    pub fn new(proxy: &'a AgentProxy) -> Self {
        Self { proxy }
    }

    pub fn run(
        &self,
        agent: &str,
        real_executable: &Path,
        args: &[OsString],
    ) -> Result<(), ApplicationError> {
        let kind = agent.parse::<AgentKind>().map_err(ApplicationError::new)?;
        let cwd = std::env::current_dir()?;
        let status = self
            .proxy
            .launch(kind, real_executable, args, &cwd)
            .map_err(|error| ApplicationError::new(error.to_string()))?;
        self.finish(status);
        Ok(())
    }

    fn finish(&self, status: ExitStatus) {
        match status.code() {
            Some(0) => {}
            Some(code) => std::process::exit(code),
            None => std::process::exit(1),
        }
    }
}
