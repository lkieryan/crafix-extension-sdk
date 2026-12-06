#[cfg(feature = "codegen")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
#[cfg(feature = "codegen")]
use ts_rs::TS;

use crate::page::{
    CloseReason, MAX_PAGE_MESSAGE_BYTES, PageEnvironment, PageError, PageRequestError,
};

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiSurfaceBootstrap {
    pub protocol_version: u32,
    #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 128)))]
    pub page_id: String,
    pub package_digest: String,
    pub environment: PageEnvironment,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiSurfaceRequest {
    #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 128)))]
    pub page_id: String,
    #[cfg_attr(feature = "codegen", schemars(range(min = 1)))]
    pub request_id: u32,
    pub command: UiSurfaceCommand,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UiSurfaceCommand {
    Refresh {},
    Detach {},
    RequestClose {},
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiSurfaceResponse {
    #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 128)))]
    pub page_id: String,
    #[cfg_attr(feature = "codegen", schemars(range(min = 1)))]
    pub request_id: u32,
    pub result: UiSurfaceResult,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UiSurfaceResult {
    Snapshot { environment: PageEnvironment },
    Accepted {},
    Closed { reason: CloseReason },
    Error { error: PageError },
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UiSurfaceEvent {
    #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 128)))]
    pub page_id: String,
    pub event: UiSurfaceEventData,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum UiSurfaceEventData {
    Environment { environment: PageEnvironment },
    Closed { reason: CloseReason },
}

impl UiSurfaceRequest {
    pub fn parse(bytes: &[u8]) -> Result<Self, PageRequestError> {
        if bytes.len() > MAX_PAGE_MESSAGE_BYTES {
            return Err(PageRequestError::TooLarge);
        }
        let request: Self = serde_json::from_slice(bytes)?;
        if request.page_id.is_empty() || request.page_id.chars().count() > 128 {
            return Err(PageRequestError::InvalidField("page_id"));
        }
        if request.request_id == 0 {
            return Err(PageRequestError::InvalidField("request_id"));
        }
        Ok(request)
    }
}
