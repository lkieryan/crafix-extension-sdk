//! Core (non-component) WASM ABI helpers.
//!
//! Most extension types should use the Component Model bindings under `crate::component`.
//! This module exists for legacy/core WASM extensions that import `crafix_host` directly.

pub mod guest;
pub mod host;
