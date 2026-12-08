use domain::Diagnostic;
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct HostSessionStartResponse {
    continue_signal: bool,
    system_context: Option<String>,
    diagnostics: Vec<Diagnostic>,
}

impl HostSessionStartResponse {
    pub fn new(
        continue_signal: bool,
        system_context: Option<String>,
        diagnostics: Vec<Diagnostic>,
    ) -> Self {
        Self {
            continue_signal,
            system_context,
            diagnostics,
        }
    }

    pub fn continue_signal(&self) -> bool {
        self.continue_signal
    }

    pub fn system_context(&self) -> Option<&str> {
        self.system_context.as_deref()
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}
