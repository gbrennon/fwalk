use super::{Diagnostic, RenderedDocument};
use serde::Serialize;

pub type RenderedContextParts = (
    Option<String>,
    Vec<RenderedDocument>,
    String,
    Vec<Diagnostic>,
);

#[derive(Clone, Debug, Serialize)]
pub struct RenderedContext {
    profile: Option<String>,
    documents: Vec<RenderedDocument>,
    text: String,
    diagnostics: Vec<Diagnostic>,
}

impl RenderedContext {
    pub fn new(parts: RenderedContextParts) -> Self {
        let (profile, documents, text, diagnostics) = parts;
        Self {
            profile,
            documents,
            text,
            diagnostics,
        }
    }

    pub fn profile(&self) -> Option<&str> {
        self.profile.as_deref()
    }

    pub fn documents(&self) -> &[RenderedDocument] {
        &self.documents
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn diagnostics(&self) -> &[Diagnostic] {
        &self.diagnostics
    }
}
