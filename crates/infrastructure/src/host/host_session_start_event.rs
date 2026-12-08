use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct HostSessionStartEvent {
    host: String,
    cwd: Option<String>,
}

impl HostSessionStartEvent {
    pub fn new(host: impl Into<String>, cwd: Option<String>) -> Self {
        Self {
            host: host.into(),
            cwd,
        }
    }

    pub fn host(&self) -> &str {
        &self.host
    }

    pub fn cwd(&self) -> Option<&str> {
        self.cwd.as_deref()
    }
}
