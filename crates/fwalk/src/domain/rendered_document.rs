use super::DocumentKind;
use serde::Serialize;

pub type RenderedDocumentParts = (i64, String, String, DocumentKind, String, i64);

#[derive(Clone, Debug, Serialize)]
pub struct RenderedDocument {
    id: i64,
    slug: String,
    title: String,
    kind: DocumentKind,
    body: String,
    position: i64,
}

impl RenderedDocument {
    pub fn new(parts: RenderedDocumentParts) -> Self {
        let (id, slug, title, kind, body, position) = parts;
        Self {
            id,
            slug,
            title,
            kind,
            body,
            position,
        }
    }

    pub fn slug(&self) -> &str {
        &self.slug
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn kind(&self) -> &DocumentKind {
        &self.kind
    }

    pub fn body(&self) -> &str {
        &self.body
    }
}
