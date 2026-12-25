use domain::{Diagnostic, DocumentSummary, ProfileSummary, RenderedContext, RenderedDocument};
use serde::Serialize;

#[derive(Serialize)]
pub(crate) struct DocumentSummaryDto<'a> {
    id: i64,
    slug: &'a str,
    title: &'a str,
    kind: &'static str,
    enabled: bool,
    created_at: i64,
    updated_at: i64,
}

impl<'a> From<&'a DocumentSummary> for DocumentSummaryDto<'a> {
    fn from(summary: &'a DocumentSummary) -> Self {
        let (title, kind, enabled, created_at, updated_at) = summary.details();
        Self {
            id: summary.id(),
            slug: summary.slug(),
            title,
            kind: kind.as_str(),
            enabled,
            created_at,
            updated_at,
        }
    }
}

#[derive(Serialize)]
pub(crate) struct ProfileSummaryDto<'a> {
    id: i64,
    name: &'a str,
    document_slugs: &'a [String],
    created_at: i64,
    updated_at: i64,
}

impl<'a> From<&'a ProfileSummary> for ProfileSummaryDto<'a> {
    fn from(summary: &'a ProfileSummary) -> Self {
        let (created_at, updated_at) = summary.timestamps();
        Self {
            id: summary.id(),
            name: summary.name(),
            document_slugs: summary.document_slugs(),
            created_at,
            updated_at,
        }
    }
}

#[derive(Serialize)]
pub(crate) struct RenderedDocumentDto<'a> {
    id: i64,
    slug: &'a str,
    title: &'a str,
    kind: &'static str,
    body: &'a str,
    position: i64,
}

impl<'a> From<&'a RenderedDocument> for RenderedDocumentDto<'a> {
    fn from(document: &'a RenderedDocument) -> Self {
        Self {
            id: document.id(),
            slug: document.slug(),
            title: document.title(),
            kind: document.kind().as_str(),
            body: document.body(),
            position: document.position(),
        }
    }
}

#[derive(Serialize)]
pub(crate) struct DiagnosticDto<'a> {
    code: &'a str,
    message: &'a str,
}

impl<'a> From<&'a Diagnostic> for DiagnosticDto<'a> {
    fn from(diagnostic: &'a Diagnostic) -> Self {
        Self {
            code: diagnostic.code(),
            message: diagnostic.message(),
        }
    }
}

#[derive(Serialize)]
pub(crate) struct RenderedContextDto<'a> {
    profile: Option<&'a str>,
    documents: Vec<RenderedDocumentDto<'a>>,
    text: &'a str,
    diagnostics: Vec<DiagnosticDto<'a>>,
}

impl<'a> From<&'a RenderedContext> for RenderedContextDto<'a> {
    fn from(context: &'a RenderedContext) -> Self {
        Self {
            profile: context.profile(),
            documents: context
                .documents()
                .iter()
                .map(RenderedDocumentDto::from)
                .collect(),
            text: context.text(),
            diagnostics: context
                .diagnostics()
                .iter()
                .map(DiagnosticDto::from)
                .collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{DocumentSummaryDto, ProfileSummaryDto, RenderedContextDto, RenderedDocumentDto};
    use domain::{
        Diagnostic, DocumentKind, DocumentSummary, ProfileSummary, RenderedContext,
        RenderedDocument,
    };

    #[test]
    fn serializes_document_summary_fields_and_lowercase_kind() {
        let summary = DocumentSummary::new((
            7,
            "guide".to_string(),
            "Guide".to_string(),
            DocumentKind::Instruction,
            true,
            10,
            11,
        ));

        let value = serde_json::to_value(DocumentSummaryDto::from(&summary)).unwrap();

        assert_eq!(
            value,
            serde_json::json!({
                "id": 7,
                "slug": "guide",
                "title": "Guide",
                "kind": "instruction",
                "enabled": true,
                "created_at": 10,
                "updated_at": 11,
            })
        );
    }

    #[test]
    fn serializes_profile_summary_fields() {
        let summary = ProfileSummary::new((
            3,
            "coding".to_string(),
            vec!["guide".to_string(), "plan".to_string()],
            12,
            13,
        ));

        let value = serde_json::to_value(ProfileSummaryDto::from(&summary)).unwrap();

        assert_eq!(
            value,
            serde_json::json!({
                "id": 3,
                "name": "coding",
                "document_slugs": ["guide", "plan"],
                "created_at": 12,
                "updated_at": 13,
            })
        );
    }

    #[test]
    fn serializes_rendered_document_id_position_and_lowercase_kind() {
        let document = RenderedDocument::new((
            9,
            "plan".to_string(),
            "Plan".to_string(),
            DocumentKind::Plan,
            "body".to_string(),
            2,
        ));

        let value = serde_json::to_value(RenderedDocumentDto::from(&document)).unwrap();

        assert_eq!(
            value,
            serde_json::json!({
                "id": 9,
                "slug": "plan",
                "title": "Plan",
                "kind": "plan",
                "body": "body",
                "position": 2,
            })
        );
    }

    #[test]
    fn serializes_context_and_diagnostics_with_expected_fields() {
        let context = RenderedContext::new((
            Some("coding".to_string()),
            vec![RenderedDocument::new((
                9,
                "plan".to_string(),
                "Plan".to_string(),
                DocumentKind::Spec,
                "body".to_string(),
                2,
            ))],
            "context text".to_string(),
            vec![Diagnostic::new("missing", "database is unavailable")],
        ));

        let value = serde_json::to_value(RenderedContextDto::from(&context)).unwrap();

        assert_eq!(
            value,
            serde_json::json!({
                "profile": "coding",
                "documents": [{
                    "id": 9,
                    "slug": "plan",
                    "title": "Plan",
                    "kind": "spec",
                    "body": "body",
                    "position": 2,
                }],
                "text": "context text",
                "diagnostics": [{
                    "code": "missing",
                    "message": "database is unavailable",
                }],
            })
        );
    }

    #[test]
    fn serializes_empty_context_collections() {
        let context = RenderedContext::new((None, Vec::new(), String::new(), Vec::new()));

        let value = serde_json::to_value(RenderedContextDto::from(&context)).unwrap();

        assert_eq!(
            value,
            serde_json::json!({
                "profile": null,
                "documents": [],
                "text": "",
                "diagnostics": [],
            })
        );
    }
}
