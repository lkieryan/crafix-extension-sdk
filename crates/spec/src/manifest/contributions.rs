use crate::playback::PlaybackHookEventKind;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionAgentServer {
    /// Display name shown in menus.
    pub name: String,
    /// Optional icon path relative to extension root.
    #[serde(default)]
    pub icon: Option<String>,
    /// Environment variables applied to all targets.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Per-target configuration keyed by `{os}-{arch}` (e.g. `darwin-aarch64`).
    pub targets: BTreeMap<String, ExtensionAgentServerTarget>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionAgentServerTarget {
    /// URL to download an archive (`.zip`, `.tar.gz`, `.tgz`).
    pub archive: String,
    /// Command to run, relative to the extracted archive; must be `./...` (or `node` in Zed).
    pub cmd: String,
    /// Command-line args.
    #[serde(default)]
    pub args: Vec<String>,
    /// Optional SHA-256 of the archive bytes.
    #[serde(default)]
    pub sha256: Option<String>,
    /// Target-specific environment overrides.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionCommand {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionProvider {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionWebViewPage {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    pub entry: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionPlaybackHook {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    /// If non-empty, the host only dispatches matching event kinds to this hook.
    #[serde(default)]
    pub events: Vec<PlaybackHookEventKind>,
}
