use serde::{Deserialize, Serialize};

use super::configuration::{ConfigurationDraft, InstanceConfig};
use super::credentials::{AccountSummary, AuthArtifact};
use super::forms::FieldOption;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupFieldKind {
    Text,
    Password,
    Boolean,
    Select,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupFieldValue {
    Text(String),
    Boolean(bool),
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupField {
    pub key: String,
    pub label: String,
    pub kind: SetupFieldKind,
    pub required: bool,
    pub placeholder: Option<String>,
    pub initial_value: Option<SetupFieldValue>,
    pub options: Vec<FieldOption>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupForm {
    pub title: String,
    pub fields: Vec<SetupField>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupExternal {
    pub title: String,
    pub url: Option<String>,
    pub device_code: Option<String>,
    pub qr_payload: Option<String>,
    pub expires_at_ms: Option<i64>,
    pub poll_after_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupProgress {
    pub message: String,
    pub retry_after_ms: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupReady {
    pub title: String,
    pub account: Option<AccountSummary>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupStep {
    Form(SetupForm),
    External(SetupExternal),
    Progress(SetupProgress),
    Ready(SetupReady),
    Finish(Option<AccountSummary>),
    Abort(String),
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupView {
    pub revision: u64,
    pub step: SetupStep,
    pub created_at_ms: i64,
    pub expires_at_ms: Option<i64>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupBeginRequest {
    pub session_id: String,
    pub contribution_id: String,
    pub existing_instance: Option<InstanceConfig>,
    pub draft: ConfigurationDraft,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupSubmission {
    pub expected_revision: u64,
    pub secret_payload: Vec<u8>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupComplete {
    pub view: SetupView,
    pub display_name: Option<String>,
    pub public_config: String,
    pub artifact: Option<AuthArtifact>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SetupOutcome {
    Continue(SetupView),
    Complete(SetupComplete),
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupExternalRequest {
    pub method: String,
    pub path: String,
    pub content_type: Option<String>,
    pub body: Vec<u8>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetupExternalResponse {
    pub status: u16,
    pub content_type: String,
    pub body: Vec<u8>,
}
