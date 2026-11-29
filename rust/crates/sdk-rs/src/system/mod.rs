//! System extension SDK surface.
//!
//! System extensions are high-permission extensions. The SDK exposes typed
//! authoring helpers, while the host kernel remains responsible for approval,
//! preflight, supervision, and fail-closed fallback.

pub mod audio_dsp;
