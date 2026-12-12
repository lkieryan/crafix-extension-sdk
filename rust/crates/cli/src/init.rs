use crate::project::{cargo, nsh, run};
use anyhow::{Context, bail};
use std::{fs, path::Path};

pub fn init(
    destination: &Path,
    sdk: Option<&Path>,
    template: &str,
    sdk_version: Option<&str>,
    nsh_version: &semver::Version,
) -> anyhow::Result<()> {
    if sdk_version.is_some() && template != "playback-scene" {
        bail!("--sdk-version applies to the playback-scene UI module");
    }
    let ui_version =
        semver::Version::parse(sdk_version.unwrap_or("0.4.0")).context("invalid UI SDK version")?;
    let supported = semver::VersionReq::parse(">=0.7.0, <0.10.0")?;
    if !supported.matches(nsh_version) || !nsh_version.build.is_empty() {
        bail!(
            "unsupported --nsh-version {nsh_version}. Expected MAJOR.MINOR.PATCH matching {supported}"
        );
    }
    if destination.exists() {
        bail!("destination already exists");
    }
    let name = destination
        .file_name()
        .and_then(|name| name.to_str())
        .context("project name must be UTF-8")?;
    if name.len() > 64
        || name.is_empty()
        || !name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        || !name.as_bytes()[0].is_ascii_lowercase()
    {
        bail!(
            "project name must start with a lowercase letter and contain lowercase letters, digits or hyphens"
        );
    }
    let sdk = sdk.map(Path::canonicalize).transpose()?;
    if let Some(sdk) = &sdk {
        if !sdk.join("nsh.json").is_file() || !sdk.join("rust/crates/sdk-rs/Cargo.toml").is_file() {
            bail!(
                "sdk path must point to a complete Crafyx SDK checkout or release source archive"
            );
        }
    }
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let temp = tempfile::Builder::new()
        .prefix(".extension-init-")
        .tempdir_in(parent)?;
    let root = temp.path();
    if template == "playback-scene" {
        write_scene(root, name, sdk.as_deref(), &ui_version, nsh_version)?;
        run(nsh().arg("check").arg(root.join("ui")))?;
        fs::rename(root, destination).context("publishing initialized scene project")?;
        println!("Created {}", destination.display());
        return Ok(());
    }
    for directory in ["core/src", "ui", "assets"] {
        fs::create_dir_all(root.join(directory))?;
    }
    let rust_dependency = match &sdk {
        Some(sdk) => format!(
            "path = {}",
            toml::Value::String(
                sdk.join("rust/crates/sdk-rs")
                    .to_string_lossy()
                    .into_owned()
            )
        ),
        None => "git = \"https://github.com/lkieryan/crafix-extension-sdk.git\", tag = \"v0.3.0\""
            .replace("\\\"", "\""),
    };
    fs::write(
        root.join("core/Cargo.toml"),
        format!(
            r#"[package]
name = "{name}"
version = "0.1.0"
edition = "2024"
[lib]
crate-type = ["cdylib", "rlib"]
[workspace]
[dependencies]
extension-sdk = {{ version = "0.3.0", {rust_dependency}, features = ["component-music-provider"] }}
"#
        ),
    )?;
    fs::write(
        root.join("core/src/lib.rs"),
        include_str!("../templates/core.rs").replace("{{name}}", name),
    )?;
    fs::write(
        root.join("ui/configuration.tsx"),
        include_str!("../templates/configuration.tsx").replace("{{name}}", name),
    )?;
    fs::write(
        root.join("README.md"),
        include_str!("../templates/README.md").replace("{{name}}", name),
    )?;
    let ui_dependency = match &sdk {
        Some(path) => serde_json::json!({"path": path.to_str().context("SDK path must be UTF-8")?}),
        None => serde_json::json!({"github": "lkieryan/crafix-extension-sdk", "tag": "v0.3.0"}),
    };
    fs::write(
        root.join("ui/nsh.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "name": name, "entry": "configuration.tsx", "capabilities": { "host": [extension_core::page::PAGE_CHANNEL] },
            "dependencies": { "crafyx-extension-ui": ui_dependency }
        }))?,
    )?;
    fs::write(
        root.join("ui/tsconfig.json"),
        "{\"extends\":\"./.nsh/tsconfig.json\",\"compilerOptions\":{\"strict\":true},\"include\":[\"**/*.tsx\"]}\n",
    )?;
    fs::write(
        root.join(".gitignore"),
        "target/\ndist/\n.nsh/\n**/.nsh/\n.env\n*.key\n",
    )?;
    fs::write(
        root.join("extension.toml"),
        format!(
            r#"schema_version = 3
id = "local.{name}"
name = "{name}"
version = "0.1.0"
assets = []
[entries.source]
contract = "audio_provider_component"
path = "core/source.wasm"
api_version = "0.3.0"
supported_hosts = ["client", "server"]
[entries.configuration]
contract = "configuration_page"
path = "ui/bundle.js"
api_version = "2.1.0"
nsh_version = "={nsh_version}"
supported_hosts = ["client"]
[contributes.audio_runtime_contributions.source]
title = "{name}"
entry = "source"
configuration_page = "configuration"
"#
        ),
    )?;
    fs::write(
        root.join("extension.build.toml"),
        format!(
            r#"[entries.source]
kind = "rust"
manifest = "core/Cargo.toml"
package = "{name}"
[entries.configuration]
kind = "nsh"
directory = "ui"
"#
        ),
    )?;
    run(cargo()
        .args(["generate-lockfile", "--manifest-path"])
        .arg(root.join("core/Cargo.toml")))?;
    run(nsh().arg("check").arg(root.join("ui")))?;
    fs::rename(root, destination).context("publishing initialized project")?;
    println!("Created {}", destination.display());
    Ok(())
}

fn write_scene(
    root: &Path,
    name: &str,
    sdk: Option<&Path>,
    sdk_version: &semver::Version,
    nsh_version: &semver::Version,
) -> anyhow::Result<()> {
    for directory in ["ui", "assets"] {
        fs::create_dir_all(root.join(directory))?;
    }
    let nsh_version = nsh_version.to_string();
    for (name_in_template, output) in [
        (include_str!("../templates/scene.tsx"), "ui/scene.tsx"),
        (
            include_str!("../templates/scene.settings.toml"),
            "scene.settings.toml",
        ),
        (
            include_str!("../templates/scene-preview.svg"),
            "assets/preview.svg",
        ),
        (include_str!("../templates/scene-README.md"), "README.md"),
    ] {
        fs::write(
            root.join(output),
            name_in_template
                .replace("{{name}}", name)
                .replace("{{nsh_version}}", &nsh_version),
        )?;
    }
    let dependency = match sdk {
        Some(path) => serde_json::json!({"path": path.to_str().context("SDK path must be UTF-8")?}),
        None => {
            serde_json::json!({"github":"lkieryan/crafix-extension-sdk", "tag":format!("v{sdk_version}")})
        }
    };
    fs::write(
        root.join("ui/nsh.json"),
        serde_json::to_vec_pretty(&serde_json::json!({
            "name": name, "entry":"scene.tsx", "capabilities":{"host":[extension_core::scene::PLAYBACK_SCENE_CHANNEL]},
            "dependencies":{"crafyx-extension-ui":dependency}
        }))?,
    )?;
    fs::write(
        root.join("ui/tsconfig.json"),
        "{\"extends\":\"./.nsh/tsconfig.json\",\"compilerOptions\":{\"strict\":true},\"include\":[\"**/*.tsx\"]}\n",
    )?;
    fs::write(
        root.join(".gitignore"),
        "target/\ndist/\n.nsh/\n**/.nsh/\n.env\n*.key\n",
    )?;
    fs::write(
        root.join("extension.toml"),
        format!(
            r#"schema_version = 3
id = "local.{name}"
name = "{name}"
version = "0.1.0"
assets = ["assets/preview.svg"]
[entries.scene]
contract = "playback_scene"
path = "ui/bundle.js"
api_version = "1.0.0"
nsh_version = "={nsh_version}"
supported_hosts = ["client"]
extension_kinds = ["ui"]
settings_schema = "scene.settings.toml"
capabilities = [{{kind="playback_read"}}, {{kind="lyrics_read"}}, {{kind="queue_read"}}, {{kind="resource_read"}}, {{kind="playback_control"}}, {{kind="settings_read"}}, {{kind="settings_write"}}]
[contributes.playback_scenes.main]
title = "{name}"
entry = "scene"
preview = "assets/preview.svg"
"#
        ),
    )?;
    fs::write(
        root.join("extension.build.toml"),
        "[entries.scene]\nkind = \"nsh\"\ndirectory = \"ui\"\n",
    )?;
    Ok(())
}
