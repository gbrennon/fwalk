#[derive(Debug)]
pub struct InstallSummary {
    installed: Vec<String>,
    skipped: Vec<String>,
    shim_dir: String,
    reload_command: String,
}

impl InstallSummary {
    pub fn new(
        installed: Vec<String>,
        skipped: Vec<String>,
        shim_dir: String,
        reload_command: String,
    ) -> Self {
        Self {
            installed,
            skipped,
            shim_dir,
            reload_command,
        }
    }

    pub fn installed(&self) -> &[String] {
        &self.installed
    }

    pub fn skipped(&self) -> &[String] {
        &self.skipped
    }

    pub fn shim_dir(&self) -> &str {
        &self.shim_dir
    }

    pub fn reload_command(&self) -> &str {
        &self.reload_command
    }
}
