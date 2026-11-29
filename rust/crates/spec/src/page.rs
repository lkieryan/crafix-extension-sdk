use std::collections::BTreeMap;

#[cfg(feature = "codegen")]
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
#[cfg(feature = "codegen")]
use ts_rs::TS;

pub const PAGE_PROTOCOL_VERSION: u32 = 2;
pub const PAGE_ACTION_ICONS_API: semver::Version = semver::Version::new(2, 1, 0);
pub const PAGE_CHANNEL: &str = "crafyx.extension.page";
pub const PAGE_EVENT: &str = "crafyx.extension.page.event";
pub const MAX_PAGE_MESSAGE_BYTES: usize = 256 * 1024;

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NativeCatalog {
    pub abi_version: u32,
    pub platform: String,
    pub components: BTreeMap<String, u32>,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageEnvironment {
    pub revision: u32,
    pub color_scheme: ColorScheme,
    pub theme: BTreeMap<String, String>,
    pub typography: Typography,
    pub locale: String,
    pub direction: TextDirection,
    pub text_scale: f64,
    pub reduced_motion: bool,
    pub viewport: Viewport,
    pub native_catalog: NativeCatalog,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ColorScheme {
    Light,
    Dark,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextDirection {
    Ltr,
    Rtl,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Typography {
    pub font_family: String,
    pub monospace_family: String,
    pub font_size: f64,
    pub line_height: f64,
    pub resources: Vec<FontResource>,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FontResource {
    pub family: String,
    pub handle: String,
    pub weight: u16,
    pub style: String,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Viewport {
    pub width: f64,
    pub height: f64,
    pub insets: Insets,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Insets {
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
    pub left: f64,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfigurationDraft {
    #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 256)))]
    pub display_name: String,
    pub enabled: bool,
    pub public_config: std::collections::BTreeMap<String, serde_json::Value>,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ConfigurationState {
    pub sequence: u32,
    pub revision: String,
    pub mode: ConfigurationMode,
    pub display_name: String,
    pub enabled: bool,
    pub public_config: serde_json::Value,
    pub account_label: Option<String>,
    pub can_reuse_saved_credential: bool,
    pub phase: ConfigurationPhase,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConfigurationMode {
    Create,
    Edit,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[serde(deny_unknown_fields)]
pub enum ConfigurationPhase {
    Editing,
    Authorizing { step: AuthorizationStep },
    Committing { operation_id: String },
    Committed { receipt: CommitReceipt },
    Closed { reason: CloseReason },
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[serde(deny_unknown_fields)]
pub enum AuthorizationStep {
    Input {
        data: serde_json::Value,
    },
    External {
        url: Option<String>,
        device_code: Option<String>,
        qr_payload: Option<String>,
        expires_at: Option<String>,
    },
    Progress {
        message: String,
        retry_after_ms: Option<u32>,
    },
    Ready {
        account_label: Option<String>,
    },
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CommitReceipt {
    pub operation_id: String,
    pub revision: String,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CloseReason {
    Cancelled,
    Completed,
    Expired,
    Revoked,
    Replaced,
    HostClosed,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageError {
    pub code: PageErrorCode,
    pub message: String,
    pub fields: BTreeMap<String, String>,
    pub operation_id: Option<String>,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageErrorCode {
    InvalidInput,
    Conflict,
    Unauthorized,
    Unsupported,
    Expired,
    Busy,
    Unavailable,
    OutcomeUnknown,
    Internal,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageBootstrap {
    pub protocol_version: u32,
    #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 128)))]
    pub page_id: String,
    pub package_digest: String,
    pub environment: PageEnvironment,
    pub configuration: ConfigurationState,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageRequest {
    #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 128)))]
    pub page_id: String,
    #[cfg_attr(feature = "codegen", schemars(range(min = 1)))]
    pub request_id: u32,
    pub command: PageCommand,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[serde(deny_unknown_fields)]
pub enum PageCommand {
    Refresh,
    Detach,
    CancelAuthorization {
        #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 128)))]
        expected_revision: String,
    },
    Commit {
        #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 128)))]
        expected_revision: String,
        draft: ConfigurationDraft,
    },
    Authorize {
        #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 128)))]
        expected_revision: String,
        draft: ConfigurationDraft,
    },
    Submit {
        #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 128)))]
        expected_revision: String,
        input: serde_json::Value,
    },
    OpenAuthorization,
    SetActions {
        #[cfg_attr(feature = "codegen", schemars(range(min = 1)))]
        actions_revision: u32,
        #[cfg_attr(feature = "codegen", schemars(length(max = 8)))]
        actions: Vec<PageAction>,
    },
    SetDirty {
        dirty: bool,
    },
    RequestClose,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageAction {
    #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 64)))]
    pub id: String,
    #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 128)))]
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "codegen", ts(optional))]
    pub icon: Option<PageActionIcon>,
    pub enabled: bool,
    pub primary: bool,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PageActionIcon {
    Key,
    Check,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageResponse {
    #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 128)))]
    pub page_id: String,
    #[cfg_attr(feature = "codegen", schemars(range(min = 1)))]
    pub request_id: u32,
    pub result: PageResult,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[serde(deny_unknown_fields)]
pub enum PageResult {
    Snapshot {
        environment: PageEnvironment,
        configuration: ConfigurationState,
    },
    State {
        state: ConfigurationState,
    },
    Accepted,
    Closed {
        reason: CloseReason,
    },
    Error {
        error: PageError,
    },
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageEvent {
    #[cfg_attr(feature = "codegen", schemars(length(min = 1, max = 128)))]
    pub page_id: String,
    pub event: PageEventData,
}

#[cfg_attr(feature = "codegen", derive(JsonSchema, TS))]
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
#[serde(deny_unknown_fields)]
pub enum PageEventData {
    Environment {
        environment: PageEnvironment,
    },
    Configuration {
        state: ConfigurationState,
    },
    Action {
        actions_revision: u32,
        action_id: String,
    },
    Closed {
        reason: CloseReason,
    },
}

#[derive(Debug, thiserror::Error)]
pub enum PageRequestError {
    #[error("page request exceeds the message size limit")]
    TooLarge,
    #[error("invalid page request JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid page request field: {0}")]
    InvalidField(&'static str),
}

impl PageRequest {
    pub fn parse(bytes: &[u8]) -> Result<Self, PageRequestError> {
        if bytes.len() > MAX_PAGE_MESSAGE_BYTES {
            return Err(PageRequestError::TooLarge);
        }
        let request: Self = serde_json::from_slice(bytes)?;
        let value: serde_json::Value = serde_json::from_slice(bytes)?;
        validate_depth(&value, 0)?;
        string_length(&request.page_id, 128, "page_id")?;
        if request.request_id == 0 {
            return Err(PageRequestError::InvalidField("request_id"));
        }
        match &request.command {
            PageCommand::Commit { expected_revision, draft }
            | PageCommand::Authorize { expected_revision, draft } => {
                string_length(expected_revision, 128, "expected_revision")?;
                string_length(&draft.display_name, 256, "display_name")?;
            }
            PageCommand::Submit { expected_revision, .. } | PageCommand::CancelAuthorization { expected_revision } => {
                string_length(expected_revision, 128, "expected_revision")?;
            }
            _ => {}
        }
        if let PageCommand::SetActions {
            actions,
            actions_revision,
        } = &request.command
        {
            if *actions_revision == 0 {
                return Err(PageRequestError::InvalidField("actions_revision"));
            }
            if actions.len() > 8 {
                return Err(PageRequestError::InvalidField("actions"));
            }
            let mut ids = std::collections::BTreeSet::new();
            for action in actions {
                string_length(&action.id, 64, "actions.id")?;
                string_length(&action.label, 128, "actions.label")?;
                if !ids.insert(&action.id) {
                    return Err(PageRequestError::InvalidField("actions.id"));
                }
            }
        }
        Ok(request)
    }
}

fn string_length(value: &str, max: usize, field: &'static str) -> Result<(), PageRequestError> {
    let length = value.chars().count();
    if length == 0 || length > max {
        return Err(PageRequestError::InvalidField(field));
    }
    Ok(())
}

fn validate_depth(value: &serde_json::Value, depth: usize) -> Result<(), PageRequestError> {
    if depth > 32 {
        return Err(PageRequestError::InvalidField("nesting"));
    }
    match value {
        serde_json::Value::Array(items) => {
            for item in items {
                validate_depth(item, depth + 1)?;
            }
        }
        serde_json::Value::Object(items) => {
            for item in items.values() {
                validate_depth(item, depth + 1)?;
            }
        }
        _ => {}
    }
    Ok(())
}
