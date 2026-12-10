use application::ApplicationError;
use infrastructure::GlobalInstaller;
use std::env;
use std::path::{Path, PathBuf};

pub struct GlobalInstallCommand;

impl GlobalInstallCommand {
    pub fn new() -> Self {
        Self
    }

    pub fn run(&self) -> Result<(), ApplicationError> {
        let home = self.home()?;
        let data_home = self.data_home(&home);
        let config_home = self.config_home(&home);
        let executable = env::current_exe()?;
        let report = GlobalInstaller::install(&home, &data_home, &config_home, &executable)
            .map_err(|error| ApplicationError::new(error.to_string()))?;
        println!("installed: {}", report.installed().join(", "));
        println!("skipped: {}", report.skipped().join(", "));
        println!("reload your shell with: {}", report.reload_command());
        Ok(())
    }

    fn home(&self) -> Result<PathBuf, ApplicationError> {
        env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| ApplicationError::new("HOME must be set"))
    }

    fn data_home(&self, home: &Path) -> PathBuf {
        env::var_os("XDG_DATA_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/share"))
    }

    fn config_home(&self, home: &Path) -> PathBuf {
        env::var_os("XDG_CONFIG_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"))
    }
}
