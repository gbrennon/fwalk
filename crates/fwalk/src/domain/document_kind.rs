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
