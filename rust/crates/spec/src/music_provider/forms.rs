use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FieldOption {
    pub value: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PublicFieldKind {
    Text,
    Boolean,
    Select(Vec<FieldOption>),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicField {
    pub pointer: String,
    pub label: String,
    pub kind: PublicFieldKind,
    pub required: bool,
    pub placeholder: Option<String>,
}
