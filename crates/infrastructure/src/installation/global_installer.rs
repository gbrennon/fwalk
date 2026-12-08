use super::{InstallError, InstallReport};
use crate::AgentKind;
use application::{ApplicationError, InstallSummary, InstallerPort};
use serde_json::json;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

type AgentInstallations = (Vec<String>, Vec<String>, Vec<(String, PathBuf)>);

pub struct GlobalInstaller {
    _private: (),
}

impl GlobalInstaller {
    pub fn new() -> Self {
        Self { _private: () }
    }

    pub fn install(
        home: &Path,
        data_home: &Path,
        config_home: &Path,
        fwalk_executable: &Path,
    ) -> Result<InstallReport, InstallError> {
        let shim_dir = Self::prepare_shim_dir(data_home)?;
        let (installed, skipped, agents) = Self::install_agents(&shim_dir, fwalk_executable)?;
        let startup_file = Self::install_path(home, &shim_dir, &installed)?;
        Self::write_manifest(config_home, &agents)?;
        Ok(InstallReport::new(
            installed,
            skipped,
            shim_dir,
            format!(". {}", startup_file.display()),
        ))
    }

    fn prepare_shim_dir(data_home: &Path) -> Result<PathBuf, InstallError> {
        let shim_dir = data_home.join("gbrennon/fwalk/bin");
        fs::create_dir_all(&shim_dir)?;
        Self::apply_private_directory_permissions(&shim_dir)?;
        Ok(shim_dir)
    }

    fn install_agents(
        shim_dir: &Path,
        fwalk_executable: &Path,
    ) -> Result<AgentInstallations, InstallError> {
        [(AgentKind::Pi, "pi"), (AgentKind::Omp, "omp")]
            .into_iter()
            .try_fold(
                (Vec::new(), Vec::new(), Vec::new()),
                |(mut installed, mut skipped, mut agents), (kind, name)| {
                    match Self::install_agent(shim_dir, kind, name, fwalk_executable)? {
                        Some(real_executable) => {
                            installed.push(name.to_string());
                            agents.push((name.to_string(), real_executable));
                        }
                        None => skipped.push(name.to_string()),
                    }
                    Ok((installed, skipped, agents))
                },
            )
    }

    fn install_agent(
        shim_dir: &Path,
        kind: AgentKind,
        name: &str,
        fwalk_executable: &Path,
    ) -> Result<Option<PathBuf>, InstallError> {
        let Some(real_executable) = Self::find_executable(name, shim_dir) else {
            return Ok(None);
        };
        let shim_path = shim_dir.join(name);
        match Self::write_shim(&shim_path, kind, &real_executable, fwalk_executable)? {
            true => Ok(Some(real_executable)),
            false => Ok(None),
        }
    }

    fn find_executable(name: &str, shim_dir: &Path) -> Option<PathBuf> {
        let path = env::var_os("PATH")?;
        env::split_paths(&path)
            .filter(|directory| directory != shim_dir)
            .map(|directory| directory.join(name))
            .find(|candidate| candidate.is_file())
            .and_then(|candidate| fs::canonicalize(candidate).ok())
    }

    fn write_shim(
        shim_path: &Path,
        kind: AgentKind,
        real_executable: &Path,
        fwalk_executable: &Path,
    ) -> Result<bool, InstallError> {
        if let Some(owned) = Self::existing_shim(shim_path)? {
            return Ok(owned);
        }
        let agent = Self::agent_name(kind);
        let content = format!(
            "#!/bin/sh\n# fwalk-managed-agent-shim\nexec {} proxy --agent {} --real-executable {} -- \"$@\"\n",
            Self::shell_quote(fwalk_executable),
            agent,
            Self::shell_quote(real_executable),
        );
        fs::write(shim_path, content)?;
        Self::apply_private_file_permissions(shim_path)?;
        Ok(true)
    }

    fn existing_shim(shim_path: &Path) -> Result<Option<bool>, InstallError> {
        const MARKER: &str = "# fwalk-managed-agent-shim";
        match shim_path.exists() {
            true => {
                let content = fs::read_to_string(shim_path)?;
                Ok(Some(content.contains(MARKER)))
            }
            false => Ok(None),
        }
    }

    fn agent_name(kind: AgentKind) -> &'static str {
        match kind {
            AgentKind::Pi => "pi",
            AgentKind::Omp => "omp",
        }
    }

    fn startup_file(home: &Path) -> PathBuf {
        match env::var("SHELL").ok().as_deref() {
            Some(shell) if shell.ends_with("/zsh") => home.join(".zshrc"),
            Some(shell) if shell.ends_with("/bash") => home.join(".bashrc"),
            _ => home.join(".profile"),
        }
    }

    fn install_path(
        home: &Path,
        shim_dir: &Path,
        installed: &[String],
    ) -> Result<PathBuf, InstallError> {
        let startup_file = Self::startup_file(home);
        match installed.is_empty() {
            true => Ok(startup_file),
            false => {
                Self::ensure_path_block(&startup_file, shim_dir)?;
                Ok(startup_file)
            }
        }
    }

    fn ensure_path_block(startup_file: &Path, shim_dir: &Path) -> Result<(), InstallError> {
        const START: &str = "# >>> fwalk managed PATH >>>";
        const END: &str = "# <<< fwalk managed PATH <<<";
        let existing = fs::read_to_string(startup_file).unwrap_or_default();
        match Self::has_path_block(&existing, START, END) {
            true => Ok(()),
            false => {
                let block = format!(
                    "{START}\nexport PATH={}:\"$PATH\"\n{END}\n",
                    Self::shell_quote(shim_dir)
                );
                fs::write(
                    startup_file,
                    format!("{existing}{}{block}", Self::path_separator(&existing)),
                )?;
                Ok(())
            }
        }
    }

    fn has_path_block(existing: &str, start: &str, end: &str) -> bool {
        existing.contains(start) && existing.contains(end)
    }

    fn path_separator(existing: &str) -> &'static str {
        match existing.as_bytes().last() {
            None | Some(b'\n') => "",
            Some(_) => "\n",
        }
    }

    fn write_manifest(
        config_home: &Path,
        agents: &[(String, PathBuf)],
    ) -> Result<(), InstallError> {
        let directory = config_home.join("gbrennon/fwalk");
        fs::create_dir_all(&directory)?;
        let manifest = json!({
            "version": env!("CARGO_PKG_VERSION"),
            "agents": agents,
        });
        fs::write(
            directory.join("agents.json"),
            serde_json::to_vec_pretty(&manifest)?,
        )?;
        Ok(())
    }

    fn shell_quote(path: &Path) -> String {
        format!("'{}'", path.to_string_lossy().replace('\'', "'\\''"))
    }

    fn apply_private_directory_permissions(path: &Path) -> Result<(), InstallError> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }

    fn apply_private_file_permissions(path: &Path) -> Result<(), InstallError> {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(path, fs::Permissions::from_mode(0o700))?;
        }
        Ok(())
    }
}

impl Default for GlobalInstaller {
    fn default() -> Self {
        Self::new()
    }
}

impl InstallerPort for GlobalInstaller {
    fn initialize_global(&self) -> Result<InstallSummary, ApplicationError> {
        let home = env::var_os("HOME")
            .map(PathBuf::from)
            .ok_or_else(|| ApplicationError::new("HOME must be set"))?;
        let data_home = env::var_os("XDG_DATA_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".local/share"));
        let config_home = env::var_os("XDG_CONFIG_HOME")
            .filter(|value| !value.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".config"));
        let executable = env::current_exe()?;
        let report = Self::install(&home, &data_home, &config_home, &executable)
            .map_err(|error| ApplicationError::new(error.to_string()))?;
        Ok(InstallSummary::new(
            report.installed().to_vec(),
            report.skipped().to_vec(),
            report.shim_dir().to_string_lossy().into_owned(),
            report.reload_command().to_string(),
        ))
    }
}
