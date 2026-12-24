use domain::Diagnostic;
use serde::{Serialize, Serializer, ser::SerializeStruct};

#[derive(Clone, Debug)]
pub struct HostSessionStartResponse {
    continue_signal: bool,
    system_context: Option<String>,
    diagnostics: Vec<Diagnostic>,
}

impl Serialize for HostSessionStartResponse {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        let diagnostics = self
            .diagnostics
            .iter()
            .map(|diagnostic| {
                serde_json::json!({
                    "code": diagnostic.code(),
                    "message": diagnostic.message(),
                })
            })
            .collect::<Vec<_>>();
        let mut response = serializer.serialize_struct("HostSessionStartResponse", 3)?;
        response.serialize_field("continue_signal", &self.continue_signal)?;
        response.serialize_field("system_context", &self.system_context)?;
        response.serialize_field("diagnostics", &diagnostics)?;
        response.end()
    }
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
