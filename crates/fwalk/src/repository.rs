use crate::{ProjectIdentity, StoreError};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

pub struct GitRepositoryIdentityResolver {
    cwd: PathBuf,
}

impl GitRepositoryIdentityResolver {
    pub fn new(cwd: impl AsRef<Path>) -> Self {
        Self {
            cwd: cwd.as_ref().to_path_buf(),
        }
    }

    pub fn current(&self) -> Result<ProjectIdentity, StoreError> {
        let output = Command::new("git")
            .args([
                "-C",
                &self.cwd.to_string_lossy(),
                "rev-parse",
                "--show-toplevel",
            ])
            .output()
            .map_err(|error| StoreError::NotFound(format!("cannot run git: {error}")))?;
        if !output.status.success() {
            return Err(StoreError::NotFound(format!(
                "'{:?}' is not inside a Git repository",
                self.cwd
            )));
        }
        let root = String::from_utf8(output.stdout)
            .map_err(|_| StoreError::InvalidInput("Git returned a non-UTF-8 root".to_string()))?;
        let canonical_root = fs::canonicalize(root.trim())
            .map_err(|error| StoreError::NotFound(format!("cannot resolve Git root: {error}")))?;
        ProjectIdentity::from_root(canonical_root)
    }
}
