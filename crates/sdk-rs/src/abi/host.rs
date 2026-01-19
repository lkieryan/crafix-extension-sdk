/// Host functions available to core WASM extensions.
///
/// Component extensions use the typed WIT interface under `crate::entrypoints::*`
/// and access host capabilities via `crate::runtime::*`.
/// This module exists for legacy/core WASM extensions that import `crafix_host` directly.

/// Log levels expected by the host-side sandbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum LogLevel {
    Trace = 0,
    Debug = 1,
    Info = 2,
    Warn = 3,
    Error = 4,
}

#[cfg(target_arch = "wasm32")]
#[link(wasm_import_module = "crafix_host")]
unsafe extern "C" {
    fn log(level: u32, ptr: u32, len: u32);
}

#[cfg(target_arch = "wasm32")]
pub fn log_str(level: LogLevel, message: &str) {
    unsafe { log(level as u32, message.as_ptr() as u32, message.len() as u32) }
}

#[cfg(not(target_arch = "wasm32"))]
pub fn log_str(_level: LogLevel, _message: &str) {
    // No-op for native targets (the host provides this import only in wasm).
}
