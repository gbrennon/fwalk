use super::DocumentKind;

pub type RenderedDocumentParts = (i64, String, String, DocumentKind, String, i64);

#[derive(Clone, Debug)]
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

    pub fn id(&self) -> i64 {
        self.id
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

    pub fn position(&self) -> i64 {
        self.position
    }
}

#[cfg(test)]
mod tests {
    use super::RenderedDocument;
    use crate::DocumentKind;

    #[test]
    fn exposes_rendered_document_metadata() {
        let document = RenderedDocument::new((
            9,
            "plan".to_string(),
            "Plan".to_string(),
            DocumentKind::Plan,
            "body".to_string(),
            2,
        ));

        assert_eq!(document.id(), 9);
        assert_eq!(document.slug(), "plan");
        assert_eq!(document.title(), "Plan");
        assert_eq!(document.kind(), &DocumentKind::Plan);
        assert_eq!(document.body(), "body");
        assert_eq!(document.position(), 2);
    }
}
