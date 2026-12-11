use application::{ApplicationError, ApplicationService};
use domain::{Diagnostic, RenderBudget, RenderedContext};
use infrastructure::{AgentKind, AgentProxy};
use std::ffi::OsString;
use std::path::Path;
use std::process::ExitStatus;

pub struct ProxyCommandHandler<'a> {
    service: &'a ApplicationService,
    proxy: &'a AgentProxy,
    database: &'a str,
}

impl<'a> ProxyCommandHandler<'a> {
    pub fn new(service: &'a ApplicationService, proxy: &'a AgentProxy, database: &'a str) -> Self {
        Self {
            service,
            proxy,
            database,
        }
    }

    pub fn run(
        &self,
        agent: &str,
        real_executable: &Path,
        args: &[OsString],
    ) -> Result<(), ApplicationError> {
        let _kind = agent.parse::<AgentKind>().map_err(ApplicationError::new)?;
        self.run_with_profile(None, real_executable, args)
    }

    pub fn run_exec(
        &self,
        profile: Option<&str>,
        args: &[OsString],
    ) -> Result<(), ApplicationError> {
        let (real_executable, child_args) = args
            .split_first()
            .ok_or_else(|| ApplicationError::new("exec requires an agent executable"))?;
        self.run_with_profile(profile, Path::new(real_executable), child_args)
    }

    fn run_with_profile(
        &self,
        profile: Option<&str>,
        real_executable: &Path,
        args: &[OsString],
    ) -> Result<(), ApplicationError> {
        let cwd = std::env::current_dir()?;
        let cwd_text = cwd.to_string_lossy();
        let context = match self.service.render_agent_context(
            self.database,
            profile,
            RenderBudget::default(),
            &cwd_text,
        ) {
            Ok(context) => context,
            Err(error) => {
                eprintln!("fwalk proxy: context unavailable; launching unchanged: {error}");
                RenderedContext::new((
                    None,
                    Vec::new(),
                    String::new(),
                    vec![Diagnostic::new("context_unavailable", error.to_string())],
                ))
            }
        };
        let status = self
            .proxy
            .launch(real_executable, args, &cwd, &context)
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
