use crate::types::{
    EntryContract, ExtensionEntitlement, ExtensionTier, HostPlacement, HostTopologyNode,
    RuntimeKind,
};
use serde::{Deserialize, Serialize};

use super::normalized::{ExtensionActivationEvent, ExtensionContributionPayload, ExtensionPoint};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionPointPayloadKind {
    Command,
    Provider,
    WebviewPage,
    PlaybackScene,
    PlaybackHook,
    Asset,
    AgentServer,
    AudioDspBackend,
    Skill,
    McpServer,
    UiSurface,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionPointIndexKind {
    Command,
    Provider,
    WebviewPage,
    PlaybackScene,
    PlaybackHook,
    Asset,
    AgentServer,
    AudioDspBackend,
    Skill,
    McpServer,
    UiSurface,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExtensionPointImplicitActivationKind {
    None,
    OnCommand,
    OnContribution,
    StartupAndOnContribution,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtensionPointRuntimeHandlerKind {
    AudioProvider,
    RemotePlayer,
    LyricsProvider,
    TagRuntimeContribution,
    StorageProvider,
    AiService,
    PlaybackHook,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExtensionPointDefinition {
    pub point: ExtensionPoint,
    pub manifest_key: &'static str,
    pub label: &'static str,
    pub payload_kind: ExtensionPointPayloadKind,
    pub index_kind: ExtensionPointIndexKind,
    pub implicit_activation: ExtensionPointImplicitActivationKind,
    pub allowed_entry_contracts: &'static [EntryContract],
    pub allowed_extension_tiers: &'static [ExtensionTier],
    pub allowed_runtime_kinds: &'static [RuntimeKind],
    pub allowed_host_placements: &'static [HostPlacement],
    pub required_entitlements: &'static [ExtensionEntitlement],
    pub typed_contract: Option<&'static str>,
    pub preflight_probe: Option<&'static str>,
    pub fail_closed_policy: Option<&'static str>,
    pub topology_node: Option<HostTopologyNode>,
    pub runtime_dispatch_entry_contract: Option<EntryContract>,
    pub runtime_dispatch_handler_kind: Option<ExtensionPointRuntimeHandlerKind>,
}

impl ExtensionPointDefinition {
    pub fn supports_entry_contract(&self, entry_contract: EntryContract) -> bool {
        if self.point == ExtensionPoint::Command && entry_contract.is_wasm() {
            return true;
        }

        self.allowed_entry_contracts.is_empty()
            || self.allowed_entry_contracts.contains(&entry_contract)
    }

    pub fn inferred_entry_contract(&self) -> Option<EntryContract> {
        match self.allowed_entry_contracts {
            [] => None,
            [entry_contract] => Some(*entry_contract),
            _ => None,
        }
    }

    pub fn payload_matches(&self, payload: &ExtensionContributionPayload) -> bool {
        matches!(
            (self.payload_kind, payload),
            (
                ExtensionPointPayloadKind::Command,
                ExtensionContributionPayload::Command(_)
            ) | (
                ExtensionPointPayloadKind::Provider,
                ExtensionContributionPayload::Provider(_)
            ) | (
                ExtensionPointPayloadKind::WebviewPage,
                ExtensionContributionPayload::WebviewPage(_)
            ) | (
                ExtensionPointPayloadKind::PlaybackScene,
                ExtensionContributionPayload::PlaybackScene(_)
            ) | (
                ExtensionPointPayloadKind::PlaybackHook,
                ExtensionContributionPayload::PlaybackHook(_)
            ) | (
                ExtensionPointPayloadKind::Asset,
                ExtensionContributionPayload::Asset(_)
            ) | (
                ExtensionPointPayloadKind::AgentServer,
                ExtensionContributionPayload::AgentServer(_)
            ) | (
                ExtensionPointPayloadKind::AudioDspBackend,
                ExtensionContributionPayload::AudioDspBackend(_)
            ) | (
                ExtensionPointPayloadKind::Skill,
                ExtensionContributionPayload::Skill(_)
            ) | (
                ExtensionPointPayloadKind::McpServer,
                ExtensionContributionPayload::McpServer(_)
            ) | (
                ExtensionPointPayloadKind::UiSurface,
                ExtensionContributionPayload::UiSurface(_)
            )
        )
    }

    pub fn implicit_activation_events(
        &self,
        contribution_id: &str,
    ) -> Vec<ExtensionActivationEvent> {
        match self.implicit_activation {
            ExtensionPointImplicitActivationKind::None => Vec::new(),
            ExtensionPointImplicitActivationKind::OnCommand => {
                vec![ExtensionActivationEvent::OnCommand {
                    command_id: contribution_id.to_string(),
                }]
            }
            ExtensionPointImplicitActivationKind::OnContribution => {
                vec![ExtensionActivationEvent::OnContribution {
                    point: self.point,
                    contribution_id: contribution_id.to_string(),
                }]
            }
            ExtensionPointImplicitActivationKind::StartupAndOnContribution => {
                vec![
                    ExtensionActivationEvent::Startup,
                    ExtensionActivationEvent::OnContribution {
                        point: self.point,
                        contribution_id: contribution_id.to_string(),
                    },
                ]
            }
        }
    }

    pub fn runtime_dispatch_entry_contract(&self) -> Option<EntryContract> {
        self.runtime_dispatch_entry_contract
    }

    pub fn runtime_dispatch_handler_kind(&self) -> Option<ExtensionPointRuntimeHandlerKind> {
        self.runtime_dispatch_handler_kind
    }

    pub fn allowed_extension_tiers(&self) -> &'static [ExtensionTier] {
        self.allowed_extension_tiers
    }

    pub fn allowed_runtime_kinds(&self) -> &'static [RuntimeKind] {
        self.allowed_runtime_kinds
    }

    pub fn allowed_host_placements(&self) -> &'static [HostPlacement] {
        self.allowed_host_placements
    }

    pub fn required_entitlements(&self) -> &'static [ExtensionEntitlement] {
        self.required_entitlements
    }

    pub fn typed_contract(&self) -> Option<&'static str> {
        self.typed_contract
    }

    pub fn preflight_probe(&self) -> Option<&'static str> {
        self.preflight_probe
    }

    pub fn fail_closed_policy(&self) -> Option<&'static str> {
        self.fail_closed_policy
    }
}

const CORE_WASM_MODULE_CONTRACTS: &[EntryContract] = &[EntryContract::CoreWasmModule];
const AUDIO_PROVIDER_COMPONENT_CONTRACTS: &[EntryContract] =
    &[EntryContract::AudioProviderComponent];
const REMOTE_PLAYER_COMPONENT_CONTRACTS: &[EntryContract] = &[EntryContract::RemotePlayerComponent];
const LYRICS_PROVIDER_COMPONENT_CONTRACTS: &[EntryContract] =
    &[EntryContract::LyricsProviderComponent];
const TAG_RUNTIME_CONTRIBUTION_COMPONENT_CONTRACTS: &[EntryContract] =
    &[EntryContract::TagRuntimeContributionComponent];
const STORAGE_PROVIDER_COMPONENT_CONTRACTS: &[EntryContract] =
    &[EntryContract::StorageProviderComponent];
const AI_SERVICE_COMPONENT_CONTRACTS: &[EntryContract] = &[EntryContract::AiServiceComponent];
const PLAYBACK_HOOK_COMPONENT_CONTRACTS: &[EntryContract] = &[EntryContract::PlaybackHookComponent];
const WEBVIEW_BUNDLE_CONTRACTS: &[EntryContract] = &[EntryContract::WebviewBundle];
const NSH_UI_SURFACE_CONTRACTS: &[EntryContract] = &[EntryContract::NshUiSurface];
const MCP_SERVER_STDIO_CONTRACTS: &[EntryContract] = &[EntryContract::McpServerStdio];
const RESOURCE_LIKE_CONTRACTS: &[EntryContract] =
    &[EntryContract::ResourceBundle, EntryContract::BuiltinBundle];
const SYSTEM_NATIVE_TOOLCHAIN_CONTRACTS: &[EntryContract] = &[EntryContract::SystemNativeToolchain];
const SANDBOX_TIER: &[ExtensionTier] = &[ExtensionTier::Sandbox];
const SYSTEM_TIER: &[ExtensionTier] = &[ExtensionTier::System];
const WASM_COMPONENT_RUNTIME: &[RuntimeKind] = &[RuntimeKind::WasmComponent];
const WASM_MODULE_RUNTIME: &[RuntimeKind] = &[RuntimeKind::WasmModule];
const WEBVIEW_RUNTIME: &[RuntimeKind] = &[RuntimeKind::Webview];
const RESOURCE_RUNTIME: &[RuntimeKind] = &[RuntimeKind::Resource];
const NSH_RUNTIME: &[RuntimeKind] = &[RuntimeKind::Nsh];
const NATIVE_RUNNER_RUNTIME: &[RuntimeKind] = &[RuntimeKind::NativeRunner];
const UI_PLACEMENT: &[HostPlacement] = &[HostPlacement::Ui];
const SERVICE_PLACEMENT: &[HostPlacement] = &[HostPlacement::Service];
const SYSTEM_PLACEMENT: &[HostPlacement] = &[HostPlacement::System];
const EMPTY_ENTITLEMENTS: &[ExtensionEntitlement] = &[];
const AUDIO_DSP_BACKEND_ENTITLEMENTS: &[ExtensionEntitlement] = &[
    ExtensionEntitlement::AudioDspProcessPcmWindow,
    ExtensionEntitlement::ProcessRunnerSystemDsp,
];

const EXTENSION_POINT_DEFINITIONS: &[ExtensionPointDefinition] = &[
    ExtensionPointDefinition {
        point: ExtensionPoint::PlaybackScene,
        manifest_key: "playback_scenes",
        label: "playback scene",
        payload_kind: ExtensionPointPayloadKind::PlaybackScene,
        index_kind: ExtensionPointIndexKind::PlaybackScene,
        implicit_activation: ExtensionPointImplicitActivationKind::OnContribution,
        allowed_entry_contracts: &[EntryContract::PlaybackScene],
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: &[RuntimeKind::Nsh],
        allowed_host_placements: UI_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: Some("crafyx.extension.scene.v1"),
        preflight_probe: None,
        fail_closed_policy: Some("retain_active_scene"),
        topology_node: Some(HostTopologyNode::NshUiHost),
        runtime_dispatch_entry_contract: None,
        runtime_dispatch_handler_kind: None,
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::Command,
        manifest_key: "commands",
        label: "command",
        payload_kind: ExtensionPointPayloadKind::Command,
        index_kind: ExtensionPointIndexKind::Command,
        implicit_activation: ExtensionPointImplicitActivationKind::OnCommand,
        allowed_entry_contracts: CORE_WASM_MODULE_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: WASM_MODULE_RUNTIME,
        allowed_host_placements: UI_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: None,
        runtime_dispatch_entry_contract: None,
        runtime_dispatch_handler_kind: None,
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::AudioProvider,
        manifest_key: "audio_runtime_contributions",
        label: "audio runtime contribution",
        payload_kind: ExtensionPointPayloadKind::Provider,
        index_kind: ExtensionPointIndexKind::Provider,
        implicit_activation: ExtensionPointImplicitActivationKind::OnContribution,
        allowed_entry_contracts: AUDIO_PROVIDER_COMPONENT_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: WASM_COMPONENT_RUNTIME,
        allowed_host_placements: SERVICE_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: Some(HostTopologyNode::ServerHost),
        runtime_dispatch_entry_contract: Some(EntryContract::AudioProviderComponent),
        runtime_dispatch_handler_kind: Some(ExtensionPointRuntimeHandlerKind::AudioProvider),
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::RemotePlayer,
        manifest_key: "remote_players",
        label: "remote player",
        payload_kind: ExtensionPointPayloadKind::Provider,
        index_kind: ExtensionPointIndexKind::Provider,
        implicit_activation: ExtensionPointImplicitActivationKind::OnContribution,
        allowed_entry_contracts: REMOTE_PLAYER_COMPONENT_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: WASM_COMPONENT_RUNTIME,
        allowed_host_placements: SERVICE_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: Some(HostTopologyNode::ServerHost),
        runtime_dispatch_entry_contract: Some(EntryContract::RemotePlayerComponent),
        runtime_dispatch_handler_kind: Some(ExtensionPointRuntimeHandlerKind::RemotePlayer),
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::LyricsProvider,
        manifest_key: "lyrics_providers",
        label: "lyrics provider",
        payload_kind: ExtensionPointPayloadKind::Provider,
        index_kind: ExtensionPointIndexKind::Provider,
        implicit_activation: ExtensionPointImplicitActivationKind::OnContribution,
        allowed_entry_contracts: LYRICS_PROVIDER_COMPONENT_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: WASM_COMPONENT_RUNTIME,
        allowed_host_placements: SERVICE_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: Some(HostTopologyNode::ServerHost),
        runtime_dispatch_entry_contract: Some(EntryContract::LyricsProviderComponent),
        runtime_dispatch_handler_kind: Some(ExtensionPointRuntimeHandlerKind::LyricsProvider),
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::TagRuntimeContribution,
        manifest_key: "tag_runtime_contributions",
        label: "tag runtime contribution",
        payload_kind: ExtensionPointPayloadKind::Provider,
        index_kind: ExtensionPointIndexKind::Provider,
        implicit_activation: ExtensionPointImplicitActivationKind::OnContribution,
        allowed_entry_contracts: TAG_RUNTIME_CONTRIBUTION_COMPONENT_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: WASM_COMPONENT_RUNTIME,
        allowed_host_placements: SERVICE_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: Some(HostTopologyNode::ServerHost),
        runtime_dispatch_entry_contract: Some(EntryContract::TagRuntimeContributionComponent),
        runtime_dispatch_handler_kind: Some(
            ExtensionPointRuntimeHandlerKind::TagRuntimeContribution,
        ),
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::StorageProvider,
        manifest_key: "storage_runtime_contributions",
        label: "storage runtime contribution",
        payload_kind: ExtensionPointPayloadKind::Provider,
        index_kind: ExtensionPointIndexKind::Provider,
        implicit_activation: ExtensionPointImplicitActivationKind::OnContribution,
        allowed_entry_contracts: STORAGE_PROVIDER_COMPONENT_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: WASM_COMPONENT_RUNTIME,
        allowed_host_placements: SERVICE_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: Some(HostTopologyNode::ServerHost),
        runtime_dispatch_entry_contract: Some(EntryContract::StorageProviderComponent),
        runtime_dispatch_handler_kind: Some(ExtensionPointRuntimeHandlerKind::StorageProvider),
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::AiService,
        manifest_key: "ai_services",
        label: "ai service",
        payload_kind: ExtensionPointPayloadKind::Provider,
        index_kind: ExtensionPointIndexKind::Provider,
        implicit_activation: ExtensionPointImplicitActivationKind::OnContribution,
        allowed_entry_contracts: AI_SERVICE_COMPONENT_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: WASM_COMPONENT_RUNTIME,
        allowed_host_placements: SERVICE_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: Some(HostTopologyNode::ServerHost),
        runtime_dispatch_entry_contract: Some(EntryContract::AiServiceComponent),
        runtime_dispatch_handler_kind: Some(ExtensionPointRuntimeHandlerKind::AiService),
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::AudioProcessor,
        manifest_key: "audio_processors",
        label: "audio processor",
        payload_kind: ExtensionPointPayloadKind::Provider,
        index_kind: ExtensionPointIndexKind::Provider,
        implicit_activation: ExtensionPointImplicitActivationKind::OnContribution,
        allowed_entry_contracts: CORE_WASM_MODULE_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: WASM_MODULE_RUNTIME,
        allowed_host_placements: SERVICE_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: Some(HostTopologyNode::ServerHost),
        runtime_dispatch_entry_contract: None,
        runtime_dispatch_handler_kind: None,
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::WebviewPage,
        manifest_key: "webview_pages",
        label: "webview page",
        payload_kind: ExtensionPointPayloadKind::WebviewPage,
        index_kind: ExtensionPointIndexKind::WebviewPage,
        implicit_activation: ExtensionPointImplicitActivationKind::OnContribution,
        allowed_entry_contracts: WEBVIEW_BUNDLE_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: WEBVIEW_RUNTIME,
        allowed_host_placements: UI_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: Some(HostTopologyNode::AdminWebHost),
        runtime_dispatch_entry_contract: None,
        runtime_dispatch_handler_kind: None,
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::PlaybackHook,
        manifest_key: "playback_hooks",
        label: "playback hook",
        payload_kind: ExtensionPointPayloadKind::PlaybackHook,
        index_kind: ExtensionPointIndexKind::PlaybackHook,
        implicit_activation: ExtensionPointImplicitActivationKind::StartupAndOnContribution,
        allowed_entry_contracts: PLAYBACK_HOOK_COMPONENT_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: WASM_COMPONENT_RUNTIME,
        allowed_host_placements: SERVICE_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: Some(HostTopologyNode::ServerHost),
        runtime_dispatch_entry_contract: Some(EntryContract::PlaybackHookComponent),
        runtime_dispatch_handler_kind: Some(ExtensionPointRuntimeHandlerKind::PlaybackHook),
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::Theme,
        manifest_key: "themes",
        label: "theme",
        payload_kind: ExtensionPointPayloadKind::Asset,
        index_kind: ExtensionPointIndexKind::Asset,
        implicit_activation: ExtensionPointImplicitActivationKind::None,
        allowed_entry_contracts: RESOURCE_LIKE_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: RESOURCE_RUNTIME,
        allowed_host_placements: UI_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: None,
        runtime_dispatch_entry_contract: None,
        runtime_dispatch_handler_kind: None,
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::IconTheme,
        manifest_key: "icon_themes",
        label: "icon theme",
        payload_kind: ExtensionPointPayloadKind::Asset,
        index_kind: ExtensionPointIndexKind::Asset,
        implicit_activation: ExtensionPointImplicitActivationKind::None,
        allowed_entry_contracts: RESOURCE_LIKE_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: RESOURCE_RUNTIME,
        allowed_host_placements: UI_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: None,
        runtime_dispatch_entry_contract: None,
        runtime_dispatch_handler_kind: None,
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::AgentServer,
        manifest_key: "agent_servers",
        label: "agent server",
        payload_kind: ExtensionPointPayloadKind::AgentServer,
        index_kind: ExtensionPointIndexKind::AgentServer,
        implicit_activation: ExtensionPointImplicitActivationKind::OnContribution,
        allowed_entry_contracts: SYSTEM_NATIVE_TOOLCHAIN_CONTRACTS,
        allowed_extension_tiers: SYSTEM_TIER,
        allowed_runtime_kinds: NATIVE_RUNNER_RUNTIME,
        allowed_host_placements: SERVICE_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: Some(HostTopologyNode::AgentHelperHost),
        runtime_dispatch_entry_contract: None,
        runtime_dispatch_handler_kind: None,
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::AudioDspBackend,
        manifest_key: "audio_dsp_backends",
        label: "audio DSP backend",
        payload_kind: ExtensionPointPayloadKind::AudioDspBackend,
        index_kind: ExtensionPointIndexKind::AudioDspBackend,
        implicit_activation: ExtensionPointImplicitActivationKind::None,
        allowed_entry_contracts: SYSTEM_NATIVE_TOOLCHAIN_CONTRACTS,
        allowed_extension_tiers: SYSTEM_TIER,
        allowed_runtime_kinds: NATIVE_RUNNER_RUNTIME,
        allowed_host_placements: SYSTEM_PLACEMENT,
        required_entitlements: AUDIO_DSP_BACKEND_ENTITLEMENTS,
        typed_contract: Some("audio.pcm-window.v1"),
        preflight_probe: Some("audio_dsp_backend_probe.v1"),
        fail_closed_policy: Some("fallback_to_standard_crossfade"),
        topology_node: Some(HostTopologyNode::ServerHost),
        runtime_dispatch_entry_contract: None,
        runtime_dispatch_handler_kind: None,
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::Skill,
        manifest_key: "skills",
        label: "skill",
        payload_kind: ExtensionPointPayloadKind::Skill,
        index_kind: ExtensionPointIndexKind::Skill,
        implicit_activation: ExtensionPointImplicitActivationKind::OnContribution,
        allowed_entry_contracts: &[],
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: &[],
        allowed_host_placements: &[],
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: None,
        runtime_dispatch_entry_contract: None,
        runtime_dispatch_handler_kind: None,
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::McpServer,
        manifest_key: "mcp_servers",
        label: "MCP server",
        payload_kind: ExtensionPointPayloadKind::McpServer,
        index_kind: ExtensionPointIndexKind::McpServer,
        implicit_activation: ExtensionPointImplicitActivationKind::OnContribution,
        allowed_entry_contracts: MCP_SERVER_STDIO_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: NATIVE_RUNNER_RUNTIME,
        allowed_host_placements: &[],
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: None,
        runtime_dispatch_entry_contract: None,
        runtime_dispatch_handler_kind: None,
    },
    ExtensionPointDefinition {
        point: ExtensionPoint::UiSurface,
        manifest_key: "ui_surfaces",
        label: "NSH UI surface",
        payload_kind: ExtensionPointPayloadKind::UiSurface,
        index_kind: ExtensionPointIndexKind::UiSurface,
        implicit_activation: ExtensionPointImplicitActivationKind::OnContribution,
        allowed_entry_contracts: NSH_UI_SURFACE_CONTRACTS,
        allowed_extension_tiers: SANDBOX_TIER,
        allowed_runtime_kinds: NSH_RUNTIME,
        allowed_host_placements: UI_PLACEMENT,
        required_entitlements: EMPTY_ENTITLEMENTS,
        typed_contract: None,
        preflight_probe: None,
        fail_closed_policy: None,
        topology_node: Some(HostTopologyNode::NshUiHost),
        runtime_dispatch_entry_contract: None,
        runtime_dispatch_handler_kind: None,
    },
];

pub fn extension_point_definitions() -> &'static [ExtensionPointDefinition] {
    EXTENSION_POINT_DEFINITIONS
}

pub fn extension_point_definition(point: ExtensionPoint) -> &'static ExtensionPointDefinition {
    EXTENSION_POINT_DEFINITIONS
        .iter()
        .find(|definition| definition.point == point)
        .expect("extension point definition must exist")
}

pub fn extension_point_definition_for_manifest_key(
    manifest_key: &str,
) -> Option<&'static ExtensionPointDefinition> {
    EXTENSION_POINT_DEFINITIONS
        .iter()
        .find(|definition| definition.manifest_key == manifest_key)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn runtime_dispatch_entry_contract_is_defined_for_component_points_only() {
        let expected = BTreeSet::from([
            EntryContract::AudioProviderComponent,
            EntryContract::RemotePlayerComponent,
            EntryContract::LyricsProviderComponent,
            EntryContract::TagRuntimeContributionComponent,
            EntryContract::StorageProviderComponent,
            EntryContract::AiServiceComponent,
            EntryContract::PlaybackHookComponent,
        ]);
        let actual = extension_point_definitions()
            .iter()
            .filter_map(|definition| definition.runtime_dispatch_entry_contract())
            .collect::<BTreeSet<_>>();

        assert_eq!(actual, expected);
    }

    #[test]
    fn runtime_dispatch_handler_kind_tracks_component_points_only() {
        let expected = BTreeSet::from([
            ExtensionPointRuntimeHandlerKind::AudioProvider,
            ExtensionPointRuntimeHandlerKind::RemotePlayer,
            ExtensionPointRuntimeHandlerKind::LyricsProvider,
            ExtensionPointRuntimeHandlerKind::TagRuntimeContribution,
            ExtensionPointRuntimeHandlerKind::StorageProvider,
            ExtensionPointRuntimeHandlerKind::AiService,
            ExtensionPointRuntimeHandlerKind::PlaybackHook,
        ]);
        let actual = extension_point_definitions()
            .iter()
            .filter_map(|definition| definition.runtime_dispatch_handler_kind())
            .collect::<BTreeSet<_>>();

        assert_eq!(actual, expected);
    }

    #[test]
    fn runtime_dispatch_contract_and_handler_kind_stay_paired() {
        for definition in extension_point_definitions() {
            assert_eq!(
                definition.runtime_dispatch_entry_contract().is_some(),
                definition.runtime_dispatch_handler_kind().is_some(),
                "point {} should either declare both runtime dispatch entry contract and handler kind, or neither",
                definition.manifest_key
            );
        }
    }

    #[test]
    fn audio_dsp_backend_declares_system_native_governance_metadata() {
        let definition = extension_point_definition(ExtensionPoint::AudioDspBackend);

        assert_eq!(
            definition.allowed_extension_tiers(),
            &[crate::types::ExtensionTier::System]
        );
        assert_eq!(
            definition.allowed_runtime_kinds(),
            &[crate::types::RuntimeKind::NativeRunner]
        );
        assert_eq!(
            definition.allowed_host_placements(),
            &[crate::types::HostPlacement::System]
        );
        assert_eq!(
            definition.required_entitlements(),
            &[
                crate::types::ExtensionEntitlement::AudioDspProcessPcmWindow,
                crate::types::ExtensionEntitlement::ProcessRunnerSystemDsp,
            ]
        );
        assert_eq!(definition.typed_contract(), Some("audio.pcm-window.v1"));
        assert_eq!(
            definition.preflight_probe(),
            Some("audio_dsp_backend_probe.v1")
        );
        assert_eq!(
            definition.fail_closed_policy(),
            Some("fallback_to_standard_crossfade")
        );
    }
}
