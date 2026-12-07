use super::DocumentKind;
use serde::Serialize;

pub type DocumentSummaryParts = (i64, String, String, DocumentKind, bool, i64, i64);

#[derive(Clone, Debug, Serialize)]
pub struct DocumentSummary {
    id: i64,
    slug: String,
    title: String,
    kind: DocumentKind,
    enabled: bool,
    created_at: i64,
    updated_at: i64,
}

impl DocumentSummary {
    pub fn new(parts: DocumentSummaryParts) -> Self {
        let (id, slug, title, kind, enabled, created_at, updated_at) = parts;
        Self {
            id,
            slug,
            title,
            kind,
            enabled,
            created_at,
            updated_at,
        }
    }
}
