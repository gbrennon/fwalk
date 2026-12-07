use serde::Serialize;

pub type ProfileSummaryParts = (i64, String, Vec<String>, i64, i64);

#[derive(Clone, Debug, Serialize)]
pub struct ProfileSummary {
    id: i64,
    name: String,
    document_slugs: Vec<String>,
    created_at: i64,
    updated_at: i64,
}

impl ProfileSummary {
    pub fn new(parts: ProfileSummaryParts) -> Self {
        let (id, name, document_slugs, created_at, updated_at) = parts;
        Self {
            id,
            name,
            document_slugs,
            created_at,
            updated_at,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn id(&self) -> i64 {
        self.id
    }

    pub fn document_slugs(&self) -> &[String] {
        &self.document_slugs
    }

    pub fn timestamps(&self) -> (i64, i64) {
        (self.created_at, self.updated_at)
    }
}
