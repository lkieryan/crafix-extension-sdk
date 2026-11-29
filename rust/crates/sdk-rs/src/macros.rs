/// Core WASM modules declare their entry here; component registration declares it automatically.
#[macro_export]
macro_rules! declare_wasm_api_contract {
    ($entry:expr) => {
        #[cfg(target_arch = "wasm32")]
        #[used]
        #[unsafe(link_section = "crafix:api-version")]
        static CRAFIX_EXTENSION_API_VERSION: [u8; 6] = {
            match $crate::__core::api::wasm_api_contract($entry) {
                Some(contract) => contract.version_bytes(),
                None => panic!("entry is not a WASM contract"),
            }
        };
    };
}

/// Register a Remote Player component extension.
///
/// Guest requirements:
/// - target: `wasm32-wasip1` (supported) or `wasm32-wasip2` (preferred)
/// - the host calls `init-extension` once before any other export
#[cfg(feature = "component-remote-player")]
#[macro_export]
macro_rules! register_remote_player_extension {
    ($extension_type:ty) => {
        #[cfg(target_arch = "wasm32")]
        type __CrafixRegisteredComponent = $crate::entrypoints::remote_player::wasm32::Component;
        #[cfg(target_arch = "wasm32")]
        $crate::entrypoints::remote_player::wasm32::wit::export!(
            __CrafixRegisteredComponent with_types_in $crate::entrypoints::remote_player::wasm32::wit
        );
        $crate::declare_wasm_api_contract!($crate::__core::EntryContract::RemotePlayerComponent);
        #[cfg(target_arch = "wasm32")]
        #[unsafe(export_name = "init-extension")]
        pub extern "C" fn __init_extension() {
            $crate::entrypoints::remote_player::register_extension(|| {
                let mut ext =
                    <$extension_type as $crate::entrypoints::remote_player::RemotePlayerExtension>::new();
                if let Err(err) = ext.init() {
                    panic!("extension init failed: {err}");
                }
                Box::new(ext)
            });
        }
    };
}

#[cfg(not(feature = "component-remote-player"))]
#[macro_export]
macro_rules! register_remote_player_extension {
    ($extension_type:ty) => {
        #[cfg(target_arch = "wasm32")]
        compile_error!("`register_remote_player_extension!` requires enabling `extension-sdk` feature `component-remote-player`");
    };
}

/// Register a Storage Provider component extension.
///
/// Guest requirements:
/// - target: `wasm32-wasip1` (supported) or `wasm32-wasip2` (preferred)
/// - the host calls `init-extension` once before any other export
#[cfg(feature = "component-storage-provider")]
#[macro_export]
macro_rules! register_storage_provider_extension {
    ($extension_type:ty) => {
        #[cfg(target_arch = "wasm32")]
        type __CrafixRegisteredComponent = $crate::entrypoints::storage_provider::Component;
        #[cfg(target_arch = "wasm32")]
        $crate::entrypoints::storage_provider::wit::export!(
            __CrafixRegisteredComponent with_types_in $crate::entrypoints::storage_provider::wit
        );
        $crate::declare_wasm_api_contract!($crate::__core::EntryContract::StorageProviderComponent);
        #[cfg(target_arch = "wasm32")]
        #[unsafe(export_name = "init-extension")]
        pub extern "C" fn __init_extension() {
            $crate::entrypoints::storage_provider::register_extension(|| {
                let mut ext =
                    <$extension_type as $crate::entrypoints::storage_provider::StorageProviderExtension>::new();
                if let Err(err) = ext.init() {
                    panic!("extension init failed: {err}");
                }
                Box::new(ext)
            });
        }
    };
}

#[cfg(not(feature = "component-storage-provider"))]
#[macro_export]
macro_rules! register_storage_provider_extension {
    ($extension_type:ty) => {
        #[cfg(target_arch = "wasm32")]
        compile_error!("`register_storage_provider_extension!` requires enabling `extension-sdk` feature `component-storage-provider`");
    };
}

/// Register a Lyrics Provider component extension.
///
/// Guest requirements:
/// - target: `wasm32-wasip1` (supported) or `wasm32-wasip2` (preferred)
/// - the host calls `init-extension` once before any other export
#[cfg(feature = "component-lyrics-provider")]
#[macro_export]
macro_rules! register_lyrics_provider_extension {
    ($extension_type:ty) => {
        #[cfg(target_arch = "wasm32")]
        type __CrafixRegisteredComponent = $crate::entrypoints::lyrics_provider::Component;
        #[cfg(target_arch = "wasm32")]
        $crate::entrypoints::lyrics_provider::wit::export!(
            __CrafixRegisteredComponent with_types_in $crate::entrypoints::lyrics_provider::wit
        );
        $crate::declare_wasm_api_contract!($crate::__core::EntryContract::LyricsProviderComponent);
        #[cfg(target_arch = "wasm32")]
        #[unsafe(export_name = "init-extension")]
        pub extern "C" fn __init_extension() {
            $crate::entrypoints::lyrics_provider::register_extension(|| {
                let mut ext =
                    <$extension_type as $crate::entrypoints::lyrics_provider::LyricsProviderExtension>::new();
                if let Err(err) = ext.init() {
                    panic!("extension init failed: {err}");
                }
                Box::new(ext)
            });
        }
    };
}

#[cfg(not(feature = "component-lyrics-provider"))]
#[macro_export]
macro_rules! register_lyrics_provider_extension {
    ($extension_type:ty) => {
        #[cfg(target_arch = "wasm32")]
        compile_error!("`register_lyrics_provider_extension!` requires enabling `extension-sdk` feature `component-lyrics-provider`");
    };
}

#[cfg(feature = "component-tag-runtime-contribution")]
#[macro_export]
macro_rules! register_tag_runtime_contribution_extension {
    ($extension_type:ty) => {
        #[cfg(target_arch = "wasm32")]
        type __CrafixRegisteredComponent = $crate::entrypoints::tag_runtime_contribution::wasm32::Component;
        #[cfg(target_arch = "wasm32")]
        $crate::entrypoints::tag_runtime_contribution::wasm32::wit::export!(
            __CrafixRegisteredComponent with_types_in $crate::entrypoints::tag_runtime_contribution::wasm32::wit
        );
        $crate::declare_wasm_api_contract!($crate::__core::EntryContract::TagRuntimeContributionComponent);
        #[cfg(target_arch = "wasm32")]
        #[unsafe(export_name = "init-extension")]
        pub extern "C" fn __init_extension() {
            $crate::entrypoints::tag_runtime_contribution::register_extension(|| {
                let mut ext = <$extension_type as $crate::entrypoints::tag_runtime_contribution::TagRuntimeContributionExtension>::new();
                if let Err(err) = ext.init() {
                    panic!("extension init failed: {err}");
                }
                Box::new(ext)
            });
        }
    };
}

#[cfg(not(feature = "component-tag-runtime-contribution"))]
#[macro_export]
macro_rules! register_tag_runtime_contribution_extension {
    ($extension_type:ty) => {
        #[cfg(target_arch = "wasm32")]
        compile_error!("`register_tag_runtime_contribution_extension!` requires enabling `extension-sdk` feature `component-tag-runtime-contribution`");
    };
}

/// Register a Playback Hook component extension.
///
/// Guest requirements:
/// - target: `wasm32-wasip1` (supported) or `wasm32-wasip2` (preferred)
/// - the host calls `init-extension` once before any other export
#[cfg(feature = "component-playback-hook")]
#[macro_export]
macro_rules! register_playback_hook_extension {
    ($extension_type:ty) => {
        #[cfg(target_arch = "wasm32")]
        type __CrafixRegisteredComponent = $crate::entrypoints::playback_hook::Component;
        #[cfg(target_arch = "wasm32")]
        $crate::entrypoints::playback_hook::wit::export!(
            __CrafixRegisteredComponent with_types_in $crate::entrypoints::playback_hook::wit
        );
        $crate::declare_wasm_api_contract!($crate::__core::EntryContract::PlaybackHookComponent);
        #[cfg(target_arch = "wasm32")]
        #[unsafe(export_name = "init-extension")]
        pub extern "C" fn __init_extension() {
            $crate::entrypoints::playback_hook::register_extension(|| {
                let mut ext =
                    <$extension_type as $crate::entrypoints::playback_hook::PlaybackHookExtension>::new();
                if let Err(err) = ext.init() {
                    panic!("extension init failed: {err}");
                }
                Box::new(ext)
            });
        }
    };
}

#[cfg(not(feature = "component-playback-hook"))]
#[macro_export]
macro_rules! register_playback_hook_extension {
    ($extension_type:ty) => {
        #[cfg(target_arch = "wasm32")]
        compile_error!("`register_playback_hook_extension!` requires enabling `extension-sdk` feature `component-playback-hook`");
    };
}

/// Export a music-provider@0.3.0 component. Each factory call constructs a provider.
#[cfg(feature = "component-music-provider")]
#[macro_export]
macro_rules! register_music_provider_extension {
    ($provider:ty) => {
        $crate::declare_wasm_api_contract!($crate::__core::EntryContract::AudioProviderComponent);
        #[cfg(target_arch = "wasm32")]
        type __CrafixMusicProviderComponent = $crate::music_provider::__adapter::Component<$provider>;
        #[cfg(target_arch = "wasm32")]
        $crate::music_provider::__bindings::export!(
            __CrafixMusicProviderComponent with_types_in $crate::music_provider::__bindings
        );
    };
}

#[cfg(not(feature = "component-music-provider"))]
#[macro_export]
macro_rules! register_music_provider_extension {
    ($provider:ty) => {
        compile_error!("register_music_provider_extension! requires component-music-provider");
    };
}
