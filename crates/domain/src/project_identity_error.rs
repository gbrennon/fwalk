use std::fmt::{Display, Formatter};

#[derive(Debug, Eq, PartialEq)]
pub struct ProjectIdentityError {
    message: String,
}

impl ProjectIdentityError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for ProjectIdentityError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ProjectIdentityError {}

#[cfg(test)]
mod tests {
    use super::ProjectIdentityError;

    #[test]
    fn displays_validation_message() {
        let error = ProjectIdentityError::new("invalid project");

        assert_eq!(error.to_string(), "invalid project");
    }
}
