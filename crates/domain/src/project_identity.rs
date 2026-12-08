use super::ProjectIdentityError;
use serde::Serialize;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct ProjectIdentity {
    project_key: String,
    repository_root: PathBuf,
}

impl ProjectIdentity {
    pub fn from_root(repository_root: PathBuf) -> Result<Self, ProjectIdentityError> {
        if repository_root.as_os_str().is_empty() {
            return Err(ProjectIdentityError::new(
                "repository root must not be empty",
            ));
        }
        let project_key = repository_root
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
            .ok_or_else(|| ProjectIdentityError::new("repository root must have a UTF-8 basename"))?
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

#[cfg(test)]
mod tests {
    use super::ProjectIdentity;
    use std::path::PathBuf;

    #[test]
    fn identity_uses_root_basename() {
        let identity =
            ProjectIdentity::from_root(PathBuf::from("/work/my-app")).expect("project identity");

        assert_eq!(identity.project_key(), "my-app");
        assert_eq!(identity.repository_root(), PathBuf::from("/work/my-app"));
    }

    #[test]
    fn identity_uses_basename_with_trailing_separator() {
        let identity =
            ProjectIdentity::from_root(PathBuf::from("/work/my-app/")).expect("project identity");

        assert_eq!(identity.project_key(), "my-app");
    }

    #[test]
    fn identity_rejects_empty_root() {
        let error = ProjectIdentity::from_root(PathBuf::new()).expect_err("empty root must fail");

        assert!(error.to_string().contains("must not be empty"));
    }

    #[test]
    fn identity_rejects_root_without_basename() {
        let error = ProjectIdentity::from_root(PathBuf::from("/")).expect_err("root must fail");

        assert!(error.to_string().contains("UTF-8 basename"));
    }
}
