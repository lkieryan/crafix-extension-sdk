use serde::{Deserialize, Serialize};

use super::capabilities::{Capabilities, CapabilityEvidence};
use super::common::{KeyValue, ProviderError};
use super::credentials::{AccountSummary, CredentialEnvelope};
use super::library::LibrarySyncPolicy;
use super::forms::PublicField;

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigurationDraft {
    pub display_name: String,
    pub enabled: bool,
    pub public_config: String,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicForm {
    pub fields: Vec<PublicField>,
    pub public_config: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AccessScope {
    SourceShared,
    UserPrivate,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CatalogScope {
    SharedDomain,
    InstancePrivate,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Definition {
    pub contribution_id: String,
    pub provider_domain: String,
    pub display_name: String,
    pub description: Option<String>,
    pub version: String,
    pub supports_multi_instance: bool,
    pub catalog_scope: CatalogScope,
    pub access_scope: AccessScope,
    pub setup_schema_version: u32,
    pub icon_ref: Option<String>,
    pub icon_svg: Option<String>,
    pub strings: Vec<KeyValue>,
    pub capabilities: Capabilities,
    pub supports_setup: bool,
    pub credential_operations: Vec<CredentialOperation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CredentialOperation {
    Validate,
    ValidateCurrent,
    Refresh,
    Revoke,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceConfig {
    pub instance_id: String,
    pub contribution_id: String,
    pub public_config: String,
    pub account: Option<AccountSummary>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExistingInstance {
    pub instance_id: String,
    pub public_config: String,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PrepareRequest {
    pub candidate: InstanceConfig,
    pub previous: Option<InstanceConfig>,
    pub peers: Vec<ExistingInstance>,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreparedConfiguration {
    pub public_config: String,
    pub capability_evidence: CapabilityEvidence,
}

#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceSnapshot {
    pub config: InstanceConfig,
    pub configuration_revision: String,
    pub credential: Option<CredentialEnvelope>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeState {
    Unknown,
    Loading,
    Ready,
    Degraded,
    Offline,
    AuthRequired,
    Disabled,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatusDetail {
    pub code: String,
    pub title: String,
    pub message: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeHealth {
    pub state: RuntimeState,
    pub message: Option<String>,
    pub error: Option<ProviderError>,
    pub status_code: Option<String>,
    pub status_details: Vec<StatusDetail>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuntimeDescriptor {
    pub capability_evidence: CapabilityEvidence,
    pub sync_policy: LibrarySyncPolicy,
    pub health: RuntimeHealth,
}
