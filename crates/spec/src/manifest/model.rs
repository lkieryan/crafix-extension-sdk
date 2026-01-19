use crate::types::{Capability, EntryKind, ExtensionId, ExtensionType, HostPlatform};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

use super::contributions::{
    ExtensionAgentServer, ExtensionCommand, ExtensionPlaybackHook, ExtensionProvider,
    ExtensionWebViewPage,
};
use super::schema::SchemaVersion;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionManifest {
    pub schema_version: SchemaVersion,
    pub id: ExtensionId,
    pub name: String,
    pub version: Version,

    #[serde(default)]
    pub description: Option<String>,

    #[serde(default)]
    pub repository: Option<String>,

    #[serde(default)]
    pub authors: Vec<String>,

    #[serde(rename = "type")]
    pub extension_type: ExtensionType,

    pub entry_kind: EntryKind,

    /// Relative path to entry (e.g. `extension.wasm` or `webview/index.html`), when applicable.
    #[serde(default)]
    pub entry: Option<String>,

    /// Platforms this extension can run on. Empty means "all".
    #[serde(default)]
    pub supported_platforms: Vec<HostPlatform>,

    /// Platforms that are allowed to load this extension only when built-in.
    /// This is intended for iOS: extensions may exist, but installation is disabled.
    #[serde(default)]
    pub builtin_only_platforms: Vec<HostPlatform>,

    /// Declared requested capabilities. The host decides what to grant.
    #[serde(default)]
    pub capabilities: Vec<Capability>,

    /// Declared command contributions.
    ///
    /// The key is the command id and the value is command metadata. Commands are resolved
    /// via the host index and can be invoked by clients (e.g. UI/automation) through
    /// stable host APIs.
    #[serde(default)]
    pub commands: BTreeMap<String, ExtensionCommand>,

    /// Declared audio provider contributions.
    ///
    /// The key is the provider id and the value is provider metadata.
    /// For now, audio providers are expected to be implemented as component extensions
    /// (`wasm32-wasip2`) with `type = "audio_provider"`.
    #[serde(default)]
    pub audio_providers: BTreeMap<String, ExtensionProvider>,

    /// Declared lyrics provider contributions.
    ///
    /// The key is the provider id and the value is provider metadata.
    /// For now, lyrics providers are expected to be implemented as component extensions
    /// (`wasm32-wasip2`) with `type = "lyrics_provider"`.
    #[serde(default)]
    pub lyrics_providers: BTreeMap<String, ExtensionProvider>,

    /// Declared storage provider contributions.
    ///
    /// The key is the provider id and the value is provider metadata.
    /// For now, storage providers are expected to be implemented as component extensions
    /// (`wasm32-wasip2`) with `type = "storage_provider"` or `type = "webdav_provider"`.
    #[serde(default)]
    pub storage_providers: BTreeMap<String, ExtensionProvider>,

    /// Declared AI service contributions.
    ///
    /// The key is the service id and the value is metadata.
    /// For now, AI services are expected to be implemented as component extensions
    /// (`wasm32-wasip2`) with `type = "ai_service"`.
    #[serde(default)]
    pub ai_services: BTreeMap<String, ExtensionProvider>,

    /// Declared audio processor contributions.
    ///
    /// The key is the processor id and the value is metadata.
    /// Audio processors are intended for realtime or offline processing pipelines
    /// (e.g. EQ, effects, visualization, fingerprinting), and are typically implemented
    /// as sandboxed Wasm extensions.
    #[serde(default)]
    pub audio_processors: BTreeMap<String, ExtensionProvider>,

    /// Declared WebView page contributions.
    ///
    /// The key is the page id and the value defines the entry HTML relative path.
    /// WebView pages are expected to be implemented as `type = "web_view_page"` with
    /// `entry_kind = "webview"`.
    #[serde(default)]
    pub webview_pages: BTreeMap<String, ExtensionWebViewPage>,

    /// Declared playback hook contributions.
    ///
    /// Playback hooks are invoked by the host as part of playback event routing. They are
    /// intended for integrations like scrobbling, telemetry enrichment, external device sync,
    /// and custom automation.
    ///
    /// The key is the hook id and the value is hook metadata + optional event filters.
    #[serde(default)]
    pub playback_hooks: BTreeMap<String, ExtensionPlaybackHook>,

    /// Declared theme contributions.
    ///
    /// The key is the theme name and the value is a path relative to the extension root
    /// (file or directory).
    #[serde(default)]
    pub themes: BTreeMap<String, String>,

    /// Declared icon theme contributions.
    ///
    /// The key is the theme name and the value is a path relative to the extension root
    /// (file or directory).
    #[serde(default)]
    pub icon_themes: BTreeMap<String, String>,

    /// Declared agent server contributions (external programs packaged with the extension).
    ///
    /// This mirrors Zed's `agent_servers` model: each agent server has a per-platform `targets`
    /// section describing where to download an archive and how to execute it from the extracted
    /// directory.
    ///
    /// The key is an agent server key local to this extension (e.g. "my-agent"). The host will
    /// namespace it as `{extension_id}:{agent_key}` when indexing and exposing management APIs.
    #[serde(default)]
    pub agent_servers: BTreeMap<String, ExtensionAgentServer>,
}
