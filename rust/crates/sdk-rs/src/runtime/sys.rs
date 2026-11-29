//! Low-level host bindings for Component Model extensions.
//!
//! This module is an internal implementation detail. Use `crate::runtime::*` helpers instead.

#[cfg(target_arch = "wasm32")]
mod wit {
    wit_bindgen::generate!({
        world: "host-bindings",
        path: "wit/v0.1.3",
    });
}

#[cfg(target_arch = "wasm32")]
pub(crate) mod bindings {
    pub use super::wit::crafix::extension::host::*;
}

#[cfg(target_arch = "wasm32")]
pub use bindings::{
    ApiStability, ApiSurface, DownloadRequest, DownloadResponse, ExtensionCapability,
    ExtensionContext, ExtensionRuntime, HttpMethod, HttpRequest, HttpResponse, ProcessExecResponse,
};

#[cfg(target_arch = "wasm32")]
pub(crate) use bindings::ProcessExecRequest;

#[cfg(target_arch = "wasm32")]
pub(crate) use bindings::LogLevel as HostLogLevel;

#[cfg(target_arch = "wasm32")]
pub(crate) fn host_log(level: HostLogLevel, message: &str) {
    bindings::log(level, message);
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn extension_context() -> ExtensionContext {
    bindings::get_extension_context()
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn http_fetch(request: HttpRequest) -> Result<HttpResponse, String> {
    bindings::http_fetch(&request)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn download_file(request: DownloadRequest) -> Result<DownloadResponse, String> {
    bindings::download_file(&request)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn process_exec(request: ProcessExecRequest) -> Result<ProcessExecResponse, String> {
    bindings::process_exec(&request)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn secrets_has(key: &str) -> Result<bool, String> {
    bindings::secrets_has(key)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn secrets_get(key: &str) -> Result<Option<Vec<u8>>, String> {
    bindings::secrets_get(key)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn secrets_set(key: &str, value: &[u8]) -> Result<(), String> {
    bindings::secrets_set(key, value)?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn secrets_delete(key: &str) -> Result<bool, String> {
    bindings::secrets_delete(key)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn secrets_list_keys() -> Result<Vec<String>, String> {
    bindings::secrets_list_keys()
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn settings_has(key: &str) -> Result<bool, String> {
    bindings::settings_has(key)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn settings_get(key: &str) -> Result<Option<String>, String> {
    bindings::settings_get(key)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn settings_set(key: &str, value: &str) -> Result<(), String> {
    bindings::settings_set(key, value)?;
    Ok(())
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn settings_delete(key: &str) -> Result<bool, String> {
    bindings::settings_delete(key)
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn settings_list_keys() -> Result<Vec<String>, String> {
    bindings::settings_list_keys()
}

#[cfg(target_arch = "wasm32")]
pub(crate) fn settings_revision() -> Result<u64, String> {
    bindings::settings_revision()
}
