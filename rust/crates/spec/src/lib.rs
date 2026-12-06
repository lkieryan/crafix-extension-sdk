pub mod entry;
pub use entry::ExtensionEntryRef;
pub mod api;
pub mod catalog;
pub mod lyrics;
pub mod manifest;
pub mod music;
pub mod music_provider;
pub mod playback;
pub mod remote_playback;
pub mod scene;
pub mod scene_settings;
pub mod storage;
pub mod tags;
pub mod types;

pub use api::{MAX_WASM_API_VERSION, MIN_WASM_API_VERSION, WASM_API_VERSION};
pub use manifest::{
    ExtensionActivationEvent, ExtensionActivationPlan, ExtensionAudioDspBackend, ExtensionCommand,
    ExtensionContributes, ExtensionContributionPayload, ExtensionContributionRef,
    ExtensionContributionRegistration, ExtensionManifest, ExtensionManifestActivation,
    ExtensionMcpServer, ExtensionMcpTransport, ExtensionPlaybackScene, ExtensionPoint,
    ExtensionPointDefinition, ExtensionPointImplicitActivationKind, ExtensionPointIndexKind,
    ExtensionPointPayloadKind, ExtensionPointRuntimeHandlerKind, ExtensionProvider, ExtensionSkill,
    ExtensionSkillReferenceOperation, ExtensionUiSurface, ExtensionWebViewPage,
    ManifestNormalizeError, NormalizedExtensionEntry, NormalizedExtensionManifest,
    NormalizedExtensionPackage, SchemaVersion, extension_point_definition,
    extension_point_definition_for_manifest_key, extension_point_definitions,
};
pub use playback::{
    PlaybackEventSource, PlaybackHookEvent, PlaybackHookEventEnvelope, PlaybackHookEventKind,
    PlaybackState,
};
pub use remote_playback::{RemoteDevice, RemotePlaybackState, RepeatMode};
pub use tags::{ResolvedTagPatch, TagCandidate, TagCandidatePage, TagScrapeQuery, TrackTagPatch};
pub use types::{
    Capability, EntryContract, EntryKind, ExtensionEntitlement, ExtensionId, ExtensionKind,
    ExtensionTier, ExtensionTopologyAffinity, HostKind, HostPlacement, HostPlatform,
    HostTopologyCandidateSource, HostTopologyInventoryDimension, HostTopologyInventoryNode,
    HostTopologyInventorySource, HostTopologyNode, Permission, RunningLocationTarget, RuntimeKind,
};

pub mod development;
pub mod page;
pub mod surface;
