mod contributions;
mod model;
mod normalized;
mod placement;
mod registry;
mod schema;

pub use contributions::{
    ExtensionAgentServer, ExtensionAgentServerTarget, ExtensionAudioDspBackend, ExtensionCommand,
    ExtensionContributes, ExtensionMcpServer, ExtensionMcpTransport, ExtensionPlaybackHook,
    ExtensionPlaybackScene, ExtensionProvider, ExtensionSkill, ExtensionSkillReferenceOperation,
    ExtensionUiSurface, ExtensionWebViewPage,
};
pub use model::{
    ExtensionEntry, ExtensionManifest, ExtensionManifestActivation, ManifestNormalizeError,
    validate_icon_path, validate_mcp_endpoint, validate_package_path,
};
pub use normalized::{
    ExtensionActivationEvent, ExtensionActivationPlan, ExtensionAssetContribution,
    ExtensionContributionPayload, ExtensionContributionRef, ExtensionContributionRegistration,
    ExtensionPlacementInfo, ExtensionPoint, NormalizedExtensionEntry, NormalizedExtensionManifest,
    NormalizedExtensionPackage,
};
pub use registry::{
    ExtensionPointDefinition, ExtensionPointImplicitActivationKind, ExtensionPointIndexKind,
    ExtensionPointPayloadKind, ExtensionPointRuntimeHandlerKind, extension_point_definition,
    extension_point_definition_for_manifest_key, extension_point_definitions,
};
pub use schema::SchemaVersion;
