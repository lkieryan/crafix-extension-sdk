use semver::Version;
use std::ops::RangeInclusive;

/// Current WASM API version for extensions.
///
/// This is the compatibility version for the guest↔host interface (WIT worlds / host imports),
/// and is intentionally decoupled from crate versions.
// NOTE: Keep this in sync with `wit/v0.1.0/`.
pub const WASM_API_VERSION: Version = Version::new(0, 1, 0);

/// Minimum supported WASM API version this host can run.
pub const MIN_WASM_API_VERSION: Version = WASM_API_VERSION;

/// Maximum supported WASM API version this host can run.
///
/// Typically equals `WASM_API_VERSION`.
pub const MAX_WASM_API_VERSION: Version = WASM_API_VERSION;

/// Supported WASM API version range for this repo build.
pub fn wasm_api_version_range() -> RangeInclusive<Version> {
    MIN_WASM_API_VERSION..=MAX_WASM_API_VERSION
}
