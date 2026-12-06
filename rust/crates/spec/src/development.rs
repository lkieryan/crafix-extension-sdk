use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DEVELOPMENT_PROTOCOL_VERSION: u32 = 1;
pub const DEVELOPMENT_ENDPOINT: &str = "/v1/extension-development";

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentHandshake {
    pub protocol_version: u32,
    pub manifest_schema: u32,
    pub page_protocol: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scene_protocol: Option<u32>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentPackage {
    pub package_digest: String,
    pub checksums_base64: String,
    pub files: BTreeMap<String, String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentReceipt {
    pub session_id: String,
    pub package_digest: String,
    pub configuration_page_opened: bool,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub playback_scene_opened: bool,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentEvents {
    pub session_id: String,
    pub next_cursor: u32,
    pub state: DevelopmentSessionState,
    pub events: Vec<DevelopmentEvent>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DevelopmentSessionState {
    Active,
    Closed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentEvent {
    pub sequence: u32,
    pub level: DevelopmentLogLevel,
    pub source: DevelopmentLogSource,
    pub message: String,
    pub location: Option<DevelopmentSourceLocation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DevelopmentLogLevel {
    Debug,
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DevelopmentLogSource {
    Host,
    Core,
    Page,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DevelopmentSourceLocation {
    pub file: String,
    pub line: u32,
    pub column: Option<u32>,
}
