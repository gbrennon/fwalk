use serde::Serialize;

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Diagnostic {
    code: String,
    message: String,
}

impl Diagnostic {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }

    pub fn code(&self) -> &str {
        &self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

#[cfg(test)]
mod tests {
    use super::Diagnostic;

    #[test]
    fn stores_code_and_message() {
        let diagnostic = Diagnostic::new("missing", "database is unavailable");

        assert_eq!(diagnostic.code(), "missing");
        assert_eq!(diagnostic.message(), "database is unavailable");
    }
}
