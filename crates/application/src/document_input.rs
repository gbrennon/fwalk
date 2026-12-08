use domain::DocumentKind;

pub struct DocumentInput {
    kind: DocumentKind,
    slug: String,
    title: String,
    body: String,
}

impl DocumentInput {
    pub fn new(kind: DocumentKind, slug: String, title: String, body: String) -> Self {
        Self {
            kind,
            slug,
            title,
            body,
        }
    }

    pub fn kind(&self) -> &DocumentKind {
        &self.kind
    }

    pub fn slug(&self) -> &str {
        &self.slug
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn body(&self) -> &str {
        &self.body
    }
}
