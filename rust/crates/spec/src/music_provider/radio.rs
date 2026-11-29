use serde::{Deserialize, Serialize};

use super::credentials::{AuthArtifact, CredentialReplacement};
use super::host::HttpHeader;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadioEntryInput {
    pub entry_id: Option<String>,
    pub name: String,
    pub stream_url: String,
    pub artwork_url: Option<String>,
    pub headers: Vec<HttpHeader>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RadioMutation {
    Upsert(RadioEntryInput),
    Delete(String),
    ImportM3u(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadioImportFailure {
    pub line: u64,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadioMutationReceipt {
    pub affected_entry_ids: Vec<String>,
    pub rejected_entries: Vec<RadioImportFailure>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RadioMutationPlan {
    pub replacement: CredentialReplacement,
    pub receipt: RadioMutationReceipt,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FirstRadioSave {
    pub public_config: String,
    pub artifact: AuthArtifact,
    pub receipt: RadioMutationReceipt,
}
