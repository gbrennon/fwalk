use crate::StoreError;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ProjectIdentity {
    project_key: String,
    repository_root: PathBuf,
}

impl ProjectIdentity {
    pub fn from_root(repository_root: PathBuf) -> Result<Self, StoreError> {
        if repository_root.as_os_str().is_empty() {
            return Err(StoreError::InvalidInput(
                "repository root must not be empty".to_string(),
            ));
        }
        let project_key = repository_root
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .ok_or_else(|| {
                StoreError::InvalidInput("repository root must have a UTF-8 basename".to_string())
            })?
            .to_string();
        Ok(Self {
            project_key,
            repository_root,
        })
    }

    pub fn project_key(&self) -> &str {
        &self.project_key
    }

    pub fn repository_root(&self) -> &Path {
        &self.repository_root
    }
}
