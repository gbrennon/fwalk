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

    pub fn id(&self) -> i64 {
        self.id
    }

    pub fn slug(&self) -> &str {
        &self.slug
    }

    pub fn details(&self) -> (&str, &DocumentKind, bool, i64, i64) {
        (
            &self.title,
            &self.kind,
            self.enabled,
            self.created_at,
            self.updated_at,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::DocumentSummary;
    use crate::DocumentKind;

    #[test]
    fn exposes_identity_and_details() {
        let summary = DocumentSummary::new((
            7,
            "guide".to_string(),
            "Guide".to_string(),
            DocumentKind::Instruction,
            true,
            10,
            11,
        ));

        assert_eq!(summary.id(), 7);
        assert_eq!(summary.slug(), "guide");
        assert_eq!(
            summary.details(),
            ("Guide", &DocumentKind::Instruction, true, 10, 11)
        );
    }
}
