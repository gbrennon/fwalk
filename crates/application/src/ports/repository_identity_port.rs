use crate::ApplicationError;
use domain::ProjectIdentity;

pub trait RepositoryIdentityPort {
    fn current(&self, cwd: Option<&str>) -> Result<ProjectIdentity, ApplicationError>;
}
