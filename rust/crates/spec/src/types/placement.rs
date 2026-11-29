use serde::{Deserialize, Serialize};

use super::host_kind::HostKind;

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct HostTopologyInventoryDimension {
    pub key: String,
    pub value: String,
}

impl HostTopologyInventoryDimension {
    pub fn new(key: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            key: key.into(),
            value: value.into(),
        }
    }
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtensionTopologyAffinity {
    PreferCurrent,
    #[default]
    PreferPreferred,
    RequirePreferred,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostTopologyNode {
    ServerHost,
    AdminWebHost,
    NshUiHost,
    AgentHelperHost,
}

impl HostTopologyNode {
    pub fn key(self) -> &'static str {
        match self {
            Self::ServerHost => "server_host",
            Self::AdminWebHost => "admin_web_host",
            Self::NshUiHost => "nsh_ui_host",
            Self::AgentHelperHost => "agent_helper_host",
        }
    }

    pub fn host_kind(self) -> HostKind {
        match self {
            Self::ServerHost => HostKind::Server,
            Self::AdminWebHost | Self::NshUiHost => HostKind::Client,
            Self::AgentHelperHost => HostKind::Server,
        }
    }

    pub fn running_location_target(self) -> RunningLocationTarget {
        match self {
            Self::ServerHost => RunningLocationTarget::ServerProcess,
            Self::AdminWebHost => RunningLocationTarget::AdminWebview,
            Self::NshUiHost => RunningLocationTarget::NshSurface,
            Self::AgentHelperHost => RunningLocationTarget::AgentProcess,
        }
    }
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostTopologyInventorySource {
    CurrentHost,
    DeploymentInventory,
}

impl HostTopologyInventorySource {
    pub fn key(self) -> &'static str {
        match self {
            Self::CurrentHost => "current_host",
            Self::DeploymentInventory => "deployment_inventory",
        }
    }
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HostTopologyCandidateSource {
    CurrentHost,
    DeploymentInventory,
    CurrentAffinityGroup,
    CurrentCapabilities,
    CurrentPlacementDimension,
    PreferredTopology,
    PreferredRunningLocation,
    PreferredHostKind,
    SupportedTopology,
    SupportedRunningLocation,
    SupportedHostKind,
}

impl HostTopologyCandidateSource {
    pub fn key(self) -> &'static str {
        match self {
            Self::CurrentHost => "current_host",
            Self::DeploymentInventory => "deployment_inventory",
            Self::CurrentAffinityGroup => "current_affinity_group",
            Self::CurrentCapabilities => "current_capabilities",
            Self::CurrentPlacementDimension => "current_placement_dimension",
            Self::PreferredTopology => "preferred_topology",
            Self::PreferredRunningLocation => "preferred_running_location",
            Self::PreferredHostKind => "preferred_host_kind",
            Self::SupportedTopology => "supported_topology",
            Self::SupportedRunningLocation => "supported_running_location",
            Self::SupportedHostKind => "supported_host_kind",
        }
    }
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RunningLocationTarget {
    ServerProcess,
    AdminWebview,
    NshSurface,
    AgentProcess,
    None,
}

impl RunningLocationTarget {
    pub fn host_kind(self) -> Option<HostKind> {
        match self {
            Self::ServerProcess => Some(HostKind::Server),
            Self::AdminWebview | Self::NshSurface => Some(HostKind::Client),
            Self::AgentProcess => Some(HostKind::Server),
            Self::None => None,
        }
    }

    pub fn topology_node(self) -> Option<HostTopologyNode> {
        match self {
            Self::ServerProcess => Some(HostTopologyNode::ServerHost),
            Self::AdminWebview => Some(HostTopologyNode::AdminWebHost),
            Self::NshSurface => Some(HostTopologyNode::NshUiHost),
            Self::AgentProcess => Some(HostTopologyNode::AgentHelperHost),
            Self::None => None,
        }
    }
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HostTopologyInventoryNode {
    pub inventory_key: String,
    #[serde(default)]
    pub label: Option<String>,
    pub topology_node: HostTopologyNode,
    pub host_kind: HostKind,
    pub running_location_target: RunningLocationTarget,
    pub source: HostTopologyInventorySource,
    #[serde(default)]
    pub affinity_group: Option<String>,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub placement_dimensions: Vec<HostTopologyInventoryDimension>,
}

impl HostTopologyInventoryNode {
    pub fn from_topology_node(
        topology_node: HostTopologyNode,
        source: HostTopologyInventorySource,
    ) -> Self {
        Self {
            inventory_key: format!("{}:{}", source.key(), topology_node.key()),
            label: None,
            topology_node,
            host_kind: topology_node.host_kind(),
            running_location_target: topology_node.running_location_target(),
            source,
            affinity_group: None,
            capabilities: Vec::new(),
            placement_dimensions: Vec::new(),
        }
    }

    pub fn with_inventory_key(
        topology_node: HostTopologyNode,
        source: HostTopologyInventorySource,
        inventory_key: impl Into<String>,
    ) -> Self {
        let mut node = Self::from_topology_node(topology_node, source);
        node.inventory_key = inventory_key.into();
        node
    }

    pub fn with_label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn with_affinity_group(mut self, affinity_group: impl Into<String>) -> Self {
        self.affinity_group = Some(affinity_group.into());
        self
    }

    pub fn with_capabilities(mut self, capabilities: Vec<String>) -> Self {
        self.capabilities = capabilities;
        self
    }

    pub fn with_placement_dimension(
        mut self,
        key: impl Into<String>,
        value: impl Into<String>,
    ) -> Self {
        push_inventory_dimension_once(
            &mut self.placement_dimensions,
            HostTopologyInventoryDimension::new(key, value),
        );
        self
    }

    pub fn with_placement_dimensions(
        mut self,
        placement_dimensions: Vec<HostTopologyInventoryDimension>,
    ) -> Self {
        for dimension in placement_dimensions {
            push_inventory_dimension_once(&mut self.placement_dimensions, dimension);
        }
        self
    }

    pub fn resolved_placement_dimensions(&self) -> Vec<HostTopologyInventoryDimension> {
        let mut dimensions = Vec::new();
        if let Some(affinity_group) = self.affinity_group.as_ref() {
            push_inventory_dimension_once(
                &mut dimensions,
                HostTopologyInventoryDimension::new("affinity_group", affinity_group.clone()),
            );
        }
        for capability in &self.capabilities {
            push_inventory_dimension_once(
                &mut dimensions,
                HostTopologyInventoryDimension::new("capability", capability.clone()),
            );
        }
        for dimension in &self.placement_dimensions {
            push_inventory_dimension_once(&mut dimensions, dimension.clone());
        }
        dimensions
    }

    pub fn stable_key(&self) -> String {
        self.inventory_key.clone()
    }

    pub fn is_current_host(&self) -> bool {
        self.source == HostTopologyInventorySource::CurrentHost
    }
}

fn push_inventory_dimension_once(
    dimensions: &mut Vec<HostTopologyInventoryDimension>,
    dimension: HostTopologyInventoryDimension,
) {
    if dimensions.contains(&dimension) {
        return;
    }
    dimensions.push(dimension);
    dimensions.sort();
}
