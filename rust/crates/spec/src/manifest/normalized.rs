use semver::Version;
use serde::{Deserialize, Serialize};

use crate::ExtensionEntryRef;
use crate::playback::PlaybackHookEventKind;
use crate::types::{
    Capability, EntryContract, EntryKind, ExtensionEntitlement, ExtensionId, ExtensionKind,
    ExtensionTier, ExtensionTopologyAffinity, HostKind, HostPlacement, HostPlatform,
    HostTopologyNode, RunningLocationTarget, RuntimeKind,
};

use super::contributions::{
    ExtensionAgentServer, ExtensionAudioDspBackend, ExtensionCommand, ExtensionMcpServer,
    ExtensionPlaybackHook, ExtensionPlaybackScene, ExtensionProvider, ExtensionSkill,
    ExtensionUiSurface, ExtensionWebViewPage,
};
use super::registry::ExtensionPointRuntimeHandlerKind;
use super::schema::SchemaVersion;

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtensionPoint {
    Command,
    AudioProvider,
    RemotePlayer,
    LyricsProvider,
    TagRuntimeContribution,
    StorageProvider,
    AiService,
    AudioProcessor,
    WebviewPage,
    PlaybackScene,
    PlaybackHook,
    Theme,
    IconTheme,
    AgentServer,
    AudioDspBackend,
    Skill,
    McpServer,
    UiSurface,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ExtensionContributionRef {
    pub extension_id: ExtensionId,
    pub point: ExtensionPoint,
    pub contribution_id: String,
}

impl ExtensionContributionRef {
    pub fn new(
        extension_id: ExtensionId,
        point: ExtensionPoint,
        contribution_id: impl Into<String>,
    ) -> Self {
        Self {
            extension_id,
            point,
            contribution_id: contribution_id.into(),
        }
    }
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionAssetContribution {
    pub path: String,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExtensionContributionPayload {
    Command(ExtensionCommand),
    Provider(ExtensionProvider),
    WebviewPage(ExtensionWebViewPage),
    PlaybackScene(ExtensionPlaybackScene),
    PlaybackHook(ExtensionPlaybackHook),
    Asset(ExtensionAssetContribution),
    AgentServer(ExtensionAgentServer),
    AudioDspBackend(ExtensionAudioDspBackend),
    Skill(ExtensionSkill),
    McpServer(ExtensionMcpServer),
    UiSurface(ExtensionUiSurface),
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExtensionContributionRegistration {
    pub point: ExtensionPoint,
    pub contribution_id: String,
    pub entry_id: Option<String>,
    pub configuration_page: Option<String>,
    pub payload: ExtensionContributionPayload,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum ExtensionActivationEvent {
    Startup,
    OnCommand {
        command_id: String,
    },
    OnContribution {
        point: ExtensionPoint,
        contribution_id: String,
    },
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ExtensionActivationPlan {
    #[serde(default)]
    pub explicit_events: Vec<ExtensionActivationEvent>,
    #[serde(default)]
    pub implicit_events: Vec<ExtensionActivationEvent>,
    #[serde(default)]
    pub events: Vec<ExtensionActivationEvent>,
}

impl ExtensionActivationPlan {
    pub fn startup(&self) -> bool {
        self.events
            .iter()
            .any(|event| matches!(event, ExtensionActivationEvent::Startup))
    }

    pub fn is_empty(&self) -> bool {
        self.explicit_events.is_empty() && self.implicit_events.is_empty() && self.events.is_empty()
    }
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ExtensionPlacementInfo {
    #[serde(default)]
    pub preferred_host_kinds: Vec<HostKind>,
    #[serde(default)]
    pub topology_affinity: ExtensionTopologyAffinity,
    #[serde(default)]
    pub supported_topology_nodes: Vec<HostTopologyNode>,
    #[serde(default)]
    pub preferred_topology_nodes: Vec<HostTopologyNode>,
    #[serde(default)]
    pub supported_running_locations: Vec<RunningLocationTarget>,
    #[serde(default)]
    pub preferred_running_locations: Vec<RunningLocationTarget>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedExtensionPackage {
    pub schema_version: SchemaVersion,
    pub id: ExtensionId,
    pub name: String,
    pub version: Version,
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub repository: Option<String>,
    pub authors: Vec<String>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedExtensionEntry {
    pub entry_kind: EntryKind,
    pub entry_contract: EntryContract,
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings_schema: Option<String>,
    pub api_version: Version,
    #[cfg_attr(feature = "codegen", schemars(with = "Option<String>"))]
    pub nsh_version: Option<semver::VersionReq>,
    pub extension_kinds: Vec<ExtensionKind>,
    pub extension_tier: ExtensionTier,
    pub runtime_kind: RuntimeKind,
    pub host_placement: HostPlacement,
    pub required_entitlements: Vec<ExtensionEntitlement>,
    pub requested_capabilities: Vec<Capability>,
    pub supported_platforms: Vec<HostPlatform>,
    pub supported_hosts: Vec<HostKind>,
    pub builtin_only_platforms: Vec<HostPlatform>,
    pub placement: ExtensionPlacementInfo,
    pub runtime_handler: Option<ExtensionPointRuntimeHandlerKind>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NormalizedExtensionManifest {
    pub package: NormalizedExtensionPackage,
    #[serde(default)]
    pub entries: std::collections::BTreeMap<String, NormalizedExtensionEntry>,
    #[serde(default)]
    pub contributions: Vec<ExtensionContributionRegistration>,
    #[serde(default)]
    pub activation: ExtensionActivationPlan,
}

impl ExtensionContributionRegistration {
    pub fn reference(&self, extension_id: &ExtensionId) -> ExtensionContributionRef {
        ExtensionContributionRef::new(
            extension_id.clone(),
            self.point,
            self.contribution_id.clone(),
        )
    }

    pub fn entry_ref(&self, extension_id: &ExtensionId) -> Option<ExtensionEntryRef> {
        self.entry_id
            .as_ref()
            .map(|entry_id| ExtensionEntryRef::new(extension_id.as_str(), entry_id))
    }

    pub fn when(&self) -> Option<&str> {
        match &self.payload {
            ExtensionContributionPayload::Command(value) => value.when.as_deref(),
            ExtensionContributionPayload::Provider(value) => value.when.as_deref(),
            ExtensionContributionPayload::WebviewPage(value) => value.when.as_deref(),
            ExtensionContributionPayload::PlaybackScene(value) => value.when.as_deref(),
            ExtensionContributionPayload::PlaybackHook(value) => value.when.as_deref(),
            ExtensionContributionPayload::Asset(_) => None,
            ExtensionContributionPayload::AgentServer(value) => value.when.as_deref(),
            ExtensionContributionPayload::AudioDspBackend(value) => value.when.as_deref(),
            ExtensionContributionPayload::Skill(_) | ExtensionContributionPayload::McpServer(_) => {
                None
            }
            ExtensionContributionPayload::UiSurface(value) => value.when.as_deref(),
        }
    }

    pub fn title(&self) -> Option<&str> {
        match &self.payload {
            ExtensionContributionPayload::Command(value) => Some(value.title.as_str()),
            ExtensionContributionPayload::Provider(value) => Some(value.title.as_str()),
            ExtensionContributionPayload::WebviewPage(value) => Some(value.title.as_str()),
            ExtensionContributionPayload::PlaybackScene(value) => Some(value.title.as_str()),
            ExtensionContributionPayload::PlaybackHook(value) => Some(value.title.as_str()),
            ExtensionContributionPayload::Asset(_) => None,
            ExtensionContributionPayload::AgentServer(value) => Some(value.name.as_str()),
            ExtensionContributionPayload::AudioDspBackend(value) => Some(value.title.as_str()),
            ExtensionContributionPayload::Skill(value) => Some(value.title.as_str()),
            ExtensionContributionPayload::McpServer(value) => Some(value.title.as_str()),
            ExtensionContributionPayload::UiSurface(value) => Some(value.title.as_str()),
        }
    }

    pub fn description(&self) -> Option<&str> {
        match &self.payload {
            ExtensionContributionPayload::Command(value) => value.description.as_deref(),
            ExtensionContributionPayload::Provider(value) => value.description.as_deref(),
            ExtensionContributionPayload::WebviewPage(value) => value.description.as_deref(),
            ExtensionContributionPayload::PlaybackScene(value) => value.description.as_deref(),
            ExtensionContributionPayload::PlaybackHook(value) => value.description.as_deref(),
            ExtensionContributionPayload::Asset(_) => None,
            ExtensionContributionPayload::AgentServer(_) => None,
            ExtensionContributionPayload::AudioDspBackend(value) => value.description.as_deref(),
            ExtensionContributionPayload::Skill(value) => value.description.as_deref(),
            ExtensionContributionPayload::McpServer(value) => value.description.as_deref(),
            ExtensionContributionPayload::UiSurface(value) => value.description.as_deref(),
        }
    }

    pub fn relative_entry_path(&self) -> Option<&str> {
        match &self.payload {
            ExtensionContributionPayload::Asset(value) => Some(value.path.as_str()),
            _ => None,
        }
    }

    pub fn package_resource_paths(&self) -> Vec<&str> {
        match &self.payload {
            ExtensionContributionPayload::Asset(value) => vec![value.path.as_str()],
            ExtensionContributionPayload::PlaybackScene(value) => vec![value.preview.as_str()],
            ExtensionContributionPayload::Skill(value) => vec![value.skill_md.as_str()],
            _ => Vec::new(),
        }
    }

    pub fn package_resource_roots(&self) -> &[String] {
        match &self.payload {
            ExtensionContributionPayload::Skill(value) => &value.resource_roots,
            _ => &[],
        }
    }

    pub fn playback_events(&self) -> &[PlaybackHookEventKind] {
        match &self.payload {
            ExtensionContributionPayload::PlaybackHook(value) => value.events.as_slice(),
            _ => &[],
        }
    }

    pub fn agent_server_icon(&self) -> Option<&str> {
        match &self.payload {
            ExtensionContributionPayload::AgentServer(value) => value.icon.as_deref(),
            _ => None,
        }
    }
}
