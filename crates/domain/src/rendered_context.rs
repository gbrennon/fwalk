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

#[cfg(test)]
mod tests {
    use super::RenderedContext;

    #[test]
    fn exposes_empty_context_parts_without_allocation_changes() {
        let context = RenderedContext::new((
            Some("coding".to_string()),
            Vec::new(),
            "context".to_string(),
            Vec::new(),
        ));

        assert_eq!(context.profile(), Some("coding"));
        assert!(context.documents().is_empty());
        assert_eq!(context.text(), "context");
        assert!(context.diagnostics().is_empty());
    }
}
