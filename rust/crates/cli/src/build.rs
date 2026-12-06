use crate::project::{BuildEntry, LoadedProject, cargo, nsh, run};
use anyhow::{Context, bail};
use crafyx_extension_package::{PackageInventory, PackageLimits};
use extension_core::EntryContract;
use std::{
    collections::BTreeSet,
    fs,
    io::{BufRead, BufReader},
    path::{Path, PathBuf},
    process::Stdio,
};

pub fn build(
    project: &LoadedProject,
    output: &Path,
    target_dir: &Path,
    release: bool,
) -> anyhow::Result<PathBuf> {
    if output.exists() {
        bail!("build output already exists; choose a new output directory");
    }
    let parent = output
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    fs::create_dir_all(parent)?;
    fs::create_dir_all(target_dir)?;
    let target_dir = target_dir.canonicalize()?;
    let staging = tempfile::Builder::new()
        .prefix(".extension-build-")
        .tempdir_in(parent)?;
    for (id, source) in &project.build.entries {
        let entry = &project.manifest.entries[id];
        let path = entry
            .path
            .as_deref()
            .context("build entry requires an artifact path")?;
        let destination = staging.path().join(path);
        fs::create_dir_all(destination.parent().context("entry parent")?)?;
        match source {
            BuildEntry::Rust { manifest, package } => {
                let artifact = build_rust(
                    &project.source(manifest)?,
                    package,
                    entry.contract,
                    &target_dir,
                    release,
                )?;
                validate_wasm(&artifact, entry.contract, &entry.api_version.to_string())?;
                fs::copy(artifact, &destination)?;
            }
            BuildEntry::Nsh { directory } => {
                if destination
                    .file_name()
                    .is_none_or(|name| name != "bundle.js")
                {
                    bail!("NSH build entry must end in bundle.js");
                }
                let compiled = tempfile::Builder::new()
                    .prefix(".extension-nsh-")
                    .tempdir_in(&target_dir)?;
                let mut command = nsh();
                command
                    .arg("build")
                    .arg(project.source(directory)?)
                    .arg("--out")
                    .arg(compiled.path());
                if release {
                    command.arg("--release");
                }
                run(&mut command)?;
                copy_tree(compiled.path(), destination.parent().unwrap(), true)?;
            }
            BuildEntry::Artifact { path } => {
                let source = project.source(path)?;
                if entry.contract.is_wasm() {
                    validate_wasm(&source, entry.contract, &entry.api_version.to_string())?;
                }
                copy_new(&source, &destination)?;
            }
        }
    }
    for path in &project.manifest.assets {
        let source = project.source(path)?;
        let target = staging.path().join(path);
        if source.is_dir() {
            copy_tree(&source, &target, false)?;
        } else {
            copy_new(&source, &target)?;
        }
    }
    if let Some(icon) = &project.manifest.icon {
        let target = staging.path().join(icon);
        let svg = crafyx_extension_package::read_package_icon(&project.root, icon)?;
        if target.exists() {
            if crafyx_extension_package::read_package_icon(staging.path(), icon)? != svg {
                bail!("multiple build inputs produce {icon}");
            }
        } else {
            fs::create_dir_all(target.parent().context("icon destination has no parent")?)?;
            fs::write(target, svg)?;
        }
    }
    for schema in project.manifest.entries.values().filter_map(|entry| entry.settings_schema.as_ref()) {
        let target = staging.path().join(schema);
        if !target.exists() { copy_new(&project.source(schema)?, &target)?; }
    }
    copy_contribution_resources(project, staging.path())?;
    fs::write(
        staging.path().join("extension.toml"),
        toml::to_string_pretty(&project.manifest)?,
    )?;
    PackageInventory::read(staging.path(), PackageLimits::default())?;
    fs::rename(staging.path(), output)?;
    Ok(output.canonicalize()?)
}

fn copy_contribution_resources(project: &LoadedProject, staging: &Path) -> anyhow::Result<()> {
    let mut copied = BTreeSet::new();
    for contribution in &project.manifest.normalize()?.contributions {
        for path in contribution.package_resource_paths() {
            copy_contribution_file(project, staging, path, &mut copied)?;
        }
        for root in contribution.package_resource_roots() {
            let source = project.source(root)?;
            if !source.is_dir() {
                bail!("contribution resource root is not a directory: {root}");
            }
            for item in walkdir::WalkDir::new(source).follow_links(false).min_depth(1) {
                let item = item?;
                if item.file_type().is_symlink() {
                    bail!("contribution resource roots cannot contain symlinks");
                }
                if !item.file_type().is_file() {
                    continue;
                }
                let relative = item.path().strip_prefix(&project.root)?;
                let relative = relative
                    .components()
                    .map(|part| {
                        part.as_os_str()
                            .to_str()
                            .context("contribution resource path must be UTF-8")
                    })
                    .collect::<anyhow::Result<Vec<_>>>()?
                    .join("/");
                copy_contribution_file(project, staging, &relative, &mut copied)?;
            }
        }
    }
    Ok(())
}

fn copy_contribution_file(
    project: &LoadedProject,
    staging: &Path,
    relative: &str,
    copied: &mut BTreeSet<String>,
) -> anyhow::Result<()> {
    extension_core::manifest::validate_package_path(relative).map_err(anyhow::Error::msg)?;
    if !copied.insert(relative.to_owned()) {
        return Ok(());
    }
    let source = project.source(relative)?;
    let destination = staging.join(relative);
    if destination.exists() {
        if destination.is_file() && fs::read(&source)? == fs::read(&destination)? {
            return Ok(());
        }
        bail!("multiple build inputs produce {relative}");
    }
    copy_new(&source, &destination)
}

fn build_rust(
    manifest: &Path,
    package: &str,
    contract: EntryContract,
    target_dir: &Path,
    release: bool,
) -> anyhow::Result<PathBuf> {
    let metadata = cargo()
        .args([
            "metadata",
            "--format-version=1",
            "--no-deps",
            "--manifest-path",
        ])
        .arg(manifest)
        .output()?;
    if !metadata.status.success() {
        bail!(
            "Cargo metadata failed: {}",
            String::from_utf8_lossy(&metadata.stderr)
        );
    }
    let metadata: serde_json::Value = serde_json::from_slice(&metadata.stdout)?;
    let package_id = metadata["packages"]
        .as_array()
        .context("Cargo packages")?
        .iter()
        .find(|item| item["name"] == package)
        .and_then(|item| item["id"].as_str())
        .context("build package is not in the Cargo workspace")?;
    let target = if contract.requires_component() {
        "wasm32-wasip2"
    } else {
        "wasm32-wasip1"
    };
    let mut command = cargo();
    command
        .args([
            "build",
            "--locked",
            "--message-format=json-render-diagnostics",
            "--target",
            target,
            "--manifest-path",
        ])
        .arg(manifest)
        .args(["--package", package, "--target-dir"])
        .arg(target_dir);
    if release {
        command.arg("--release");
    }
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .context("starting Cargo")?;
    let mut artifacts = Vec::new();
    for line in BufReader::new(child.stdout.take().context("Cargo output")?).lines() {
        let line = line?;
        let message: serde_json::Value =
            serde_json::from_str(&line).context("invalid Cargo build message")?;
        if let Some(rendered) = message["message"]["rendered"].as_str() {
            eprint!("{rendered}");
        }
        if message["package_id"] != package_id
            || message["reason"] != "compiler-artifact"
            || !message["target"]["crate_types"]
                .as_array()
                .is_some_and(|types| types.iter().any(|kind| kind == "cdylib"))
        {
            continue;
        }
        for filename in message["filenames"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|value| value.as_str())
        {
            if filename.ends_with(".wasm") {
                artifacts.push(PathBuf::from(filename));
            }
        }
    }
    if !child.wait()?.success() {
        bail!("Cargo extension build failed");
    }
    if artifacts.len() != 1 {
        bail!(
            "expected exactly one WASM cdylib artifact, got {}",
            artifacts.len()
        );
    }
    Ok(artifacts.remove(0))
}

pub fn check(project: &LoadedProject, target_dir: &Path) -> anyhow::Result<()> {
    fs::create_dir_all(target_dir)?;
    for source in project.build.entries.values() {
        match source {
            BuildEntry::Rust { manifest, package } => run(cargo()
                .args(["test", "--locked", "--manifest-path"])
                .arg(project.source(manifest)?)
                .args(["--package", package, "--target-dir"])
                .arg(target_dir))?,
            BuildEntry::Nsh { directory } => {
                run(nsh().arg("check").arg(project.source(directory)?))?
            }
            BuildEntry::Artifact { .. } => {}
        }
    }
    let temp = tempfile::Builder::new()
        .prefix(".extension-check-")
        .tempdir_in(target_dir)?;
    build(project, &temp.path().join("package"), target_dir, false)?;
    println!("Extension contracts, tests and artifacts verified");
    Ok(())
}

fn copy_new(source: &Path, destination: &Path) -> anyhow::Result<()> {
    if fs::symlink_metadata(source)?.file_type().is_symlink() {
        bail!("source symlinks are not allowed");
    }
    if destination.exists() {
        bail!("multiple build inputs produce {}", destination.display());
    }
    fs::create_dir_all(destination.parent().context("artifact parent")?)?;
    fs::copy(source, destination)?;
    Ok(())
}

fn copy_tree(source: &Path, destination: &Path, nsh: bool) -> anyhow::Result<()> {
    for entry in walkdir::WalkDir::new(source)
        .follow_links(false)
        .min_depth(1)
    {
        let entry = entry?;
        if entry.file_type().is_symlink() {
            bail!("build input contains a symlink");
        }
        if !entry.file_type().is_file() {
            continue;
        }
        if nsh
            && entry
                .path()
                .extension()
                .is_some_and(|extension| extension == "nshc")
        {
            continue;
        }
        copy_new(
            entry.path(),
            &destination.join(entry.path().strip_prefix(source)?),
        )?;
    }
    Ok(())
}

fn validate_wasm(path: &Path, contract: EntryContract, version: &str) -> anyhow::Result<()> {
    let bytes = fs::read(path)?;
    wasmparser::Validator::new_with_features(wasmparser::WasmFeatures::all())
        .validate_all(&bytes)?;
    let expected_encoding = if contract.requires_component() {
        wasmparser::Encoding::Component
    } else {
        wasmparser::Encoding::Module
    };
    let mut depth = 0;
    let mut api_version = None;
    for payload in wasmparser::Parser::new(0).parse_all(&bytes) {
        match payload? {
            wasmparser::Payload::Version { encoding, .. }
                if depth == 0 && encoding != expected_encoding =>
            {
                bail!("WASM encoding does not match the entry contract")
            }
            wasmparser::Payload::ModuleSection { .. }
            | wasmparser::Payload::ComponentSection { .. } => depth += 1,
            wasmparser::Payload::End(_) if depth > 0 => depth -= 1,
            wasmparser::Payload::CustomSection(section)
                if section.name() == "crafix:api-version" =>
            {
                if api_version.replace(section.data().to_vec()).is_some() {
                    bail!("duplicate API version marker");
                }
            }
            _ => {}
        }
    }
    let contract =
        extension_core::api::wasm_api_contract(contract).context("entry is not a WASM contract")?;
    let version: semver::Version = version.parse()?;
    if !contract.supports(&version) {
        bail!("unsupported API version {version}");
    }
    let expected = [version.major, version.minor, version.patch]
        .into_iter()
        .map(u16::try_from)
        .collect::<Result<Vec<_>, _>>()?
        .into_iter()
        .flat_map(u16::to_be_bytes)
        .collect::<Vec<_>>();
    if api_version.as_ref() != Some(&expected) {
        bail!("WASM artifact has no matching {version} API marker");
    }
    if let Some(world) = contract.world {
        let temp = tempfile::tempdir()?;
        for (name, source) in crate::wit_snapshots::FILES {
            let Some(relative) = name.strip_prefix(&format!("{}/", contract.wit_snapshot)) else {
                continue;
            };
            let path = temp.path().join(relative);
            fs::create_dir_all(path.parent().context("WIT source parent")?)?;
            fs::write(path, source)?;
        }
        let mut resolve = wit_parser::Resolve::default();
        let (package, _) = resolve.push_dir(temp.path())?;
        let world = resolve.select_world(&[package], Some(world))?;
        let wit_component::DecodedWasm::Component(actual, actual_world) =
            wit_component::decode(&bytes)?
        else {
            bail!("expected an executable component");
        };
        let mut uses_wasi = false;
        for item in actual.worlds[actual_world].imports.values() {
            if let wit_parser::WorldItem::Interface { id, .. } = item {
                if let Some(package) = actual.interfaces[*id].package {
                    let name = &actual.packages[package].name;
                    if name.namespace == "wasi" {
                        let version = name
                            .version
                            .as_ref()
                            .context("WASI imports require an explicit version")?;
                        if version.major != 0
                            || version.minor != 2
                            || version.patch != 12
                            || !version.pre.is_empty()
                            || !version.build.is_empty()
                        {
                            bail!("unsupported WASI platform version {version}");
                        }
                        uses_wasi = true;
                    }
                }
            }
        }
        if uses_wasi {
            let platform = tempfile::tempdir()?;
            for (name, source) in crate::wit_snapshots::FILES {
                let Some(relative) = name.strip_prefix("platform/wasi-0.2.12/") else {
                    continue;
                };
                let path = platform.path().join(relative);
                fs::create_dir_all(path.parent().context("platform WIT parent")?)?;
                fs::write(path, source)?;
            }
            let (platform_package, _) = resolve.push_dir(platform.path())?;
            let platform_world = resolve.select_world(&[platform_package], Some("wasi-reactor"))?;
            resolve.merge_worlds(platform_world, world, &mut wit_parser::CloneMaps::default())?;
        }
        wit_component::targets(&resolve, world, &bytes)
            .context("WASM component does not implement the declared WIT world")?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use wasm_encoder::Section;

    fn marker(bytes: &mut Vec<u8>) {
        wasm_encoder::CustomSection {
            name: "crafix:api-version".into(),
            data: (&[0, 0, 0, 1, 0, 3][..]).into(),
        }
        .append_to(bytes);
    }

    #[test]
    fn verifies_actual_wit_world_and_rejects_duplicate_markers() {
        let temp = tempfile::tempdir().unwrap();
        for (name, source) in crate::wit_snapshots::FILES {
            let Some(relative) = name.strip_prefix("v0.1.3/") else {
                continue;
            };
            let file = temp.path().join(relative);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, source).unwrap();
        }
        let mut resolve = wit_parser::Resolve::default();
        let (package, _) = resolve.push_dir(temp.path()).unwrap();
        let world = resolve
            .select_world(&[package], Some("lyrics-provider"))
            .unwrap();
        let mut module =
            wit_component::dummy_module(&resolve, world, wit_parser::ManglingAndAbi::Standard32);
        wit_component::embed_component_metadata(
            &mut module,
            &resolve,
            world,
            wit_component::StringEncoding::UTF8,
        )
        .unwrap();
        marker(&mut module);
        let mut component = wit_component::ComponentEncoder::default()
            .module(&module)
            .unwrap()
            .validate(true)
            .encode()
            .unwrap();
        let path = temp.path().join("lyrics.wasm");
        fs::write(&path, &component).unwrap();
        validate_wasm(&path, EntryContract::LyricsProviderComponent, "0.1.3").unwrap();
        assert!(
            validate_wasm(&path, EntryContract::StorageProviderComponent, "0.1.3")
                .unwrap_err()
                .to_string()
                .contains("declared WIT world")
        );
        assert!(
            validate_wasm(&path, EntryContract::CoreWasmModule, "0.1.3")
                .unwrap_err()
                .to_string()
                .contains("encoding")
        );
        assert!(
            validate_wasm(&path, EntryContract::LyricsProviderComponent, "0.1.2")
                .unwrap_err()
                .to_string()
                .contains("matching 0.1.2 API marker")
        );
        marker(&mut component);
        fs::write(&path, component).unwrap();
        assert!(
            validate_wasm(&path, EntryContract::LyricsProviderComponent, "0.1.3")
                .unwrap_err()
                .to_string()
                .contains("duplicate API version marker")
        );
    }
}
