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

#[cfg(test)]
mod tests {
    use super::ProfileSummary;

    #[test]
    fn exposes_profile_identity_memberships_and_timestamps() {
        let summary = ProfileSummary::new((
            3,
            "coding".to_string(),
            vec!["guide".to_string(), "plan".to_string()],
            12,
            13,
        ));

        assert_eq!(summary.id(), 3);
        assert_eq!(summary.name(), "coding");
        assert_eq!(summary.document_slugs(), ["guide", "plan"]);
        assert_eq!(summary.timestamps(), (12, 13));
    }
}
