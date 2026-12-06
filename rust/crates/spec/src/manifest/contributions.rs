use crate::playback::PlaybackHookEventKind;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;
use std::collections::BTreeMap;

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionAgentServer {
    /// Display name shown in menus.
    pub name: String,
    /// Public when-clause that gates visibility/eligibility in control planes.
    #[serde(default)]
    pub when: Option<String>,
    /// Optional icon path relative to extension root.
    #[serde(default)]
    pub icon: Option<String>,
    /// Environment variables applied to all targets.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Per-target configuration keyed by `{os}-{arch}` (e.g. `darwin-aarch64`).
    pub targets: BTreeMap<String, ExtensionAgentServerTarget>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionAgentServerTarget {
    /// URL to download an archive (`.zip`, `.tar.gz`, `.tgz`).
    pub archive: String,
    /// Command to run, relative to the extracted archive; must be `./...` (or `node` in Zed).
    pub cmd: String,
    /// Command-line args.
    #[serde(default)]
    pub args: Vec<String>,
    /// Optional SHA-256 of the archive bytes.
    #[serde(default)]
    pub sha256: Option<String>,
    /// Target-specific environment overrides.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionCommand {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub when: Option<String>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionProvider {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub when: Option<String>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionWebViewPage {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub when: Option<String>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionPlaybackScene {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub when: Option<String>,
    pub preview: String,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExtensionSkillReferenceOperation {
    Read,
    List,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionSkill {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    /// Package-relative path to the skill instructions file.
    pub skill_md: String,
    /// Package-relative directories that contain files referenced by the skill.
    #[serde(default)]
    pub resource_roots: Vec<String>,
    /// Static file operations the host may offer while resolving skill references.
    #[serde(default)]
    pub reference_operations: Vec<ExtensionSkillReferenceOperation>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ExtensionMcpTransport {
    Http {
        endpoint: String,
    },
    LocalProcess {
        #[serde(default)]
        args: Vec<String>,
    },
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionMcpServer {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    pub transport: ExtensionMcpTransport,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionUiSurface {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub when: Option<String>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionPlaybackHook {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub when: Option<String>,
    /// If non-empty, the host only dispatches matching event kinds to this hook.
    #[serde(default)]
    pub events: Vec<PlaybackHookEventKind>,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionAudioDspBackend {
    pub title: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub when: Option<String>,
    pub kind: String,
    pub backend: String,
    pub runner: String,
    pub input_contract: String,
    pub output_contract: String,
    #[serde(default)]
    pub required_filters: Vec<String>,
    #[serde(default)]
    pub required_sample_formats: Vec<String>,
    #[serde(default)]
    pub max_channels: Option<u16>,
    #[serde(default)]
    pub max_window_ms: Option<u32>,
    #[serde(default)]
    pub timeout_ms: Option<u32>,
    #[serde(default)]
    pub license_notice_required: bool,
    #[serde(default)]
    pub source_offer_required: bool,
}

#[cfg_attr(feature = "codegen", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ExtensionContributes {
    #[serde(flatten)]
    points: BTreeMap<String, BTreeMap<String, Value>>,
}

impl ExtensionContributes {
    pub fn is_empty(&self) -> bool {
        self.points.values().all(BTreeMap::is_empty)
    }

    pub fn manifest_keys(&self) -> impl Iterator<Item = &str> {
        self.points.keys().map(String::as_str)
    }

    pub fn point_entries(&self, manifest_key: &str) -> Option<&BTreeMap<String, Value>> {
        self.points.get(manifest_key)
    }

    pub fn point_entries_as<T>(
        &self,
        manifest_key: &str,
    ) -> Result<BTreeMap<String, T>, serde_json::Error>
    where
        T: DeserializeOwned,
    {
        let Some(entries) = self.points.get(manifest_key) else {
            return Ok(BTreeMap::new());
        };
        let mut decoded = BTreeMap::new();
        for (contribution_id, payload) in entries {
            decoded.insert(
                contribution_id.clone(),
                serde_json::from_value(payload.clone())?,
            );
        }
        Ok(decoded)
    }

    pub fn insert<T>(
        &mut self,
        manifest_key: impl Into<String>,
        contribution_id: impl Into<String>,
        payload: T,
    ) -> Result<Option<Value>, serde_json::Error>
    where
        T: Serialize,
    {
        let payload = sanitize_manifest_value(serde_json::to_value(payload)?)
            .unwrap_or_else(|| Value::Object(Default::default()));
        Ok(self
            .points
            .entry(manifest_key.into())
            .or_default()
            .insert(contribution_id.into(), payload))
    }

    pub fn clear_point(&mut self, manifest_key: &str) {
        self.points.remove(manifest_key);
    }
}

fn sanitize_manifest_value(value: Value) -> Option<Value> {
    match value {
        Value::Null => None,
        Value::Array(values) => Some(Value::Array(
            values
                .into_iter()
                .filter_map(sanitize_manifest_value)
                .collect(),
        )),
        Value::Object(entries) => Some(Value::Object(
            entries
                .into_iter()
                .filter_map(|(key, value)| sanitize_manifest_value(value).map(|value| (key, value)))
                .collect(),
        )),
        other => Some(other),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contributes_roundtrip_via_manifest_key_container() {
        let mut contributes = ExtensionContributes::default();
        contributes
            .insert(
                "audio_runtime_contributions",
                "example",
                ExtensionProvider {
                    title: "Example".to_string(),
                    description: Some("Provider".to_string()),
                    when: Some("host.kind == server".to_string()),
                },
            )
            .expect("insert provider");

        let json = serde_json::to_value(&contributes).expect("serialize contributes");
        assert_eq!(
            json,
            serde_json::json!({
                "audio_runtime_contributions": {
                    "example": {
                        "title": "Example",
                        "description": "Provider",
                        "when": "host.kind == server"
                    }
                }
            })
        );

        let decoded =
            serde_json::from_value::<ExtensionContributes>(json).expect("deserialize contributes");
        let providers = decoded
            .point_entries_as::<ExtensionProvider>("audio_runtime_contributions")
            .expect("decode providers");
        assert_eq!(
            providers.get("example"),
            Some(&ExtensionProvider {
                title: "Example".to_string(),
                description: Some("Provider".to_string()),
                when: Some("host.kind == server".to_string()),
            })
        );
    }

    #[test]
    fn contributes_insert_omits_optional_none_fields() {
        let mut contributes = ExtensionContributes::default();
        contributes
            .insert(
                "lyrics_providers",
                "example",
                ExtensionProvider {
                    title: "Lyrics".to_string(),
                    description: None,
                    when: None,
                },
            )
            .expect("insert provider");

        let json = serde_json::to_value(&contributes).expect("serialize contributes");
        assert_eq!(
            json,
            serde_json::json!({
                "lyrics_providers": {
                    "example": {
                        "title": "Lyrics"
                    }
                }
            })
        );
    }
}
