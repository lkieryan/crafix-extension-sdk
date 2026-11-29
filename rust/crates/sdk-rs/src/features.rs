//! Feature composition notes.
//!
//! Cargo features are additive and unified across the dependency graph.
//! That means when building a workspace that contains multiple extension crates (each depending
//! on `extension-sdk` with different `component-*` features), Cargo may enable several entrypoint
//! features at once for `extension-sdk`.
//!
//! This crate is designed to compile in that configuration.
//!
//! Recommendation for extension authors:
//! - Each extension binary should enable exactly one `component-*` entrypoint feature.
//! - Each extension binary should use exactly one corresponding `register_*_extension!` macro.
