use serde::{Deserialize, Serialize};
use std::borrow::Cow;

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Capability {
    /// Permission to perform network requests to specific hosts.
    Network {
        host: Cow<'static, str>,
    },
    /// Permission to download files from specific hosts via the host-managed downloader.
    ///
    /// This is intentionally separate from `Network` because downloads may involve larger
    /// payloads, caching, and filesystem writes.
    DownloadFile {
        host: Cow<'static, str>,
    },
    /// Permission to execute a process via the host.
    ///
    /// `program` is a path-like pattern relative to the extension's work directory:
    /// - exact: `tools/ffmpeg`
    /// - prefix wildcard: `tools/*`
    /// - any: `*`
    ProcessExec {
        program: Cow<'static, str>,
    },
    /// Permission to read from a host-managed storage scope (not arbitrary filesystem).
    StorageRead {
        scope: Cow<'static, str>,
    },
    /// Permission to write to a host-managed storage scope.
    StorageWrite {
        scope: Cow<'static, str>,
    },
    /// Permission to register UI pages via WebView + bridge.
    WebViewBridge,
    /// Permission to receive playback events.
    PlaybackEvents,
    PlaybackRead,
    LyricsRead,
    QueueRead,
    ResourceRead,
    PlaybackControl,
    /// Permission to participate in realtime audio processing.
    RealtimeAudio,
    /// Permission to call AI host services / providers.
    AiAccess {
        provider: Cow<'static, str>,
    },
    /// Permission to read from the host-managed secrets store (scoped to this extension id).
    SecretsRead,
    /// Permission to write to the host-managed secrets store (scoped to this extension id).
    SecretsWrite,
    /// Permission to read from the host-managed settings/KV store (scoped to this extension id).
    SettingsRead,
    /// Permission to write to the host-managed settings/KV store (scoped to this extension id).
    SettingsWrite,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    /// Declared by the extension; granted by the host based on settings/policy.
    Capability(Capability),
}
