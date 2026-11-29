mod features;
mod macros;

#[cfg(feature = "component-music-provider")]
pub use entrypoints::music_provider;
pub use extension_core::catalog;
pub use extension_core::lyrics;
pub use extension_core::music;
pub use extension_core::playback;
pub use extension_core::remote_playback;
pub use extension_core::storage;
pub use extension_core::tags;

#[doc(hidden)]
pub use extension_core as __core;

/// Extension entrypoints (traits + export glue).
pub mod entrypoints;

/// Host-provided runtime capabilities for extensions.
pub mod runtime;

/// High-permission system extension authoring contracts.
///
/// This module does not grant runtime privileges by itself. It only helps system
/// plugin authors declare contribution payloads that the host kernel still
/// validates through tier, runtime, host placement, entitlement, preflight, and
/// runner supervision gates.
pub mod system;

#[cfg(test)]
mod tests {
    use extension_core::{
        EntryContract, EntryKind, ExtensionContributes, ExtensionEntitlement, ExtensionManifest,
        ExtensionPoint, ExtensionTier, HostPlacement, RuntimeKind, extension_point_definition,
    };

    #[test]
    fn system_audio_dsp_sdk_contract_matches_registry_definition() {
        let declaration = crate::system::audio_dsp::SystemAudioDspBackendDeclaration::new(
            "rubberband",
            "Rubber Band Tempo Stretch",
            "tempo_stretch",
            "ffmpeg_rubberband",
            "bin/${platform}/crafyx-dsp-rubberband-runner",
        );
        let definition = extension_point_definition(ExtensionPoint::AudioDspBackend);

        assert_eq!(declaration.manifest_key(), definition.manifest_key);
        assert_eq!(declaration.entry_kind(), EntryKind::SystemNativeToolchain);
        assert_eq!(
            declaration.entry_contract(),
            EntryContract::SystemNativeToolchain
        );
        assert_eq!(declaration.extension_tier(), ExtensionTier::System);
        assert_eq!(declaration.runtime_kind(), RuntimeKind::NativeRunner);
        assert_eq!(declaration.host_placement(), HostPlacement::System);
        assert_eq!(
            declaration.required_entitlements(),
            &[
                ExtensionEntitlement::AudioDspProcessPcmWindow,
                ExtensionEntitlement::ProcessRunnerSystemDsp,
            ]
        );
        assert_eq!(declaration.typed_contract(), Some("audio.pcm-window.v1"));
        assert_eq!(
            declaration.preflight_probe(),
            Some("audio_dsp_backend_probe.v1")
        );
        assert_eq!(
            declaration.fail_closed_policy(),
            Some("fallback_to_standard_crossfade")
        );

        let contribution = declaration.contribution();
        assert_eq!(contribution.title, "Rubber Band Tempo Stretch");
        assert_eq!(contribution.backend, "ffmpeg_rubberband");
        assert_eq!(
            contribution.runner,
            "bin/${platform}/crafyx-dsp-rubberband-runner"
        );
        assert_eq!(contribution.input_contract, "pcm_window_v1");
        assert_eq!(contribution.output_contract, "pcm_window_v1");
    }

    #[test]
    fn system_audio_dsp_sdk_contribution_normalizes_as_system_native_manifest() {
        let declaration = crate::system::audio_dsp::SystemAudioDspBackendDeclaration::new(
            "rubberband",
            "Rubber Band Tempo Stretch",
            "tempo_stretch",
            "ffmpeg_rubberband",
            "bin/${platform}/crafyx-dsp-rubberband-runner",
        )
        .with_required_filters(["rubberband"])
        .with_required_sample_formats(["f32"])
        .with_limits(Some(2), Some(45_000), Some(2_000))
        .with_license_obligations(true, true);
        let mut contributes = ExtensionContributes::default();
        declaration.insert_into(&mut contributes).unwrap();

        let mut manifest = serde_json::json!({
            "schema_version": 3,
            "id": "app.crafix.system.rubberband",
            "name": "Rubber Band",
            "version": "0.1.0",
            "entries": { "dsp": {
                "contract": "system_native_toolchain",
                "path": "bin/${platform}/crafyx-dsp-rubberband-runner",
                "api_version": "1.0.0",
                "supported_hosts": ["server"]
            } },
            "activation": { "events": [] },
            "contributes": serde_json::to_value(contributes).unwrap()
        });

        manifest["contributes"]["audio_dsp_backends"]["rubberband"]["entry"] = "dsp".into();
        let normalized = serde_json::from_value::<ExtensionManifest>(manifest)
            .unwrap()
            .normalize()
            .unwrap();

        assert_eq!(
            normalized.entries["dsp"].entry_kind,
            EntryKind::SystemNativeToolchain
        );
        assert_eq!(
            normalized.entries["dsp"].extension_tier,
            ExtensionTier::System
        );
        assert_eq!(
            normalized.entries["dsp"].runtime_kind,
            RuntimeKind::NativeRunner
        );
        assert_eq!(
            normalized.entries["dsp"].host_placement,
            HostPlacement::System
        );
        assert_eq!(
            normalized.entries["dsp"].required_entitlements,
            declaration.required_entitlements()
        );
    }
}
