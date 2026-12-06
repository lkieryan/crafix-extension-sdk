use crafyx_extension_package::{PackageLimits, SigningIdentity, TrustedKeys, extract_verified};
use extension_core::{EntryContract, ExtensionPoint};
use std::{fs, path::Path, process::Command};

const MANIFEST: &str = r#"schema_version = 3
id = "test.mixed"
name = "Mixed contributions"
version = "1.0.0"
assets = ["scene/capabilities.json", "scene/layout.js"]
[entries.scene]
contract = "playback_scene"
path = "scene/bundle.js"
api_version = "1.0.0"
nsh_version = "=0.8.0"
supported_hosts = ["client"]
settings_schema = "scene.settings.toml"
capabilities = [{ kind = "playback_read" }]
[entries.panel]
contract = "nsh_ui_surface"
path = "panel/bundle.js"
api_version = "2.0.0"
nsh_version = "=0.7.0"
supported_hosts = ["client"]
[entries.configuration]
contract = "configuration_page"
path = "configuration/bundle.js"
api_version = "2.1.0"
nsh_version = "=0.7.0"
supported_hosts = ["client"]
settings_schema = "configuration.schema.json"
[entries.server]
contract = "mcp_server_stdio"
path = "tools/server"
api_version = "1.0.0"
supported_hosts = ["client", "server"]
capabilities = [{ kind = "process_exec", program = "tools/server" }]
[contributes.playback_scenes.shared]
entry = "scene"
title = "Playback"
preview = "assets/preview.svg"
[contributes.ui_surfaces.shared]
entry = "panel"
title = "Panel"
[contributes.skills.shared]
title = "Guide"
skill_md = "skills/guide/SKILL.md"
resource_roots = ["skills/guide/references"]
reference_operations = ["read", "list"]
[contributes.mcp_servers.shared]
title = "Remote MCP"
[contributes.mcp_servers.shared.transport]
kind = "http"
endpoint = "https://mcp.example.test/api"
[contributes.mcp_servers.local]
title = "Local MCP"
entry = "server"
[contributes.mcp_servers.local.transport]
kind = "local_process"
args = ["--stdio", "Unicode 参数"]
"#;

fn project(root: &Path) -> std::path::PathBuf {
    let source = root.join("project");
    for directory in [
        "scene",
        "panel",
        "configuration",
        "tools",
        "assets",
        "skills/guide/references",
    ] {
        fs::create_dir_all(source.join(directory)).unwrap();
    }
    fs::write(source.join("extension.toml"), MANIFEST).unwrap();
    fs::write(
        source.join("extension.build.toml"),
        r#"[entries.scene]
kind = "artifact"
path = "scene/bundle.js"
[entries.panel]
kind = "artifact"
path = "panel/bundle.js"
[entries.configuration]
kind = "artifact"
path = "configuration/bundle.js"
[entries.server]
kind = "artifact"
path = "tools/server"
"#,
    )
    .unwrap();
    for file in [
        "scene/bundle.js",
        "scene/layout.js",
        "panel/bundle.js",
        "configuration/bundle.js",
    ] {
        fs::write(source.join(file), "export {};\n").unwrap();
    }
    for (file, content) in [
        (
            "scene/capabilities.json",
            r#"{"host":["crafyx.extension.scene"]}"#,
        ),
        (
            "scene.settings.toml",
            "schema_version=1\n[fields.compact]\nkind='boolean'\ntitle='Compact'\ndefault=false\n",
        ),
        ("configuration.schema.json", r#"{"type":"object"}"#),
        (
            "assets/preview.svg",
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 40'/>",
        ),
        ("skills/guide/SKILL.md", "# Guide\n"),
        ("skills/guide/references/topic.md", "Reference\n"),
        ("tools/server", "isolated executable fixture"),
    ] {
        fs::write(source.join(file), content).unwrap();
    }
    source
}

fn cli() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_crafyx-extension"));
    command
        .env("NSH", "nsh-must-not-run-for-artifacts")
        .env("CARGO", "cargo-must-not-run-for-artifacts");
    command
}

#[test]
fn signed_mixed_package_retains_scene_skill_mcp_surface_and_configuration_contracts() {
    let temp = tempfile::tempdir().unwrap();
    let source = project(temp.path());
    let key = temp.path().join("key");
    fs::write(&key, [9u8; 32]).unwrap();
    let archive = temp.path().join("mixed.tar.gz");
    let output = cli()
        .args(["pack", "--project"])
        .arg(&source)
        .arg("--target-dir")
        .arg(temp.path().join("target"))
        .arg("--output")
        .arg(&archive)
        .args(["--key-id", "mixed", "--key-file"])
        .arg(&key)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let identity = SigningIdentity::new("mixed".into(), [9; 32]).unwrap();
    let mut trusted = TrustedKeys::default();
    trusted
        .insert("mixed".into(), identity.public_key())
        .unwrap();
    let installed = extract_verified(
        &archive,
        &temp.path().join("installed"),
        &trusted,
        PackageLimits::default(),
    )
    .unwrap();
    for (entry, contract) in [
        ("scene", EntryContract::PlaybackScene),
        ("panel", EntryContract::NshUiSurface),
        ("configuration", EntryContract::ConfigurationPage),
        ("server", EntryContract::McpServerStdio),
    ] {
        assert_eq!(installed.normalized.entries[entry].entry_contract, contract);
    }
    assert_eq!(installed.normalized.contributions.len(), 5);
    for path in [
        "scene/layout.js",
        "scene/capabilities.json",
        "scene.settings.toml",
        "configuration.schema.json",
        "assets/preview.svg",
        "skills/guide/SKILL.md",
        "skills/guide/references/topic.md",
        "tools/server",
    ] {
        assert!(installed.files.contains_key(path), "{path}");
    }
    let scene = installed
        .normalized
        .contributions
        .iter()
        .find(|value| value.point == ExtensionPoint::PlaybackScene)
        .unwrap();
    let skill = installed
        .normalized
        .contributions
        .iter()
        .find(|value| value.point == ExtensionPoint::Skill)
        .unwrap();
    assert_eq!(scene.contribution_id, skill.contribution_id);
    assert_ne!(
        scene.reference(&installed.manifest.id),
        skill.reference(&installed.manifest.id)
    );
    assert_eq!(scene.package_resource_paths(), ["assets/preview.svg"]);
    assert_eq!(skill.package_resource_paths(), ["skills/guide/SKILL.md"]);
    assert_eq!(skill.package_resource_roots(), ["skills/guide/references"]);
    assert_eq!(
        installed.normalized.entries["scene"].requested_capabilities,
        [extension_core::Capability::PlaybackRead]
    );
    assert!(
        installed.normalized.entries["panel"]
            .requested_capabilities
            .is_empty()
    );
}

#[test]
fn mixed_package_rejects_invalid_scene_and_agent_contributions_without_an_archive() {
    for invalid in [
        "skill_utf8",
        "skill_root",
        "scene_channel",
        "scene_preview",
        "mcp_program",
        "surface_contract",
    ] {
        let temp = tempfile::tempdir().unwrap();
        let source = project(temp.path());
        match invalid {
            "skill_utf8" => fs::write(source.join("skills/guide/SKILL.md"), [0xff]).unwrap(),
            "skill_root" => {
                fs::remove_file(source.join("skills/guide/references/topic.md")).unwrap()
            }
            "scene_channel" => fs::write(
                source.join("scene/capabilities.json"),
                r#"{"host":["crafyx.extension.page"]}"#,
            )
            .unwrap(),
            "scene_preview" => fs::write(
                source.join("assets/preview.svg"),
                "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 40'><script/></svg>",
            )
            .unwrap(),
            "mcp_program" => fs::write(
                source.join("extension.toml"),
                MANIFEST.replace("program = \"tools/server\"", "program = \"tools/*\""),
            )
            .unwrap(),
            "surface_contract" => fs::write(
                source.join("extension.toml"),
                MANIFEST.replace("nsh_ui_surface", "configuration_page"),
            )
            .unwrap(),
            _ => unreachable!(),
        }
        let key = temp.path().join("key");
        fs::write(&key, [9u8; 32]).unwrap();
        let archive = temp.path().join("mixed.tar.gz");
        let output = cli()
            .args(["pack", "--project"])
            .arg(&source)
            .arg("--target-dir")
            .arg(temp.path().join("target"))
            .arg("--output")
            .arg(&archive)
            .args(["--key-id", "mixed", "--key-file"])
            .arg(&key)
            .output()
            .unwrap();
        assert!(!output.status.success(), "accepted {invalid}");
        assert!(!archive.exists(), "published {invalid}");
    }
}
