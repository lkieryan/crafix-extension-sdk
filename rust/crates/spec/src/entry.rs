use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ExtensionEntryRef {
    pub extension_id: String,
    pub entry_id: String,
}

impl ExtensionEntryRef {
    pub fn new(extension_id: impl Into<String>, entry_id: impl Into<String>) -> Self {
        Self {
            extension_id: extension_id.into(),
            entry_id: entry_id.into(),
        }
    }
}

impl std::fmt::Display for ExtensionEntryRef {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.extension_id, self.entry_id)
    }
}
