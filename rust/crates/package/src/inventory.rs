use crate::signature::{
    CHECKSUMS_FILENAME, Checksums, PackageSignature, SIGNATURE_FILENAME, TrustedKeys, digest,
};
use anyhow::{Context, bail};
use extension_core::{ExtensionManifest, NormalizedExtensionManifest};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy)]
pub struct PackageLimits {
    pub max_files: usize,
    pub max_file_bytes: u64,
    pub max_total_bytes: u64,
}
impl Default for PackageLimits {
    fn default() -> Self {
        Self {
            max_files: 4096,
            max_file_bytes: 128 * 1024 * 1024,
            max_total_bytes: 512 * 1024 * 1024,
        }
    }
}

pub struct PackageInventory {
    pub manifest: ExtensionManifest,
    pub normalized: NormalizedExtensionManifest,
    pub files: BTreeMap<String, PathBuf>,
}

impl PackageInventory {
    pub fn read(root: &Path, limits: PackageLimits) -> anyhow::Result<Self> {
        let metadata = fs::symlink_metadata(root)?;
        if !metadata.is_dir() || metadata.file_type().is_symlink() {
            bail!("package root must be a real directory");
        }
        let mut files = BTreeMap::new();
        let mut collision_keys = BTreeSet::new();
        let mut total = 0u64;
        for item in WalkDir::new(root).follow_links(false).min_depth(1) {
            let item = item?;
            if item.file_type().is_symlink() {
                bail!("package symlink is forbidden");
            }
            let name = item
                .path()
                .strip_prefix(root)?
                .components()
                .map(|part| {
                    part.as_os_str()
                        .to_str()
                        .context("package path is not UTF-8")
                })
                .collect::<anyhow::Result<Vec<_>>>()?
                .join("/");
            safe_path(&name)?;
            if !collision_keys.insert(name.to_lowercase()) {
                bail!("case-colliding package paths");
            }
            if item.file_type().is_dir() {
                continue;
            }
            if !item.file_type().is_file() {
                bail!("unsupported package file type");
            }
            let size = item.metadata()?.len();
            total = total.checked_add(size).context("package size overflow")?;
            if size > limits.max_file_bytes
                || total > limits.max_total_bytes
                || files.len() >= limits.max_files
            {
                bail!("package exceeds resource limits");
            }
            files.insert(name, item.into_path());
        }
        let manifest_path = files
            .get("extension.toml")
            .context("missing extension.toml")?;
        let manifest: ExtensionManifest = toml::from_str(&fs::read_to_string(manifest_path)?)
            .context("invalid extension manifest")?;
        let normalized = manifest.normalize()?;
        if let Some(icon) = &manifest.icon {
            crate::read_package_icon(root, icon)
                .with_context(|| format!("invalid package icon {icon}"))?;
        }
        for entry in normalized.entries.values() {
            if let Some(schema) = &entry.settings_schema {
                let file = files
                    .get(schema)
                    .with_context(|| format!("missing settings schema {schema}"))?;
                if fs::metadata(file)?.len() > 1024 * 1024 {
                    bail!("settings schema exceeds 1 MiB: {schema}");
                }
                if entry.entry_contract == extension_core::EntryContract::PlaybackScene {
                    let schema_value: extension_core::scene_settings::SceneSettingsSchema =
                        toml::from_str(&fs::read_to_string(file)?)
                            .with_context(|| format!("invalid scene settings schema {schema}"))?;
                    schema_value
                        .validate()
                        .with_context(|| format!("invalid scene settings schema {schema}"))?;
                } else {
                    let _: serde_json::Map<String, serde_json::Value> =
                        serde_json::from_reader(fs::File::open(file)?)
                            .with_context(|| format!("invalid settings schema {schema}"))?;
                }
            }
            if let Some(path) = &entry.path {
                if !files.contains_key(path) {
                    bail!("missing entry artifact {path}");
                }
                if entry.entry_kind == extension_core::EntryKind::Nsh {
                    if entry.entry_contract == extension_core::EntryContract::PlaybackScene {
                        validate_scene_sources(path, &files)?;
                    } else {
                        fs::read_to_string(&files[path])
                            .context("NSH entry must be UTF-8 JavaScript source")?;
                    }
                }
            }
        }
        for asset in &manifest.assets {
            if !files.contains_key(asset)
                && !files
                    .keys()
                    .any(|file| file.starts_with(&format!("{asset}/")))
            {
                bail!("missing declared asset {asset}");
            }
        }
        for contribution in &normalized.contributions {
            if let extension_core::ExtensionContributionPayload::PlaybackScene(scene) =
                &contribution.payload
            {
                let preview = files
                    .get(&scene.preview)
                    .with_context(|| format!("missing scene preview {}", scene.preview))?;
                if fs::metadata(preview)?.len()
                    > extension_core::scene::MAX_SCENE_PREVIEW_BYTES as u64
                {
                    bail!("scene preview exceeds 1 MiB: {}", scene.preview);
                }
                if scene.preview.ends_with(".svg") {
                    crate::read_package_icon(root, &scene.preview)
                        .context("invalid scene preview")?;
                }
            }
            for path in contribution.package_resource_paths() {
                if !files.contains_key(path) {
                    bail!("missing contribution resource {path}");
                }
                if matches!(
                    contribution.payload,
                    extension_core::ExtensionContributionPayload::Skill(_)
                ) && path.ends_with("SKILL.md")
                {
                    fs::read_to_string(&files[path])
                        .with_context(|| format!("skill instructions must be UTF-8: {path}"))?;
                }
            }
            for root in contribution.package_resource_roots() {
                let prefix = format!("{root}/");
                if !files.keys().any(|path| path.starts_with(&prefix)) {
                    bail!("missing skill resource root {root}");
                }
            }
        }
        if files.keys().any(|path| path.ends_with(".nshc")) {
            bail!("untrusted NSH bytecode is forbidden; package JavaScript source bundles");
        }
        Ok(Self {
            manifest,
            normalized,
            files,
        })
    }
}

fn validate_scene_sources(entry: &str, files: &BTreeMap<String, PathBuf>) -> anyhow::Result<()> {
    use extension_core::scene::{MAX_SCENE_CHUNKS, MAX_SCENE_SOURCE_BYTES};

    let prefix = entry
        .rsplit_once('/')
        .map_or(String::new(), |(directory, _)| format!("{directory}/"));
    let declaration = format!("{prefix}capabilities.json");
    let file = files
        .get(&declaration)
        .with_context(|| format!("missing scene capabilities {declaration}"))?;
    if fs::metadata(file)?.len() > MAX_SCENE_SOURCE_BYTES as u64 {
        bail!("scene capabilities exceeds 8 MiB: {declaration}");
    }
    let capabilities: serde_json::Value = serde_json::from_reader(fs::File::open(file)?)
        .with_context(|| format!("invalid scene capabilities {declaration}"))?;
    let allows_scene_channel = match capabilities.get("host") {
        Some(serde_json::Value::Bool(all)) => *all,
        Some(serde_json::Value::Array(grants)) => grants
            .iter()
            .map(serde_json::Value::as_str)
            .collect::<Option<Vec<_>>>()
            .is_some_and(|grants| {
                grants.iter().all(|grant| {
                    let name = grant.strip_suffix('*').unwrap_or(grant);
                    (*grant == "*" || (1..=128).contains(&name.len()))
                        && name.bytes().all(|byte| {
                            byte.is_ascii_alphanumeric()
                                || matches!(byte, b'_' | b'.' | b':' | b'-')
                        })
                        && !name.contains("..")
                }) && grants.iter().any(|grant| match grant.strip_suffix('*') {
                    Some(prefix) => {
                        extension_core::scene::PLAYBACK_SCENE_CHANNEL.starts_with(prefix)
                    }
                    None => *grant == extension_core::scene::PLAYBACK_SCENE_CHANNEL,
                })
            }),
        _ => false,
    };
    if !allows_scene_channel {
        bail!("scene capabilities did not declare its host channel: {declaration}");
    }
    let source_map = format!("{entry}.map");
    let mut source_bytes = 0u64;
    let mut chunks = 0usize;
    for (name, file) in files {
        let Some(relative) = name.strip_prefix(&prefix) else {
            continue;
        };
        let size = fs::metadata(file)?.len();
        if name == entry || relative.ends_with(".js") {
            if relative.contains('/') {
                bail!("scene JavaScript must share its entry directory: {name}");
            }
            if name != entry {
                chunks += 1;
                if chunks > MAX_SCENE_CHUNKS {
                    bail!("scene chunk count exceeds budget");
                }
            }
            source_bytes = source_bytes
                .checked_add(size)
                .context("scene source size overflow")?;
            if source_bytes > MAX_SCENE_SOURCE_BYTES as u64 {
                bail!("scene JavaScript source exceeds 8 MiB");
            }
            fs::read_to_string(file)
                .with_context(|| format!("scene JavaScript must be UTF-8: {name}"))?;
        } else if name == &source_map || relative.starts_with("assets/") {
            if size > MAX_SCENE_SOURCE_BYTES as u64 {
                bail!("scene source map or asset exceeds 8 MiB: {name}");
            }
            if name == &source_map {
                fs::read_to_string(file).context("scene source map must be UTF-8")?;
            }
        }
    }
    Ok(())
}

pub fn verify_directory(
    root: &Path,
    trusted: &TrustedKeys,
    limits: PackageLimits,
) -> anyhow::Result<PackageInventory> {
    let inventory = verify_integrity(root, limits)?;
    let checksums_bytes = fs::read(root.join(CHECKSUMS_FILENAME))?;
    let signature: PackageSignature =
        serde_json::from_slice(&fs::read(root.join(SIGNATURE_FILENAME))?)?;
    trusted.verify(&checksums_bytes, &signature)?;
    Ok(inventory)
}

pub fn verify_integrity(root: &Path, limits: PackageLimits) -> anyhow::Result<PackageInventory> {
    let inventory = PackageInventory::read(root, limits)?;
    let checksums_path = inventory.files.get(CHECKSUMS_FILENAME);
    let signature_path = inventory.files.get(SIGNATURE_FILENAME);
    let (checksums_path, signature_path) = match (checksums_path, signature_path) {
        (None, None) => return Ok(inventory),
        (Some(checksums), Some(signature)) => (checksums, signature),
        _ => bail!("package signing metadata must contain both checksums and signature"),
    };
    let checksums_bytes = fs::read(checksums_path)?;
    let signature: PackageSignature = serde_json::from_slice(&fs::read(signature_path)?)?;
    signature.validate()?;
    let checksums: Checksums = serde_json::from_slice(&checksums_bytes)?;
    if checksums.schema_version != 1 {
        bail!("unsupported checksum schema");
    }
    let actual: BTreeSet<_> = inventory
        .files
        .keys()
        .filter(|name| name.as_str() != CHECKSUMS_FILENAME && name.as_str() != SIGNATURE_FILENAME)
        .cloned()
        .collect();
    if actual != checksums.files.keys().cloned().collect() {
        bail!("checksum inventory must cover every package file exactly");
    }
    for (name, expected) in checksums.files {
        safe_path(&name)?;
        if digest(&fs::read(&inventory.files[&name])?) != expected {
            bail!("checksum mismatch for {name}");
        }
    }
    Ok(inventory)
}

pub(crate) fn safe_path(path: &str) -> anyhow::Result<()> {
    extension_core::manifest::validate_package_path(path).map_err(anyhow::Error::msg)?;
    for part in path.split('/') {
        if part.ends_with(['.', ' ']) || part.chars().any(char::is_control) {
            bail!("nonportable package path");
        }
        let stem = part
            .split('.')
            .next()
            .unwrap_or_default()
            .to_ascii_uppercase();
        if matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
            || (stem.len() == 4
                && (stem.starts_with("COM") || stem.starts_with("LPT"))
                && matches!(stem.as_bytes()[3], b'1'..=b'9'))
        {
            bail!("reserved package path");
        }
    }
    Ok(())
}
