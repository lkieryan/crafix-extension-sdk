use anyhow::{Context, bail};
use extension_core::{EntryKind, ExtensionManifest};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Project {
    pub entries: BTreeMap<String, BuildEntry>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum BuildEntry {
    Rust { manifest: String, package: String },
    Nsh { directory: String },
    Artifact { path: String },
}

pub struct LoadedProject {
    pub root: PathBuf,
    pub manifest: ExtensionManifest,
    pub build: Project,
}

impl LoadedProject {
    pub fn read(path: &Path) -> anyhow::Result<Self> {
        let root = path.canonicalize()?;
        let manifest: ExtensionManifest =
            toml::from_str(&fs::read_to_string(root.join("extension.toml"))?)?;
        let normalized = manifest.normalize()?;
        let build: Project =
            toml::from_str(&fs::read_to_string(root.join("extension.build.toml"))?)?;
        if manifest.entries.keys().collect::<Vec<_>>() != build.entries.keys().collect::<Vec<_>>() {
            bail!("every executable entry requires exactly one build definition");
        }
        for (id, definition) in &build.entries {
            let runtime = normalized.entries[id].entry_kind;
            let valid = match definition {
                BuildEntry::Rust { .. } => runtime == EntryKind::Wasm,
                BuildEntry::Nsh { .. } => runtime == EntryKind::Nsh,
                BuildEntry::Artifact { .. } => true,
            };
            if !valid {
                bail!("entry {id} build kind disagrees with its contract");
            }
        }
        Ok(Self {
            root,
            manifest,
            build,
        })
    }
    pub fn source(&self, relative: &str) -> anyhow::Result<PathBuf> {
        extension_core::manifest::validate_package_path(relative).map_err(anyhow::Error::msg)?;
        let path = self.root.join(relative).canonicalize()?;
        if !path.starts_with(&self.root) {
            bail!("project source escapes its root");
        }
        Ok(path)
    }
}

pub fn run(command: &mut Command) -> anyhow::Result<()> {
    let program = command.get_program().to_string_lossy().into_owned();
    let status = command
        .status()
        .with_context(|| format!("starting {program}"))?;
    if !status.success() {
        bail!("{program} failed with {status}");
    }
    Ok(())
}

pub fn cargo() -> Command {
    Command::new(std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into()))
}
pub fn nsh() -> Command {
    Command::new(std::env::var_os("NSH").unwrap_or_else(|| "nsh".into()))
}
