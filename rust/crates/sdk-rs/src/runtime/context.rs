#[cfg(target_arch = "wasm32")]
use crate::runtime::error::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GrantedCapability {
    pub kind: String,
    pub host: Option<String>,
    pub program: Option<String>,
    pub scope: Option<String>,
    pub provider: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeLimits {
    pub max_memory_bytes: u64,
    pub max_table_elements: u32,
    pub max_instances: u32,
    pub fuel_per_call: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionPublisher {
    pub id: Option<String>,
    pub display_name: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApiStability {
    Stable,
    Proposal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExtensionRuntimeKind {
    WasmComponent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionApiSurface {
    pub stability: ApiStability,
    pub enabled_proposals: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionContext {
    pub extension_id: String,
    pub extension_version: Option<String>,
    pub publisher_id: Option<String>,
    pub publisher_display_name: Option<String>,
    pub publisher: ExtensionPublisher,
    pub extension_kinds: Vec<String>,
    pub primary_extension_kind: Option<String>,
    pub entry_contract: Option<String>,
    pub host_kind: Option<String>,
    pub platform: Option<String>,
    pub running_location: Option<String>,
    pub extension_uri: String,
    pub extension_path: String,
    pub extension_dir: String,
    pub work_dir: String,
    pub storage_uri: String,
    pub global_storage_uri: String,
    pub log_uri: String,
    pub data_dir: String,
    pub cache_dir: String,
    pub logs_dir: String,
    pub temp_dir: String,
    pub global_state_dir: String,
    pub server_state_dir: String,
    pub library_state_dir: String,
    pub user_state_dir: Option<String>,
    pub activation_reason: Option<String>,
    pub call_id: Option<String>,
    pub granted_capabilities: Vec<GrantedCapability>,
    pub runtime_limits: RuntimeLimits,
    pub extension_runtime: ExtensionRuntimeKind,
    pub api_surface: ExtensionApiSurface,
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct ExtensionContextParts {
    extension_id: String,
    extension_version: Option<String>,
    publisher_id: Option<String>,
    publisher_display_name: Option<String>,
    extension_kinds: Vec<String>,
    primary_extension_kind: Option<String>,
    entry_contract: Option<String>,
    host_kind: Option<String>,
    platform: Option<String>,
    running_location: Option<String>,
    extension_uri: String,
    extension_path: String,
    extension_dir: String,
    work_dir: String,
    storage_uri: String,
    global_storage_uri: String,
    log_uri: String,
    data_dir: String,
    cache_dir: String,
    logs_dir: String,
    temp_dir: String,
    global_state_dir: String,
    server_state_dir: String,
    library_state_dir: String,
    user_state_dir: Option<String>,
    activation_reason: Option<String>,
    call_id: Option<String>,
    granted_capabilities: Vec<GrantedCapability>,
    runtime_limits: RuntimeLimits,
    extension_runtime: ExtensionRuntimeKind,
    api_surface: ExtensionApiSurface,
}

impl ExtensionContext {
    fn from_parts(parts: ExtensionContextParts) -> Self {
        Self {
            extension_id: parts.extension_id,
            extension_version: parts.extension_version,
            publisher_id: parts.publisher_id.clone(),
            publisher_display_name: parts.publisher_display_name.clone(),
            publisher: ExtensionPublisher {
                id: parts.publisher_id,
                display_name: parts.publisher_display_name,
            },
            extension_kinds: parts.extension_kinds,
            primary_extension_kind: parts.primary_extension_kind,
            entry_contract: parts.entry_contract,
            host_kind: parts.host_kind,
            platform: parts.platform,
            running_location: parts.running_location,
            extension_uri: parts.extension_uri,
            extension_path: parts.extension_path,
            extension_dir: parts.extension_dir,
            work_dir: parts.work_dir,
            storage_uri: parts.storage_uri,
            global_storage_uri: parts.global_storage_uri,
            log_uri: parts.log_uri,
            data_dir: parts.data_dir,
            cache_dir: parts.cache_dir,
            logs_dir: parts.logs_dir,
            temp_dir: parts.temp_dir,
            global_state_dir: parts.global_state_dir,
            server_state_dir: parts.server_state_dir,
            library_state_dir: parts.library_state_dir,
            user_state_dir: parts.user_state_dir,
            activation_reason: parts.activation_reason,
            call_id: parts.call_id,
            granted_capabilities: parts.granted_capabilities,
            runtime_limits: parts.runtime_limits,
            extension_runtime: parts.extension_runtime,
            api_surface: parts.api_surface,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<crate::runtime::sys::ExtensionCapability> for GrantedCapability {
    fn from(value: crate::runtime::sys::ExtensionCapability) -> Self {
        Self {
            kind: value.kind,
            host: value.host,
            program: value.program,
            scope: value.scope,
            provider: value.provider,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<crate::runtime::sys::ApiStability> for ApiStability {
    fn from(value: crate::runtime::sys::ApiStability) -> Self {
        match value {
            crate::runtime::sys::ApiStability::Stable => Self::Stable,
            crate::runtime::sys::ApiStability::Proposal => Self::Proposal,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<crate::runtime::sys::ExtensionRuntime> for ExtensionRuntimeKind {
    fn from(value: crate::runtime::sys::ExtensionRuntime) -> Self {
        match value {
            crate::runtime::sys::ExtensionRuntime::WasmComponent => Self::WasmComponent,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<crate::runtime::sys::ExtensionContext> for ExtensionContext {
    fn from(value: crate::runtime::sys::ExtensionContext) -> Self {
        let raw_runtime_limits = value.runtime_limits;
        let runtime_limits = RuntimeLimits {
            max_memory_bytes: raw_runtime_limits.max_memory_bytes,
            max_table_elements: raw_runtime_limits.max_table_elements,
            max_instances: raw_runtime_limits.max_instances,
            fuel_per_call: raw_runtime_limits.fuel_per_call,
        };
        let api_surface = ExtensionApiSurface {
            stability: value.api_surface.stability.into(),
            enabled_proposals: value.api_surface.enabled_proposals,
        };

        Self::from_parts(ExtensionContextParts {
            extension_id: value.extension_id,
            extension_version: value.extension_version,
            publisher_id: value.publisher_id,
            publisher_display_name: value.publisher_display_name,
            extension_kinds: value.extension_kinds,
            primary_extension_kind: value.primary_extension_kind,
            entry_contract: value.entry_contract,
            host_kind: value.host_kind,
            platform: value.platform,
            running_location: value.running_location,
            extension_uri: value.extension_uri,
            extension_path: value.extension_path,
            extension_dir: value.extension_dir,
            work_dir: value.work_dir,
            storage_uri: value.storage_uri,
            global_storage_uri: value.global_storage_uri,
            log_uri: value.log_uri,
            data_dir: value.data_dir,
            cache_dir: value.cache_dir,
            logs_dir: value.logs_dir,
            temp_dir: value.temp_dir,
            global_state_dir: value.global_state_dir,
            server_state_dir: value.server_state_dir,
            library_state_dir: value.library_state_dir,
            user_state_dir: value.user_state_dir,
            activation_reason: value.activation_reason,
            call_id: value.call_id,
            granted_capabilities: value
                .granted_capabilities
                .into_iter()
                .map(Into::into)
                .collect(),
            runtime_limits,
            extension_runtime: value.extension_runtime.into(),
            api_surface,
        })
    }
}

#[cfg(target_arch = "wasm32")]
pub fn current() -> Result<ExtensionContext> {
    Ok(crate::runtime::sys::extension_context().into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_parts_preserves_host_supplied_context_paths() {
        let context = ExtensionContext::from_parts(ExtensionContextParts {
            extension_id: "app.crafix.example".to_string(),
            extension_version: Some("1.2.3".to_string()),
            publisher_id: Some("crafix".to_string()),
            publisher_display_name: Some("Crafix".to_string()),
            extension_kinds: vec!["workspace".to_string(), "service".to_string()],
            primary_extension_kind: Some("workspace".to_string()),
            entry_contract: Some("audio_provider_component".to_string()),
            host_kind: Some("server".to_string()),
            platform: Some("macos".to_string()),
            running_location: Some("host:server".to_string()),
            extension_uri: "file:///extensions/example".to_string(),
            extension_path: "/extensions/example".to_string(),
            extension_dir: "/runtime/extensions/example".to_string(),
            work_dir: "/runtime/work/example".to_string(),
            storage_uri: "file:///storage/example".to_string(),
            global_storage_uri: "file:///global-storage/example".to_string(),
            log_uri: "file:///logs/example".to_string(),
            data_dir: "/runtime/data/example".to_string(),
            cache_dir: "/runtime/cache/example".to_string(),
            logs_dir: "/runtime/logs/example".to_string(),
            temp_dir: "/runtime/tmp/example".to_string(),
            global_state_dir: "/runtime/global-state/example".to_string(),
            server_state_dir: "/runtime/server-state/example".to_string(),
            library_state_dir: "/runtime/library-state/example".to_string(),
            user_state_dir: Some("/runtime/user-state/example".to_string()),
            activation_reason: Some("startup".to_string()),
            call_id: Some("call-1".to_string()),
            granted_capabilities: vec![GrantedCapability {
                kind: "network".to_string(),
                host: Some("example.com".to_string()),
                program: None,
                scope: None,
                provider: None,
            }],
            runtime_limits: RuntimeLimits {
                max_memory_bytes: 1,
                max_table_elements: 2,
                max_instances: 3,
                fuel_per_call: 4,
            },
            extension_runtime: ExtensionRuntimeKind::WasmComponent,
            api_surface: ExtensionApiSurface {
                stability: ApiStability::Stable,
                enabled_proposals: vec!["extensionRuntime".to_string()],
            },
        });

        assert_eq!(context.extension_path, "/extensions/example");
        assert_eq!(context.extension_dir, "/runtime/extensions/example");
        assert_eq!(context.primary_extension_kind.as_deref(), Some("workspace"));
        assert_eq!(
            context.entry_contract.as_deref(),
            Some("audio_provider_component")
        );
        assert_eq!(
            context.user_state_dir.as_deref(),
            Some("/runtime/user-state/example")
        );
    }
}
