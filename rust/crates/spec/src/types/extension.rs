use serde::{Deserialize, Serialize};

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtensionTier {
    Sandbox,
    System,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeKind {
    WasmComponent,
    WasmModule,
    Webview,
    Nsh,
    Resource,
    NativeRunner,
    Builtin,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostPlacement {
    Ui,
    Workspace,
    Service,
    System,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtensionEntitlement {
    AudioDspProcessPcmWindow,
    ProcessRunnerSystemDsp,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryKind {
    /// No executable code; resources only (themes, icons, config, etc.).
    Resource,
    /// A WebView page bundle + bridge bindings.
    Webview,
    Nsh,
    /// A sandboxed WASM entry (intended for Android/HarmonyOS and desktop).
    Wasm,
    /// Built-in only (bundled with the app); never installed from the network.
    Builtin,
    /// Platform-owned native toolchain entry. Not a WASM sandbox peer.
    SystemNativeToolchain,
    /// A package-owned MCP stdio program admitted through entry-scoped host grants.
    McpServerStdio,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtensionKind {
    Ui,
    Workspace,
    Service,
    Web,
    SystemNative,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EntryContract {
    CoreWasmModule,
    AudioProviderComponent,
    RemotePlayerComponent,
    LyricsProviderComponent,
    TagRuntimeContributionComponent,
    StorageProviderComponent,
    AiServiceComponent,
    PlaybackHookComponent,
    WebviewBundle,
    ConfigurationPage,
    PlaybackScene,
    NshUiSurface,
    McpServerStdio,
    ResourceBundle,
    BuiltinBundle,
    SystemNativeToolchain,
}

impl EntryContract {
    pub fn is_wasm(self) -> bool {
        matches!(
            self,
            Self::CoreWasmModule
                | Self::AudioProviderComponent
                | Self::RemotePlayerComponent
                | Self::LyricsProviderComponent
                | Self::TagRuntimeContributionComponent
                | Self::StorageProviderComponent
                | Self::AiServiceComponent
                | Self::PlaybackHookComponent
        )
    }

    pub fn requires_component(self) -> bool {
        matches!(
            self,
            Self::AudioProviderComponent
                | Self::RemotePlayerComponent
                | Self::LyricsProviderComponent
                | Self::TagRuntimeContributionComponent
                | Self::StorageProviderComponent
                | Self::AiServiceComponent
                | Self::PlaybackHookComponent
        )
    }
}
