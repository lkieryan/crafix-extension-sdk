use super::normalized::{
    ExtensionContributionRegistration, ExtensionPlacementInfo, ExtensionPoint,
};
use super::registry::{ExtensionPointDefinition, extension_point_definition};
use crate::types::*;
use std::collections::BTreeSet;

pub(super) fn normalize_placement(
    entry_kind: EntryKind,
    supported_hosts: &[HostKind],
    extension_kinds: &[ExtensionKind],
    contributions: &[ExtensionContributionRegistration],
    topology_affinity: ExtensionTopologyAffinity,
) -> ExtensionPlacementInfo {
    let mut preferred_topology_nodes = if entry_kind == EntryKind::Nsh {
        vec![HostTopologyNode::NshUiHost]
    } else {
        infer_topology_nodes_from_contributions(contributions)
    };
    if preferred_topology_nodes.is_empty() {
        preferred_topology_nodes =
            infer_topology_nodes_from_extension_kinds(entry_kind, extension_kinds, supported_hosts);
    }
    preferred_topology_nodes
        .retain(|node| supported_hosts.is_empty() || supported_hosts.contains(&node.host_kind()));

    let mut supported_topology_nodes = preferred_topology_nodes.clone();
    if supported_topology_nodes.is_empty() {
        supported_topology_nodes =
            infer_supported_topology_nodes(entry_kind, extension_kinds, supported_hosts);
    }

    supported_topology_nodes.retain(|node| supported_hosts.contains(&node.host_kind()));
    let mut preferred_host_kinds = infer_preferred_host_kinds(
        preferred_topology_nodes.as_slice(),
        extension_kinds,
        supported_hosts,
    );
    preferred_host_kinds.retain(|kind| supported_hosts.contains(kind));
    let supported_running_locations =
        topology_nodes_to_running_locations(supported_topology_nodes.as_slice());
    let preferred_running_locations =
        topology_nodes_to_running_locations(preferred_topology_nodes.as_slice());

    ExtensionPlacementInfo {
        preferred_host_kinds,
        topology_affinity,
        supported_topology_nodes,
        preferred_topology_nodes,
        supported_running_locations,
        preferred_running_locations,
    }
}

pub(super) fn normalize_extension_kinds(
    entry_kind: EntryKind,
    supported_hosts: &[HostKind],
    declared: &[ExtensionKind],
) -> Vec<ExtensionKind> {
    let source = if declared.is_empty() {
        infer_extension_kinds(entry_kind, supported_hosts)
    } else {
        declared.to_vec()
    };

    let mut out = Vec::new();
    for extension_kind in source {
        if !out.contains(&extension_kind) {
            out.push(extension_kind);
        }
    }
    out
}

pub(super) fn normalize_extension_tier(
    entry_kind: EntryKind,
    extension_kinds: &[ExtensionKind],
    contributions: &[ExtensionContributionRegistration],
) -> ExtensionTier {
    if let Some(tier) = infer_single_contribution_tier(contributions) {
        return tier;
    }

    if entry_kind == EntryKind::SystemNativeToolchain
        || extension_kinds.contains(&ExtensionKind::SystemNative)
    {
        ExtensionTier::System
    } else {
        ExtensionTier::Sandbox
    }
}

pub(super) fn normalize_runtime_kind(
    entry_kind: EntryKind,
    entry_contract: EntryContract,
    _contributions: &[ExtensionContributionRegistration],
) -> RuntimeKind {
    match entry_kind {
        EntryKind::Wasm if entry_contract.requires_component() => RuntimeKind::WasmComponent,
        EntryKind::Wasm => RuntimeKind::WasmModule,
        EntryKind::Webview => RuntimeKind::Webview,
        EntryKind::Nsh => RuntimeKind::Nsh,
        EntryKind::Resource => RuntimeKind::Resource,
        EntryKind::Builtin => RuntimeKind::Builtin,
        EntryKind::SystemNativeToolchain => RuntimeKind::NativeRunner,
        EntryKind::McpServerStdio => RuntimeKind::NativeRunner,
    }
}

pub(super) fn normalize_host_placement(
    placement: &ExtensionPlacementInfo,
    extension_kinds: &[ExtensionKind],
    contributions: &[ExtensionContributionRegistration],
) -> HostPlacement {
    if let Some(host_placement) = infer_single_contribution_host_placement(contributions) {
        return host_placement;
    }

    if extension_kinds.contains(&ExtensionKind::SystemNative) {
        return HostPlacement::System;
    }

    if extension_kinds.contains(&ExtensionKind::Workspace) {
        return HostPlacement::Workspace;
    }

    if placement
        .preferred_host_kinds
        .iter()
        .any(|host_kind| *host_kind == HostKind::Client)
    {
        HostPlacement::Ui
    } else {
        HostPlacement::Service
    }
}

pub(super) fn infer_required_entitlements(
    contributions: &[ExtensionContributionRegistration],
) -> Vec<ExtensionEntitlement> {
    let mut out = Vec::new();
    for definition in relevant_contribution_definitions(contributions) {
        for entitlement in definition.required_entitlements() {
            if !out.contains(entitlement) {
                out.push(*entitlement);
            }
        }
    }
    out
}

fn infer_single_contribution_tier(
    contributions: &[ExtensionContributionRegistration],
) -> Option<ExtensionTier> {
    let tiers = relevant_contribution_definitions(contributions)
        .into_iter()
        .flat_map(|definition| definition.allowed_extension_tiers().iter().copied())
        .collect::<BTreeSet<_>>();
    single_value(tiers)
}

fn infer_single_contribution_host_placement(
    contributions: &[ExtensionContributionRegistration],
) -> Option<HostPlacement> {
    let host_placements = relevant_contribution_definitions(contributions)
        .into_iter()
        .flat_map(|definition| definition.allowed_host_placements().iter().copied())
        .collect::<BTreeSet<_>>();
    single_value(host_placements)
}

fn relevant_contribution_definitions(
    contributions: &[ExtensionContributionRegistration],
) -> Vec<&'static ExtensionPointDefinition> {
    let non_command = contributions
        .iter()
        .filter(|contribution| contribution.point != ExtensionPoint::Command)
        .map(|contribution| extension_point_definition(contribution.point))
        .collect::<Vec<_>>();

    if !non_command.is_empty() {
        return non_command;
    }

    contributions
        .iter()
        .map(|contribution| extension_point_definition(contribution.point))
        .collect()
}

fn single_value<T: Copy>(values: BTreeSet<T>) -> Option<T> {
    if values.len() == 1 {
        values.into_iter().next()
    } else {
        None
    }
}

fn infer_topology_nodes_from_contributions(
    contributions: &[ExtensionContributionRegistration],
) -> Vec<HostTopologyNode> {
    let mut out = Vec::new();
    for contribution in contributions {
        if let Some(node) = extension_point_definition(contribution.point).topology_node {
            push_topology_node_once(&mut out, node);
        }
    }
    out
}

fn infer_topology_nodes_from_extension_kinds(
    entry_kind: EntryKind,
    extension_kinds: &[ExtensionKind],
    supported_hosts: &[HostKind],
) -> Vec<HostTopologyNode> {
    let mut out = Vec::new();

    if entry_kind == EntryKind::Nsh {
        return vec![HostTopologyNode::NshUiHost];
    }
    if entry_kind == EntryKind::Webview {
        push_topology_node_once(&mut out, HostTopologyNode::AdminWebHost);
    }

    for extension_kind in extension_kinds {
        match extension_kind {
            ExtensionKind::Ui | ExtensionKind::Web => {
                push_topology_node_once(&mut out, HostTopologyNode::AdminWebHost)
            }
            ExtensionKind::Workspace | ExtensionKind::Service => {
                push_topology_node_once(&mut out, HostTopologyNode::ServerHost)
            }
            ExtensionKind::SystemNative => {
                push_topology_node_once(&mut out, HostTopologyNode::ServerHost)
            }
        }
    }

    if out.is_empty() {
        for host_kind in supported_hosts {
            match host_kind {
                HostKind::Client => {
                    push_topology_node_once(&mut out, HostTopologyNode::AdminWebHost)
                }
                HostKind::Server => push_topology_node_once(&mut out, HostTopologyNode::ServerHost),
            }
        }
    }

    out
}

fn infer_supported_topology_nodes(
    entry_kind: EntryKind,
    extension_kinds: &[ExtensionKind],
    supported_hosts: &[HostKind],
) -> Vec<HostTopologyNode> {
    infer_topology_nodes_from_extension_kinds(entry_kind, extension_kinds, supported_hosts)
}

fn infer_preferred_host_kinds(
    preferred_topology_nodes: &[HostTopologyNode],
    extension_kinds: &[ExtensionKind],
    supported_hosts: &[HostKind],
) -> Vec<HostKind> {
    let mut out = Vec::new();

    for node in preferred_topology_nodes {
        push_host_kind_once(&mut out, node.host_kind());
    }

    for extension_kind in extension_kinds {
        match extension_kind {
            ExtensionKind::Ui | ExtensionKind::Web => {
                push_host_kind_once(&mut out, HostKind::Client)
            }
            ExtensionKind::Workspace | ExtensionKind::Service => {
                push_host_kind_once(&mut out, HostKind::Server)
            }
            ExtensionKind::SystemNative => push_host_kind_once(&mut out, HostKind::Server),
        }
    }

    for host_kind in supported_hosts {
        push_host_kind_once(&mut out, *host_kind);
    }

    out
}

fn topology_nodes_to_running_locations(
    topology_nodes: &[HostTopologyNode],
) -> Vec<crate::types::RunningLocationTarget> {
    let mut out = Vec::new();
    for node in topology_nodes {
        let target = node.running_location_target();
        if !out.contains(&target) {
            out.push(target);
        }
    }
    out
}

fn push_host_kind_once(host_kinds: &mut Vec<HostKind>, host_kind: HostKind) {
    if !host_kinds.contains(&host_kind) {
        host_kinds.push(host_kind);
    }
}

fn push_topology_node_once(
    topology_nodes: &mut Vec<HostTopologyNode>,
    topology_node: HostTopologyNode,
) {
    if !topology_nodes.contains(&topology_node) {
        topology_nodes.push(topology_node);
    }
}

fn infer_extension_kinds(
    entry_kind: EntryKind,
    supported_hosts: &[HostKind],
) -> Vec<ExtensionKind> {
    if matches!(entry_kind, EntryKind::Webview | EntryKind::Nsh) {
        return vec![ExtensionKind::Ui];
    }

    let supports_client = supported_hosts.contains(&HostKind::Client);
    let supports_server = supported_hosts.contains(&HostKind::Server);

    match (supports_client, supports_server) {
        (true, false) => vec![ExtensionKind::Ui],
        (false, true) => vec![ExtensionKind::Service],
        (true, true) => vec![ExtensionKind::Ui, ExtensionKind::Service],
        (false, false) => Vec::new(),
    }
}
