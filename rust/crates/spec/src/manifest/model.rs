use std::collections::{BTreeMap, BTreeSet};

use semver::{Version, VersionReq};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use thiserror::Error;

use super::contributions::*;
use super::normalized::*;
use super::placement::*;
use super::registry::*;
use super::schema::SchemaVersion;
use crate::types::*;

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(deny_unknown_fields)]
pub struct ExtensionManifestActivation {
    #[serde(default)]
    pub events: Vec<ExtensionActivationEvent>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionEntry {
    pub contract: EntryContract,
    #[serde(default)]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings_schema: Option<String>,
    pub api_version: Version,
    #[serde(default)]
    #[cfg_attr(feature = "codegen", schemars(with = "Option<String>"))]
    pub nsh_version: Option<VersionReq>,
    pub supported_hosts: Vec<HostKind>,
    #[serde(default)]
    pub supported_platforms: Vec<HostPlatform>,
    #[serde(default)]
    pub builtin_only_platforms: Vec<HostPlatform>,
    #[serde(default)]
    pub extension_kinds: Vec<ExtensionKind>,
    #[serde(default)]
    pub topology_affinity: ExtensionTopologyAffinity,
    #[serde(default)]
    pub capabilities: Vec<Capability>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionManifest {
    pub schema_version: SchemaVersion,
    pub id: ExtensionId,
    pub name: String,
    pub version: Version,
    #[serde(default)]
    pub description: Option<String>,
    /// Package-relative path to a static SVG icon, for example `assets/icon.svg`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    #[serde(default)]
    pub repository: Option<String>,
    #[serde(default)]
    pub authors: Vec<String>,
    #[serde(default)]
    pub entries: BTreeMap<String, ExtensionEntry>,
    #[serde(default)]
    pub assets: Vec<String>,
    #[serde(default)]
    pub activation: ExtensionManifestActivation,
    #[serde(default)]
    pub contributes: ExtensionContributes,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ManifestNormalizeError {
    #[error("unsupported manifest schema {0}; expected 3")]
    UnsupportedSchema(u32),
    #[error("invalid manifest {field}: {reason}")]
    Invalid { field: String, reason: String },
    #[error("contribution point {manifest_key} is not registered")]
    UnknownContributionPoint { manifest_key: String },
    #[error(
        "contribution {manifest_key}.{contribution_id} has invalid {point_label} payload: {message}"
    )]
    InvalidContributionPayload {
        manifest_key: String,
        contribution_id: String,
        point_label: &'static str,
        message: String,
    },
}

fn invalid(field: impl Into<String>, reason: impl Into<String>) -> ManifestNormalizeError {
    ManifestNormalizeError::Invalid {
        field: field.into(),
        reason: reason.into(),
    }
}

impl ExtensionManifest {
    pub fn normalize(&self) -> Result<NormalizedExtensionManifest, ManifestNormalizeError> {
        if self.schema_version != SchemaVersion::CURRENT {
            return Err(ManifestNormalizeError::UnsupportedSchema(
                self.schema_version.0,
            ));
        }
        validate_identifier(self.id.as_str(), 200).map_err(|reason| invalid("id", reason))?;
        if self.name.trim().is_empty() {
            return Err(invalid("name", "must not be empty"));
        }
        if let Some(path) = &self.icon {
            validate_icon_path(path).map_err(|reason| invalid("icon", reason))?;
        }
        for path in &self.assets {
            validate_package_path(path).map_err(|reason| invalid("assets", reason))?;
        }
        let contributions = self.contributions()?;
        let mut entries = BTreeMap::new();
        for (id, entry) in &self.entries {
            validate_identifier(id, 128)
                .map_err(|reason| invalid(format!("entries.{id}"), reason))?;
            let bound: Vec<_> = contributions
                .iter()
                .filter(|value| value.entry_id.as_deref() == Some(id.as_str()))
                .cloned()
                .collect();
            entries.insert(id.clone(), normalize_entry(id, entry, &bound)?);
        }
        self.validate_bindings(&contributions)?;
        let explicit_events = dedupe(self.activation.events.clone());
        let implicit_events = dedupe(
            contributions
                .iter()
                .flat_map(|value| {
                    extension_point_definition(value.point)
                        .implicit_activation_events(&value.contribution_id)
                })
                .collect(),
        );
        for event in &explicit_events {
            let exists = match event {
                ExtensionActivationEvent::Startup => true,
                ExtensionActivationEvent::OnCommand { command_id } => {
                    contributions.iter().any(|c| {
                        c.point == ExtensionPoint::Command && c.contribution_id == *command_id
                    })
                }
                ExtensionActivationEvent::OnContribution {
                    point,
                    contribution_id,
                } => contributions
                    .iter()
                    .any(|c| c.point == *point && c.contribution_id == *contribution_id),
            };
            if !exists {
                return Err(invalid(
                    "activation",
                    "references an undeclared contribution",
                ));
            }
        }
        let events = dedupe(
            explicit_events
                .iter()
                .chain(&implicit_events)
                .cloned()
                .collect(),
        );
        Ok(NormalizedExtensionManifest {
            package: NormalizedExtensionPackage {
                schema_version: self.schema_version,
                id: self.id.clone(),
                name: self.name.clone(),
                version: self.version.clone(),
                description: self.description.clone(),
                icon: self.icon.clone(),
                repository: self.repository.clone(),
                authors: self.authors.clone(),
            },
            entries,
            contributions,
            activation: ExtensionActivationPlan {
                explicit_events,
                implicit_events,
                events,
            },
        })
    }

    fn contributions(
        &self,
    ) -> Result<Vec<ExtensionContributionRegistration>, ManifestNormalizeError> {
        let mut out = Vec::new();
        for key in self.contributes.manifest_keys() {
            let definition = extension_point_definition_for_manifest_key(key).ok_or_else(|| {
                ManifestNormalizeError::UnknownContributionPoint {
                    manifest_key: key.into(),
                }
            })?;
            for (id, raw) in self.contributes.point_entries(key).into_iter().flatten() {
                validate_identifier(id, 128)
                    .map_err(|reason| invalid(format!("contributes.{key}.{id}"), reason))?;
                let mut object = raw.as_object().cloned().ok_or_else(|| {
                    invalid(format!("contributes.{key}.{id}"), "expected an object")
                })?;
                let entry_id = take_binding(&mut object, "entry", key, id)?;
                let configuration_page = take_binding(&mut object, "configuration_page", key, id)?;
                let payload = decode_payload(definition, id, serde_json::Value::Object(object))?;
                out.push(ExtensionContributionRegistration {
                    point: definition.point,
                    contribution_id: id.clone(),
                    entry_id,
                    configuration_page,
                    payload,
                });
            }
        }
        Ok(out)
    }

    fn validate_bindings(
        &self,
        contributions: &[ExtensionContributionRegistration],
    ) -> Result<(), ManifestNormalizeError> {
        for contribution in contributions {
            let definition = extension_point_definition(contribution.point);
            let field = format!(
                "contributes.{}.{}",
                definition.manifest_key, contribution.contribution_id
            );
            validate_contribution_payload(&contribution.payload)
                .map_err(|reason| invalid(&field, reason))?;
            if matches!(contribution.payload, ExtensionContributionPayload::Skill(_))
                || matches!(
                    contribution.payload,
                    ExtensionContributionPayload::McpServer(ExtensionMcpServer {
                        transport: ExtensionMcpTransport::Http { .. },
                        ..
                    })
                )
            {
                if contribution.entry_id.is_some() || contribution.configuration_page.is_some() {
                    return Err(invalid(
                        field,
                        "static contributions do not bind executable entries",
                    ));
                }
                continue;
            }
            if matches!(contribution.payload, ExtensionContributionPayload::Asset(_)) {
                if contribution.entry_id.is_some() || contribution.configuration_page.is_some() {
                    return Err(invalid(
                        field,
                        "resource contributions do not have executable entries",
                    ));
                }
                if let Some(path) = contribution.relative_entry_path() {
                    validate_package_path(path).map_err(|reason| invalid(&field, reason))?;
                }
                continue;
            }
            let entry_id = contribution
                .entry_id
                .as_deref()
                .ok_or_else(|| invalid(&field, "requires an explicit entry"))?;
            let entry = self
                .entries
                .get(entry_id)
                .ok_or_else(|| invalid(&field, format!("unknown entry {entry_id}")))?;
            if !definition.supports_entry_contract(entry.contract) {
                return Err(invalid(
                    &field,
                    "entry contract does not implement this contribution",
                ));
            }
            if matches!(
                contribution.payload,
                ExtensionContributionPayload::McpServer(ExtensionMcpServer {
                    transport: ExtensionMcpTransport::LocalProcess { .. },
                    ..
                })
            ) {
                let program = entry.path.as_deref().ok_or_else(|| {
                    invalid(&field, "MCP stdio entries require a package program path")
                })?;
                if !entry.capabilities.iter().any(|capability| {
                    matches!(capability, Capability::ProcessExec { program: requested } if requested.as_ref() == program)
                }) {
                    return Err(invalid(
                        &field,
                        "MCP stdio requires an exact process_exec capability request for its entry path",
                    ));
                }
            }
            if let Some(page_id) = &contribution.configuration_page {
                if contribution.point != ExtensionPoint::AudioProvider {
                    return Err(invalid(
                        &field,
                        "configuration_page belongs to an audio provider",
                    ));
                }
                let page = self.entries.get(page_id).ok_or_else(|| {
                    invalid(&field, format!("unknown configuration page {page_id}"))
                })?;
                if page.contract != EntryContract::ConfigurationPage {
                    return Err(invalid(
                        &field,
                        "configuration_page must bind a configuration page entry",
                    ));
                }
            }
        }
        Ok(())
    }
}

fn normalize_entry(
    id: &str,
    entry: &ExtensionEntry,
    contributions: &[ExtensionContributionRegistration],
) -> Result<NormalizedExtensionEntry, ManifestNormalizeError> {
    let field = format!("entries.{id}");
    if entry.supported_hosts.is_empty() {
        return Err(invalid(&field, "supported_hosts must not be empty"));
    }
    if let Some(schema) = &entry.settings_schema {
        validate_package_path(schema)
            .map_err(|reason| invalid(format!("{field}.settings_schema"), reason))?;
    }
    if (entry.supported_platforms.contains(&HostPlatform::Web)
        && entry.contract != EntryContract::ConfigurationPage)
        || entry.builtin_only_platforms.contains(&HostPlatform::Web)
    {
        return Err(invalid(&field, "web requires a client configuration page"));
    }
    let entry_kind = entry_kind(entry.contract);
    if entry_kind == EntryKind::Resource {
        return Err(invalid(
            &field,
            "resources belong to assets or resource contributions",
        ));
    }
    if entry_kind != EntryKind::SystemNativeToolchain
        && entry.extension_kinds.contains(&ExtensionKind::SystemNative)
    {
        return Err(invalid(
            &field,
            "system_native affinity requires a system-native entry",
        ));
    }
    match (&entry.path, entry_kind) {
        (Some(path), _) => validate_package_path(path).map_err(|reason| invalid(&field, reason))?,
        (None, EntryKind::Builtin | EntryKind::SystemNativeToolchain) => {}
        (None, _) => return Err(invalid(&field, "requires a package-relative path")),
    }
    if let Some(api) = crate::api::wasm_api_contract(entry.contract) {
        if !api.supports(&entry.api_version) {
            return Err(invalid(
                &field,
                "unsupported API version for entry contract",
            ));
        }
    }
    if entry.contract == EntryContract::McpServerStdio && entry.api_version != Version::new(1, 0, 0)
    {
        return Err(invalid(&field, "unsupported MCP stdio entry API version"));
    }
    if entry_kind == EntryKind::Nsh {
        if entry
            .path
            .as_ref()
            .is_none_or(|path| !path.ends_with(".js"))
        {
            return Err(invalid(
                &field,
                "NSH entries must use a JavaScript source bundle",
            ));
        }
        let supported_api = match entry.contract {
            EntryContract::PlaybackScene => {
                entry.api_version == crate::scene::PLAYBACK_SCENE_API_VERSION
            }
            EntryContract::ConfigurationPage | EntryContract::NshUiSurface => {
                entry.api_version == Version::new(crate::page::PAGE_PROTOCOL_VERSION.into(), 0, 0)
                    || entry.api_version == crate::page::PAGE_ACTION_ICONS_API
            }
            _ => false,
        };
        if !supported_api {
            return Err(invalid(&field, "unsupported NSH entry API version"));
        }
        if entry.supported_hosts != [HostKind::Client] || entry.nsh_version.is_none() {
            return Err(invalid(
                &field,
                "NSH pages require client placement and nsh_version",
            ));
        }
        if entry.contract == EntryContract::PlaybackScene {
            if entry
                .settings_schema
                .as_ref()
                .is_some_and(|path| !path.ends_with(".toml"))
            {
                return Err(invalid(
                    &field,
                    "playback scene settings_schema must be TOML",
                ));
            }
            if entry
                .extension_kinds
                .iter()
                .any(|kind| *kind != ExtensionKind::Ui)
            {
                return Err(invalid(&field, "playback scenes require UI affinity"));
            }
            if entry.capabilities.iter().any(|capability| {
                !matches!(
                    capability,
                    Capability::PlaybackRead
                        | Capability::LyricsRead
                        | Capability::QueueRead
                        | Capability::ResourceRead
                        | Capability::PlaybackControl
                        | Capability::SettingsRead
                        | Capability::SettingsWrite
                )
            }) {
                return Err(invalid(
                    &field,
                    "playback scenes may request only scene-scoped capabilities",
                ));
            }
        }
    } else if entry.nsh_version.is_some() {
        return Err(invalid(&field, "nsh_version applies only to NSH pages"));
    }
    for kind in &entry.extension_kinds {
        let host = match kind {
            ExtensionKind::Ui | ExtensionKind::Web => HostKind::Client,
            ExtensionKind::Workspace | ExtensionKind::Service | ExtensionKind::SystemNative => {
                HostKind::Server
            }
        };
        if !entry.supported_hosts.contains(&host) {
            return Err(invalid(
                &field,
                "extension affinity contradicts supported_hosts",
            ));
        }
    }
    let extension_kinds =
        normalize_extension_kinds(entry_kind, &entry.supported_hosts, &entry.extension_kinds);
    let placement = normalize_placement(
        entry_kind,
        &entry.supported_hosts,
        &extension_kinds,
        contributions,
        entry.topology_affinity,
    );
    let extension_tier = normalize_extension_tier(entry_kind, &extension_kinds, contributions);
    let runtime_kind = normalize_runtime_kind(entry_kind, entry.contract, contributions);
    let host_placement = normalize_host_placement(&placement, &extension_kinds, contributions);
    for contribution in contributions {
        let definition = extension_point_definition(contribution.point);
        if contribution.point == ExtensionPoint::Command && entry.contract.is_wasm() {
            continue;
        }
        for (allowed, label) in [
            (
                definition.allowed_extension_tiers().is_empty()
                    || definition
                        .allowed_extension_tiers()
                        .contains(&extension_tier),
                "extension tier",
            ),
            (
                definition.allowed_runtime_kinds().is_empty()
                    || definition.allowed_runtime_kinds().contains(&runtime_kind),
                "runtime kind",
            ),
            (
                definition.allowed_host_placements().is_empty()
                    || definition
                        .allowed_host_placements()
                        .contains(&host_placement),
                "host placement",
            ),
        ] {
            if !allowed {
                return Err(invalid(
                    &field,
                    format!("{label} is not allowed by {}", definition.manifest_key),
                ));
            }
        }
    }
    let handlers: BTreeSet<_> = contributions
        .iter()
        .filter_map(|c| extension_point_definition(c.point).runtime_dispatch_handler_kind())
        .collect();
    if handlers.len() > 1 {
        return Err(invalid(
            &field,
            "one entry cannot have conflicting runtime handlers",
        ));
    }
    Ok(NormalizedExtensionEntry {
        entry_kind,
        entry_contract: entry.contract,
        path: entry.path.clone(),
        settings_schema: entry.settings_schema.clone(),
        api_version: entry.api_version.clone(),
        nsh_version: entry.nsh_version.clone(),
        extension_kinds,
        extension_tier,
        runtime_kind,
        host_placement,
        required_entitlements: infer_required_entitlements(contributions),
        requested_capabilities: entry.capabilities.clone(),
        supported_platforms: entry.supported_platforms.clone(),
        supported_hosts: entry.supported_hosts.clone(),
        builtin_only_platforms: entry.builtin_only_platforms.clone(),
        placement,
        runtime_handler: handlers.into_iter().next(),
    })
}

fn entry_kind(contract: EntryContract) -> EntryKind {
    match contract {
        EntryContract::ConfigurationPage
        | EntryContract::NshUiSurface
        | EntryContract::PlaybackScene => EntryKind::Nsh,
        EntryContract::WebviewBundle => EntryKind::Webview,
        EntryContract::ResourceBundle => EntryKind::Resource,
        EntryContract::BuiltinBundle => EntryKind::Builtin,
        EntryContract::SystemNativeToolchain => EntryKind::SystemNativeToolchain,
        EntryContract::McpServerStdio => EntryKind::McpServerStdio,
        _ => EntryKind::Wasm,
    }
}

pub fn validate_icon_path(path: &str) -> Result<(), &'static str> {
    validate_package_path(path)?;
    if std::path::Path::new(path)
        .extension()
        .and_then(|v| v.to_str())
        != Some("svg")
    {
        return Err("expected a package-relative .svg file");
    }
    Ok(())
}

pub fn validate_package_path(path: &str) -> Result<(), &'static str> {
    if path.is_empty()
        || path.contains('\\')
        || path.contains(':')
        || path.contains('\0')
        || path
            .split('/')
            .any(|part| part.is_empty() || part == "." || part == "..")
    {
        return Err(
            "expected a normalized relative path without empty, dot, parent, drive or backslash components",
        );
    }
    Ok(())
}

pub fn validate_mcp_endpoint(endpoint: &str) -> Result<(), &'static str> {
    let rest = endpoint
        .strip_prefix("https://")
        .or_else(|| endpoint.strip_prefix("http://"))
        .ok_or("expected an absolute HTTP or HTTPS endpoint")?;
    if endpoint
        .bytes()
        .any(|byte| byte.is_ascii_whitespace() || byte.is_ascii_control())
        || endpoint.contains('?')
        || endpoint.contains('#')
        || endpoint.contains('\\')
    {
        return Err(
            "endpoint contains unsupported query, fragment, whitespace, control, or backslash",
        );
    }
    let authority = rest.split(['/', '?']).next().unwrap_or_default();
    if authority.is_empty() || authority.contains('@') {
        return Err("endpoint must have a host and no embedded credentials");
    }
    let port = if let Some(bracketed) = authority.strip_prefix('[') {
        let (host, suffix) = bracketed
            .split_once(']')
            .ok_or("endpoint has an invalid host")?;
        if host.parse::<std::net::Ipv6Addr>().is_err() {
            return Err("endpoint has an invalid host");
        }
        let port = if suffix.is_empty() {
            None
        } else {
            Some(
                suffix
                    .strip_prefix(':')
                    .ok_or("endpoint has an invalid port")?,
            )
        };
        port
    } else {
        let (host, port) = match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        };
        if host.is_empty()
            || host.starts_with('.')
            || host.ends_with('.')
            || host.contains("..")
            || !host
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-'))
        {
            return Err("endpoint has an invalid host");
        }
        port
    };
    if let Some(port) = port
        && (port.is_empty() || port.parse::<u16>().is_err())
    {
        return Err("endpoint has an invalid port");
    }
    Ok(())
}

fn validate_contribution_payload(
    payload: &ExtensionContributionPayload,
) -> Result<(), &'static str> {
    match payload {
        ExtensionContributionPayload::PlaybackScene(scene) => {
            validate_package_path(&scene.preview)?;
            let extension = std::path::Path::new(&scene.preview)
                .extension()
                .and_then(|value| value.to_str());
            if scene.title.trim().is_empty()
                || !matches!(extension, Some("svg" | "png" | "jpg" | "jpeg" | "webp"))
            {
                return Err("playback scenes require a title and static preview image");
            }
        }
        ExtensionContributionPayload::Skill(skill) => {
            if skill.title.trim().is_empty() {
                return Err("skill title must not be empty");
            }
            validate_package_path(&skill.skill_md)?;
            if !skill.skill_md.ends_with("/SKILL.md") && skill.skill_md != "SKILL.md" {
                return Err("skill instructions path must name SKILL.md");
            }
            let mut roots = BTreeSet::new();
            for root in &skill.resource_roots {
                validate_package_path(root)?;
                if !roots.insert(root) {
                    return Err("skill resource roots must be unique");
                }
            }
            let mut operations = BTreeSet::new();
            for operation in &skill.reference_operations {
                if !operations.insert(*operation) {
                    return Err("skill reference operations must be unique");
                }
            }
        }
        ExtensionContributionPayload::McpServer(server) => {
            if server.title.trim().is_empty() {
                return Err("MCP server title must not be empty");
            }
            match &server.transport {
                ExtensionMcpTransport::Http { endpoint } => validate_mcp_endpoint(endpoint)?,
                ExtensionMcpTransport::LocalProcess { args } => {
                    if args.len() > 128
                        || args
                            .iter()
                            .any(|arg| arg.contains('\0') || arg.len() > 8192)
                        || args.iter().map(String::len).sum::<usize>() > 65536
                    {
                        return Err(
                            "MCP stdio arguments contain NUL or exceed the argument budget",
                        );
                    }
                }
            }
        }
        ExtensionContributionPayload::UiSurface(surface) if surface.title.trim().is_empty() => {
            return Err("UI surface title must not be empty");
        }
        _ => {}
    }
    Ok(())
}

fn validate_identifier(value: &str, max_length: usize) -> Result<(), &'static str> {
    let stem = value
        .split('.')
        .next()
        .unwrap_or_default()
        .to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
        || (stem.len() == 4
            && (stem.starts_with("COM") || stem.starts_with("LPT"))
            && matches!(stem.as_bytes()[3], b'1'..=b'9'));
    if value.is_empty()
        || value.ends_with('.')
        || reserved
        || value.len() > max_length
        || !value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
    {
        return Err("expected a bounded ASCII identifier without reserved filesystem semantics");
    }
    Ok(())
}

fn take_binding(
    object: &mut serde_json::Map<String, serde_json::Value>,
    name: &str,
    key: &str,
    id: &str,
) -> Result<Option<String>, ManifestNormalizeError> {
    object
        .remove(name)
        .map(|value| {
            value.as_str().map(str::to_owned).ok_or_else(|| {
                invalid(
                    format!("contributes.{key}.{id}.{name}"),
                    "expected an entry identifier",
                )
            })
        })
        .transpose()
}

fn decode<T: DeserializeOwned>(
    definition: &ExtensionPointDefinition,
    id: &str,
    value: serde_json::Value,
) -> Result<T, ManifestNormalizeError> {
    serde_json::from_value(value).map_err(|error| {
        ManifestNormalizeError::InvalidContributionPayload {
            manifest_key: definition.manifest_key.into(),
            contribution_id: id.into(),
            point_label: definition.label,
            message: error.to_string(),
        }
    })
}

fn decode_payload(
    definition: &ExtensionPointDefinition,
    id: &str,
    value: serde_json::Value,
) -> Result<ExtensionContributionPayload, ManifestNormalizeError> {
    Ok(match definition.payload_kind {
        ExtensionPointPayloadKind::Command => {
            ExtensionContributionPayload::Command(decode(definition, id, value)?)
        }
        ExtensionPointPayloadKind::Provider => {
            ExtensionContributionPayload::Provider(decode(definition, id, value)?)
        }
        ExtensionPointPayloadKind::WebviewPage => {
            ExtensionContributionPayload::WebviewPage(decode(definition, id, value)?)
        }
        ExtensionPointPayloadKind::PlaybackScene => {
            ExtensionContributionPayload::PlaybackScene(decode(definition, id, value)?)
        }
        ExtensionPointPayloadKind::PlaybackHook => {
            ExtensionContributionPayload::PlaybackHook(decode(definition, id, value)?)
        }
        ExtensionPointPayloadKind::Asset => {
            ExtensionContributionPayload::Asset(decode(definition, id, value)?)
        }
        ExtensionPointPayloadKind::AgentServer => {
            ExtensionContributionPayload::AgentServer(decode(definition, id, value)?)
        }
        ExtensionPointPayloadKind::AudioDspBackend => {
            ExtensionContributionPayload::AudioDspBackend(decode(definition, id, value)?)
        }
        ExtensionPointPayloadKind::Skill => {
            ExtensionContributionPayload::Skill(decode(definition, id, value)?)
        }
        ExtensionPointPayloadKind::McpServer => {
            ExtensionContributionPayload::McpServer(decode(definition, id, value)?)
        }
        ExtensionPointPayloadKind::UiSurface => {
            ExtensionContributionPayload::UiSurface(decode(definition, id, value)?)
        }
    })
}

fn dedupe(events: Vec<ExtensionActivationEvent>) -> Vec<ExtensionActivationEvent> {
    let mut out = Vec::new();
    for event in events {
        if !out.contains(&event) {
            out.push(event);
        }
    }
    out
}
