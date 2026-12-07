use serde::{Deserialize, Serialize};
use std::fmt::{Display, Formatter};
use std::str::FromStr;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DocumentKind {
    Instruction,
    Spec,
    Plan,
}

impl DocumentKind {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            Self::Instruction => "instruction",
            Self::Spec => "spec",
            Self::Plan => "plan",
        }
    }
}

impl Display for DocumentKind {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

impl FromStr for DocumentKind {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "instruction" => Ok(Self::Instruction),
            "spec" => Ok(Self::Spec),
            "plan" => Ok(Self::Plan),
            _ => Err(format!(
                "unknown document kind '{value}'; use instruction, spec, or plan"
            )),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentSummary {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub kind: DocumentKind,
    pub enabled: bool,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct ProfileSummary {
    pub id: i64,
    pub name: String,
    pub document_slugs: Vec<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Diagnostic {
    pub code: String,
    pub message: String,
}

impl Diagnostic {
    pub(crate) fn new(code: &str, message: impl Into<String>) -> Self {
        Self {
            code: code.to_string(),
            message: message.into(),
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct RenderedDocument {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub kind: DocumentKind,
    pub body: String,
    pub position: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct RenderedContext {
    pub profile: Option<String>,
    pub documents: Vec<RenderedDocument>,
    pub text: String,
    pub diagnostics: Vec<Diagnostic>,
}

impl RenderedContext {
    pub(crate) fn empty(profile: Option<String>) -> Self {
        Self {
            profile,
            documents: Vec::new(),
            text: String::new(),
            diagnostics: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RenderBudget {
    pub max_bytes: usize,
}

impl RenderBudget {
    pub fn bytes(max_bytes: usize) -> Self {
        Self { max_bytes }
    }
}

impl Default for RenderBudget {
    fn default() -> Self {
        Self {
            max_bytes: 128 * 1024,
        }
    }
}
