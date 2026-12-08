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
    pub fn as_str(&self) -> &'static str {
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

#[cfg(test)]
mod tests {
    use super::DocumentKind;
    use std::str::FromStr;

    #[test]
    fn parses_each_supported_kind() {
        assert_eq!(
            DocumentKind::from_str("instruction"),
            Ok(DocumentKind::Instruction)
        );
        assert_eq!(DocumentKind::from_str("spec"), Ok(DocumentKind::Spec));
        assert_eq!(DocumentKind::from_str("plan"), Ok(DocumentKind::Plan));
    }

    #[test]
    fn rejects_unknown_kind_with_supported_values() {
        let error = DocumentKind::from_str("notes").expect_err("unknown kind must fail");

        assert!(error.contains("instruction"));
        assert!(error.contains("spec"));
        assert!(error.contains("plan"));
    }
}
