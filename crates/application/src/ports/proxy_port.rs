use crate::ApplicationError;
use std::ffi::OsString;
use std::process::ExitStatus;

pub trait ProxyPort {
    fn run_proxy(
        &self,
        agent: &str,
        real_executable: &str,
        args: &[OsString],
        cwd: &str,
    ) -> Result<ExitStatus, ApplicationError>;
}
