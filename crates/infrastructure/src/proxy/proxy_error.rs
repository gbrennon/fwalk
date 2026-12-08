use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub struct ProxyError {
    message: String,
}

impl ProxyError {
    fn io(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl Display for ProxyError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "proxy I/O error: {}", self.message)
    }
}

impl std::error::Error for ProxyError {}

impl From<std::io::Error> for ProxyError {
    fn from(error: std::io::Error) -> Self {
        Self::io(error.to_string())
    }
}
