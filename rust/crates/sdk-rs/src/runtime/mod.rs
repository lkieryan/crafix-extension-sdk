//! Host-provided runtime capabilities for extensions.
//!
//! This module exposes safe/ergonomic wrappers around host functions (network, settings,
//! secrets, process execution) and is intended to be used by extension entrypoints.

pub mod error;

#[cfg(any(target_arch = "wasm32", test))]
pub mod context;

#[cfg(target_arch = "wasm32")]
pub mod download;

#[cfg(target_arch = "wasm32")]
pub mod http;

#[cfg(target_arch = "wasm32")]
pub mod log;

#[cfg(target_arch = "wasm32")]
pub mod process;

#[cfg(target_arch = "wasm32")]
pub mod secrets;

#[cfg(target_arch = "wasm32")]
pub mod settings;

#[cfg(target_arch = "wasm32")]
pub(crate) mod sys;
