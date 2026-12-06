use semver::Version;

use crate::EntryContract;

/// 最新协议快照；兼容性必须按入口契约判断，不能用全局最大最小值推断。
pub const WASM_API_VERSION: Version = Version::new(0, 3, 0);
pub const MIN_WASM_API_VERSION: Version = Version::new(0, 1, 2);
pub const MAX_WASM_API_VERSION: Version = WASM_API_VERSION;
pub const SUPPORTED_WASM_API_VERSIONS: &[Version] = &[
    Version::new(0, 1, 2),
    Version::new(0, 1, 3),
    Version::new(0, 3, 0),
];

#[derive(Debug)]
pub struct WasmApiContract {
    pub sdk_version: Version,
    pub supported_versions: &'static [Version],
    pub wit_snapshot: &'static str,
    pub world: Option<&'static str>,
}

impl WasmApiContract {
    pub fn supports(&self, version: &Version) -> bool {
        self.supported_versions.contains(version)
    }

    pub const fn version_bytes(&self) -> [u8; 6] {
        assert!(self.sdk_version.major <= u16::MAX as u64);
        assert!(self.sdk_version.minor <= u16::MAX as u64);
        assert!(self.sdk_version.patch <= u16::MAX as u64);
        let major = (self.sdk_version.major as u16).to_be_bytes();
        let minor = (self.sdk_version.minor as u16).to_be_bytes();
        let patch = (self.sdk_version.patch as u16).to_be_bytes();
        [major[0], major[1], minor[0], minor[1], patch[0], patch[1]]
    }

    pub fn supported_versions_display(&self) -> String {
        self.supported_versions
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join(", ")
    }
}

static PREVIOUS_VERSIONS: &[Version] = &[Version::new(0, 1, 2), Version::new(0, 1, 3)];

const fn previous_component(world: Option<&'static str>) -> WasmApiContract {
    WasmApiContract {
        sdk_version: Version::new(0, 1, 3),
        supported_versions: PREVIOUS_VERSIONS,
        wit_snapshot: "v0.1.3",
        world,
    }
}

static MUSIC: WasmApiContract = WasmApiContract {
    sdk_version: Version::new(0, 3, 0),
    supported_versions: &[Version::new(0, 3, 0)],
    wit_snapshot: "v0.3.0",
    world: Some("music-provider"),
};
static TAGS: WasmApiContract = WasmApiContract {
    sdk_version: Version::new(0, 1, 3),
    supported_versions: &[Version::new(0, 1, 3)],
    wit_snapshot: "v0.1.3",
    world: Some("tag-runtime-contribution"),
};
static MODULE: WasmApiContract = previous_component(None);
static REMOTE_PLAYER: WasmApiContract = previous_component(Some("remote-player"));
static LYRICS: WasmApiContract = previous_component(Some("lyrics-provider"));
static STORAGE: WasmApiContract = previous_component(Some("storage-provider"));
static AI: WasmApiContract = previous_component(Some("ai-service"));
static PLAYBACK_HOOK: WasmApiContract = previous_component(Some("playback-hook"));

pub const fn wasm_api_contract(entry: EntryContract) -> Option<&'static WasmApiContract> {
    match entry {
        EntryContract::CoreWasmModule => Some(&MODULE),
        EntryContract::AudioProviderComponent => Some(&MUSIC),
        EntryContract::RemotePlayerComponent => Some(&REMOTE_PLAYER),
        EntryContract::LyricsProviderComponent => Some(&LYRICS),
        EntryContract::TagRuntimeContributionComponent => Some(&TAGS),
        EntryContract::StorageProviderComponent => Some(&STORAGE),
        EntryContract::AiServiceComponent => Some(&AI),
        EntryContract::PlaybackHookComponent => Some(&PLAYBACK_HOOK),
        EntryContract::ConfigurationPage
        | EntryContract::PlaybackScene
        | EntryContract::NshUiSurface
        | EntryContract::McpServerStdio
        | EntryContract::WebviewBundle
        | EntryContract::ResourceBundle
        | EntryContract::BuiltinBundle
        | EntryContract::SystemNativeToolchain => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_upgrade_does_not_upgrade_other_entry_contracts() {
        let music = wasm_api_contract(EntryContract::AudioProviderComponent).unwrap();
        let lyrics = wasm_api_contract(EntryContract::LyricsProviderComponent).unwrap();
        let tags = wasm_api_contract(EntryContract::TagRuntimeContributionComponent).unwrap();
        assert!(music.supports(&Version::new(0, 3, 0)));
        assert!(!music.supports(&Version::new(0, 2, 0)));
        assert!(!music.supports(&Version::new(0, 1, 3)));
        assert!(lyrics.supports(&Version::new(0, 1, 2)));
        assert!(lyrics.supports(&Version::new(0, 1, 3)));
        assert!(!lyrics.supports(&Version::new(0, 3, 0)));
        assert!(!tags.supports(&Version::new(0, 1, 2)));
        assert!(tags.supports(&Version::new(0, 1, 3)));
        assert!(!music.supports(&Version::parse("0.3.0-preview.1").unwrap()));
        assert_eq!(music.version_bytes(), [0, 0, 0, 3, 0, 0]);
        assert_eq!(lyrics.version_bytes(), [0, 0, 0, 1, 0, 3]);
        assert_eq!(music.world, Some("music-provider"));
    }

    #[test]
    fn non_wasm_entries_have_no_wasm_contract() {
        for entry in [
            EntryContract::ConfigurationPage,
            EntryContract::NshUiSurface,
            EntryContract::McpServerStdio,
            EntryContract::WebviewBundle,
            EntryContract::ResourceBundle,
            EntryContract::BuiltinBundle,
            EntryContract::SystemNativeToolchain,
        ] {
            assert!(wasm_api_contract(entry).is_none());
        }
        assert_eq!(
            wasm_api_contract(EntryContract::CoreWasmModule)
                .unwrap()
                .world,
            None
        );
    }
}
