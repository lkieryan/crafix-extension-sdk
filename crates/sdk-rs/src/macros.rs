/// Register a core WASM extension entrypoint (non-component ABI).
///
/// Guest requirements:
/// - target: `wasm32-wasip1` (or another `wasm32` target that exports `memory`)
/// - the host will call `crafix_extension_abi_version` + `crafix_extension_init`
#[macro_export]
macro_rules! register_extension {
    ($ty:path) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn crafix_extension_init() -> i64 {
            $crate::abi::guest::__crafix_extension_init_impl::<$ty>()
        }
    };
}

/// Register a JSON request handler entrypoint for a core WASM extension (non-component ABI).
///
/// The host writes a UTF-8 JSON string into guest memory and calls `crafix_extension_handle_json`.
#[macro_export]
macro_rules! register_extension_json {
    ($ty:path) => {
        #[unsafe(no_mangle)]
        pub extern "C" fn crafix_extension_handle_json(ptr: u32, len: u32) -> i64 {
            $crate::abi::guest::__crafix_extension_handle_json_impl::<$ty>(ptr, len)
        }
    };
}

/// Register an Audio Provider component extension.
///
/// Guest requirements:
/// - target: `wasm32-wasip1` (supported) or `wasm32-wasip2` (preferred)
/// - the host calls `init-extension` once before any other export
#[cfg(feature = "component-audio-provider")]
#[macro_export]
macro_rules! register_audio_provider_extension {
    ($extension_type:ty) => {
        #[cfg(target_arch = "wasm32")]
        #[unsafe(export_name = "init-extension")]
        pub extern "C" fn __init_extension() {
            $crate::entrypoints::audio_provider::register_extension(|| {
                let mut ext =
                    <$extension_type as $crate::entrypoints::audio_provider::AudioProviderExtension>::new();
                if let Err(err) = ext.init() {
                    panic!("extension init failed: {err}");
                }
                Box::new(ext)
            });
        }
    };
}

#[cfg(not(feature = "component-audio-provider"))]
#[macro_export]
macro_rules! register_audio_provider_extension {
    ($extension_type:ty) => {
        #[cfg(target_arch = "wasm32")]
        compile_error!("`register_audio_provider_extension!` requires enabling `extension-sdk` feature `component-audio-provider`");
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
