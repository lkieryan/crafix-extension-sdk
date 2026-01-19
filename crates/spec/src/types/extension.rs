use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    /// No executable code; resources only (themes, icons, config, etc.).
    Resource,
    /// A WebView page bundle + bridge bindings.
    Webview,
    /// A sandboxed WASM entry (intended for Android/HarmonyOS and desktop).
    Wasm,
    /// Built-in only (bundled with the app); never installed from the network.
    Builtin,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtensionType {
    AudioProvider,
    LyricsProvider,
    StorageProvider,
    WebdavProvider,
    PlaybackHook,
    WebViewPage,
    AudioProcessor,
    AiService,
    Theme,
}
