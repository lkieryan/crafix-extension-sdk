use base64::{Engine, engine::general_purpose::STANDARD};
use crafyx_extension_package::{
    Checksums, PackageLimits, TrustedKeys, extract_verified, package_digest,
};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    process::Command,
};

fn project(root: &std::path::Path) -> std::path::PathBuf {
    let path = root.join("theme");
    fs::create_dir(&path).unwrap();
    fs::write(path.join("extension.toml"), "schema_version=3\nid='test.theme'\nname='Theme'\nversion='1.0.0'\nassets=['theme.json']\n[contributes.themes.default]\npath='theme.json'\n").unwrap();
    fs::write(path.join("extension.build.toml"), "[entries]\n").unwrap();
    fs::write(path.join("theme.json"), "{}").unwrap();
    path
}
fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_crafyx-extension"))
}

#[test]
fn resource_project_builds_checks_and_produces_a_verified_signed_package() {
    let temp = tempfile::tempdir().unwrap();
    let source = project(temp.path());
    let brand = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><circle r="12" fill="#0084ff"/></svg>"##;
    let manifest = source.join("extension.toml");
    fs::write(
        &manifest,
        format!(
            "icon='assets/brand.svg'\n{}",
            fs::read_to_string(&manifest).unwrap()
        ),
    )
    .unwrap();
    fs::create_dir(source.join("assets")).unwrap();
    fs::write(source.join("assets/brand.svg"), brand).unwrap();
    let target = temp.path().join("target");
    assert!(
        cli()
            .arg("check")
            .arg("--project")
            .arg(&source)
            .arg("--target-dir")
            .arg(&target)
            .output()
            .unwrap()
            .status
            .success()
    );
    let key = temp.path().join("key");
    fs::write(&key, [9u8; 32]).unwrap();
    let package = temp.path().join("theme.tar.gz");
    let output = cli()
        .arg("pack")
        .arg("--project")
        .arg(&source)
        .arg("--target-dir")
        .arg(&target)
        .arg("--output")
        .arg(&package)
        .args(["--key-id", "test", "--key-file"])
        .arg(&key)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let exported = cli()
        .args(["public-key", "--key-id", "test", "--key-file"])
        .arg(&key)
        .output()
        .unwrap();
    assert!(
        exported.status.success(),
        "{}",
        String::from_utf8_lossy(&exported.stderr)
    );
    assert!(exported.stderr.is_empty());
    let public_key: serde_json::Value = serde_json::from_slice(&exported.stdout).unwrap();
    assert_eq!(public_key.as_object().unwrap().len(), 3);
    assert_eq!(public_key["id"], "test");
    assert_eq!(public_key["algorithm"], "ed25519");
    assert!(exported.stdout.len() <= 16 * 1024);
    let public_key: [u8; 32] = STANDARD
        .decode(public_key["public_key_base64"].as_str().unwrap())
        .unwrap()
        .try_into()
        .unwrap();
    let mut trusted = TrustedKeys::default();
    trusted.insert("test".into(), public_key).unwrap();
    let installed = extract_verified(
        &package,
        &temp.path().join("installed"),
        &trusted,
        PackageLimits::default(),
    )
    .unwrap();
    assert_eq!(installed.manifest.name, "Theme");
    assert_eq!(
        installed.normalized.package.icon.as_deref(),
        Some("assets/brand.svg")
    );
    let retained = &installed.files["assets/brand.svg"];
    assert_eq!(fs::read_to_string(retained).unwrap(), brand);
    fs::write(retained, brand.replace("#0084ff", "#ffffff")).unwrap();
    assert!(
        crafyx_extension_package::verify_directory(
            &temp.path().join("installed"),
            &trusted,
            PackageLimits::default()
        )
        .is_err()
    );
    assert!(!installed.files.contains_key("extension.build.toml"));
}

#[test]
fn build_copies_declared_skill_and_local_mcp_resources() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("resources");
    fs::create_dir_all(source.join("skills/guide/references")).unwrap();
    fs::create_dir_all(source.join("tools")).unwrap();
    fs::write(
        source.join("extension.toml"),
        r#"
schema_version = 3
id = "test.resources"
name = "Resources"
version = "1.0.0"
assets = ["skills"]
[entries.server]
contract = "mcp_server_stdio"
path = "tools/server"
api_version = "1.0.0"
supported_hosts = ["client", "server"]
capabilities = [{ kind = "process_exec", program = "tools/server" }]
[contributes.skills.guide]
title = "Guide"
skill_md = "skills/guide/SKILL.md"
resource_roots = ["skills/guide/references"]
reference_operations = ["read"]
[contributes.mcp_servers.local]
title = "Local MCP"
entry = "server"
[contributes.mcp_servers.local.transport]
kind = "local_process"
args = ["--stdio"]
"#,
    )
    .unwrap();
    fs::write(
        source.join("extension.build.toml"),
        "[entries.server]\nkind = 'artifact'\npath = 'tools/server'\n",
    )
    .unwrap();
    fs::write(source.join("skills/guide/SKILL.md"), "# Guide\n").unwrap();
    fs::write(
        source.join("skills/guide/references/topic.md"),
        "Reference\n",
    )
    .unwrap();
    fs::write(source.join("tools/server"), b"binary").unwrap();

    let output = temp.path().join("package");
    let result = cli()
        .arg("build")
        .arg("--project")
        .arg(&source)
        .arg("--target-dir")
        .arg(temp.path().join("target"))
        .arg("--output")
        .arg(&output)
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    let package =
        crafyx_extension_package::PackageInventory::read(&output, PackageLimits::default())
            .unwrap();
    assert!(package.files.contains_key("skills/guide/SKILL.md"));
    assert!(
        package
            .files
            .contains_key("skills/guide/references/topic.md")
    );
    assert!(package.files.contains_key("tools/server"));
}

#[test]
fn contribution_resources_reuse_identical_artifacts_but_reject_conflicting_contents() {
    let temp = tempfile::tempdir().unwrap();
    let source = temp.path().join("surface");
    for directory in ["ui", "prebuilt", "skills"] {
        fs::create_dir_all(source.join(directory)).unwrap();
    }
    fs::write(
        source.join("extension.toml"),
        r#"
schema_version = 3
id = "test.surface"
name = "Surface"
version = "1.0.0"
[entries.panel]
contract = "nsh_ui_surface"
path = "ui/bundle.js"
api_version = "2.0.0"
nsh_version = "=0.7.0"
supported_hosts = ["client"]
[contributes.ui_surfaces.panel]
title = "Panel"
entry = "panel"
[contributes.skills.guide]
title = "Guide"
skill_md = "skills/SKILL.md"
resource_roots = ["ui"]
"#,
    )
    .unwrap();
    fs::write(
        source.join("extension.build.toml"),
        "[entries.panel]\nkind='artifact'\npath='prebuilt/bundle.js'\n",
    )
    .unwrap();
    fs::write(source.join("skills/SKILL.md"), "# Guide\n").unwrap();
    fs::write(source.join("prebuilt/bundle.js"), "export default {};\n").unwrap();
    for (label, contents, succeeds) in [
        ("same", "export default {};\n", true),
        ("conflict", "export default { conflict: true };\n", false),
    ] {
        fs::write(source.join("ui/bundle.js"), contents).unwrap();
        let output = temp.path().join(label);
        let result = cli()
            .arg("build")
            .arg("--project")
            .arg(&source)
            .arg("--target-dir")
            .arg(temp.path().join("target"))
            .arg("--output")
            .arg(&output)
            .output()
            .unwrap();
        assert_eq!(
            result.status.success(),
            succeeds,
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        if succeeds {
            assert_eq!(
                fs::read_to_string(output.join("ui/bundle.js")).unwrap(),
                contents
            );
        } else {
            assert!(
                String::from_utf8_lossy(&result.stderr)
                    .contains("multiple build inputs produce ui/bundle.js")
            );
            assert!(!output.exists());
        }
    }
}

#[test]
fn development_upload_uses_package_identity_and_reports_host_diagnostics() {
    let temp = tempfile::tempdir().unwrap();
    let source = project(temp.path());
    let token = temp.path().join("token");
    fs::write(&token, "test-session-token").unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        for step in 0..3 {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(10)))
                .unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            let mut length = 0usize;
            let mut authorized = false;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" {
                    break;
                }
                let lower = line.to_ascii_lowercase();
                if let Some(value) = lower.strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap();
                }
                if lower.trim() == "authorization: bearer test-session-token" {
                    authorized = true;
                }
            }
            assert!(authorized);
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let response = match step {
                0 => {
                    assert!(first.starts_with("GET /v1/extension-development "));
                    serde_json::json!({"protocol_version":1,"manifest_schema":3,"page_protocol":2})
                }
                1 => {
                    assert!(first.starts_with("PUT /v1/extension-development "));
                    let request: extension_core::development::DevelopmentPackage =
                        serde_json::from_slice(&body).unwrap();
                    let checksum_bytes = STANDARD.decode(request.checksums_base64).unwrap();
                    assert_eq!(request.package_digest, package_digest(&checksum_bytes));
                    let contents = request
                        .files
                        .into_iter()
                        .map(|(name, bytes)| (name, STANDARD.decode(bytes).unwrap()))
                        .collect();
                    assert_eq!(
                        checksum_bytes,
                        Checksums::from_contents(&contents).to_bytes().unwrap()
                    );
                    serde_json::json!({"session_id":"session-1","package_digest":request.package_digest,"configuration_page_opened":true})
                }
                _ => {
                    assert!(first.contains("/events?"));
                    serde_json::json!({"session_id":"session-1","next_cursor":1,"state":"active","events":[{"sequence":1,"level":"error","source":"page","message":"Author-visible diagnostic","location":{"file":"configuration.tsx","line":12,"column":3}}]})
                }
            };
            let body = serde_json::to_vec(&response).unwrap();
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
            stream.write_all(&body).unwrap();
        }
    });
    let output = cli()
        .arg("dev")
        .arg("--project")
        .arg(source)
        .arg("--target-dir")
        .arg(temp.path().join("target"))
        .arg("--endpoint")
        .arg(address.to_string())
        .arg("--token-file")
        .arg(token)
        .arg("--once")
        .env("HTTP_PROXY", "http://127.0.0.1:1")
        .env("ALL_PROXY", "http://127.0.0.1:1")
        .output()
        .unwrap();
    server.join().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Author-visible diagnostic"));
    assert!(stderr.contains("configuration.tsx:12:3"));
}

#[test]
fn development_rejects_non_loopback_endpoints() {
    let temp = tempfile::tempdir().unwrap();
    let source = project(temp.path());
    let output = cli()
        .arg("dev")
        .arg("--project")
        .arg(source)
        .args([
            "--endpoint",
            "192.0.2.1:9000",
            "--token-file",
            "does-not-exist",
            "--once",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("loopback"));
}

#[test]
fn artifact_scene_check_and_pack_require_the_host_channel_declaration() {
    for declaration in [
        None,
        Some("{\"host\":["),
        Some(r#"{"host":["crafyx.extension.page"]}"#),
        Some(r#"{"host":["crafyx.extension.scene"]}"#),
    ] {
        let temp = tempfile::tempdir().unwrap();
        let source = temp.path().join("scene");
        fs::create_dir_all(source.join("ui")).unwrap();
        let assets = if declaration.is_some() {
            "['preview.svg','ui/capabilities.json']"
        } else {
            "['preview.svg']"
        };
        fs::write(source.join("extension.toml"), format!(
            "schema_version=3\nid='test.scene'\nname='Scene'\nversion='1.0.0'\nassets={assets}\n[entries.scene]\ncontract='playback_scene'\npath='ui/bundle.js'\napi_version='1.0.0'\nnsh_version='=0.8.0'\nsupported_hosts=['client']\n[contributes.playback_scenes.main]\nentry='scene'\ntitle='Scene'\npreview='preview.svg'\n"
        )).unwrap();
        fs::write(
            source.join("extension.build.toml"),
            "[entries.scene]\nkind='artifact'\npath='ui/bundle.js'\n",
        )
        .unwrap();
        fs::write(source.join("ui/bundle.js"), "export {};\n").unwrap();
        fs::write(
            source.join("preview.svg"),
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 64 40'/>",
        )
        .unwrap();
        if let Some(declaration) = declaration {
            fs::write(source.join("ui/capabilities.json"), declaration).unwrap();
        }
        let key = temp.path().join("key");
        fs::write(&key, [9u8; 32]).unwrap();
        let expected_success = declaration == Some(r#"{"host":["crafyx.extension.scene"]}"#);
        for action in ["check", "pack"] {
            let mut command = cli();
            command
                .arg(action)
                .arg("--project")
                .arg(&source)
                .arg("--target-dir")
                .arg(temp.path().join("target"))
                .env("NSH", "nsh-must-not-run-for-an-artifact")
                .env("CARGO", "cargo-must-not-run-for-an-artifact");
            let archive = temp.path().join("scene.tar.gz");
            if action == "pack" {
                command
                    .arg("--output")
                    .arg(&archive)
                    .args(["--key-id", "test", "--key-file"])
                    .arg(&key);
            }
            let output = command.output().unwrap();
            assert_eq!(
                output.status.success(),
                expected_success,
                "{action}, {declaration:?}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            if !expected_success {
                assert!(!archive.exists());
            }
        }
    }
}

#[test]
fn public_key_export_accepts_raw_and_base64_seeds_without_exporting_the_seed() {
    let temp = tempfile::tempdir().unwrap();
    let seed = [
        0x9d, 0x61, 0xb1, 0x9d, 0xef, 0xfd, 0x5a, 0x60, 0xba, 0x84, 0x4a, 0xf4, 0x92, 0xec, 0x2c,
        0xc4, 0x44, 0x49, 0xc5, 0x69, 0x7b, 0x32, 0x69, 0x19, 0x70, 0x3b, 0xac, 0x03, 0x1c, 0xae,
        0x7f, 0x60,
    ];
    let expected = serde_json::json!({
        "id": "author-key",
        "algorithm": "ed25519",
        "public_key_base64": "11qYAYKxCrfVS/7TyWQHOg7hcvPapiMlrwIaaPcHURo="
    });
    let key = temp.path().join("signing.key");
    for bytes in [
        seed.to_vec(),
        format!("{}\n", STANDARD.encode(seed)).into_bytes(),
    ] {
        fs::write(&key, bytes).unwrap();
        let output = cli()
            .args(["public-key", "--key-id", "author-key", "--key-file"])
            .arg(&key)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        assert!(output.stderr.is_empty());
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&output.stdout).unwrap(),
            expected
        );
        assert!(!String::from_utf8_lossy(&output.stdout).contains(&STANDARD.encode(seed)));
    }
}

#[test]
fn public_key_export_rejects_invalid_input_without_emitting_json() {
    let temp = tempfile::tempdir().unwrap();
    let key = temp.path().join("signing.key");
    for (key_id, bytes) in [
        ("".to_owned(), vec![9; 32]),
        ("x".repeat(129), vec![9; 32]),
        ("invalid\nidentifier".to_owned(), vec![9; 32]),
        ("valid".to_owned(), STANDARD.encode([9; 31]).into_bytes()),
        ("valid".to_owned(), vec![b'A'; 1025]),
    ] {
        fs::write(&key, bytes).unwrap();
        let output = cli()
            .args(["public-key", "--key-id", &key_id, "--key-file"])
            .arg(&key)
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[cfg(unix)]
#[test]
fn scene_initialization_uses_only_the_nsh_tool_and_generates_a_valid_scene_project() {
    use std::os::unix::fs::PermissionsExt;
    let temp = tempfile::tempdir().unwrap();
    let nsh = temp.path().join("nsh-contract-fixture");
    fs::write(&nsh, "#!/bin/sh\n[ \"$1\" = check ] || exit 21\n[ -f \"$2/scene.tsx\" ] || exit 22\n[ -f \"$2/nsh.json\" ] || exit 23\n").unwrap();
    fs::set_permissions(&nsh, fs::Permissions::from_mode(0o755)).unwrap();
    let destination = temp.path().join("my-scene");
    let sdk = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap();
    let output = cli()
        .arg("init")
        .arg(&destination)
        .args(["--template", "playback-scene", "--sdk-path"])
        .arg(&sdk)
        .env("NSH", nsh)
        .env("CARGO", "cargo-must-not-run-for-a-pure-scene")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let manifest: extension_core::ExtensionManifest =
        toml::from_str(&fs::read_to_string(destination.join("extension.toml")).unwrap()).unwrap();
    let normalized = manifest.normalize().unwrap();
    assert_eq!(normalized.entries.len(), 1);
    assert_eq!(
        normalized.entries["scene"].entry_contract,
        extension_core::EntryContract::PlaybackScene
    );
    let config: serde_json::Value =
        serde_json::from_slice(&fs::read(destination.join("ui/nsh.json")).unwrap()).unwrap();
    assert_eq!(
        config["dependencies"]["crafyx-extension-ui"]["path"],
        sdk.to_str().unwrap()
    );
    assert!(!destination.join("core").exists());
    assert!(!destination.join("Cargo.lock").exists());
    assert!(destination.join("assets/preview.svg").exists());
    let schema: extension_core::scene_settings::SceneSettingsSchema =
        toml::from_str(&fs::read_to_string(destination.join("scene.settings.toml")).unwrap())
            .unwrap();
    schema.validate_values(&schema.defaults().unwrap()).unwrap();
}

#[test]
#[ignore = "requires NSH 0.8.0, 0.9.0, 0.10.0, 0.11.0 or 0.12.0; set NSH and run with --ignored"]
fn scene_template_checks_and_builds_with_real_nsh() {
    let nsh = std::env::var_os("NSH").unwrap_or_else(|| "nsh".into());
    let version = Command::new(&nsh).arg("--version").output().unwrap();
    assert!(
        version.status.success(),
        "{}",
        String::from_utf8_lossy(&version.stderr)
    );
    let banner = String::from_utf8_lossy(&version.stdout);
    let mut fields = banner.split_whitespace();
    assert_eq!(fields.next(), Some("nsh"), "{banner}");
    let version = fields.next().unwrap();
    assert!(
        matches!(version, "0.8.0" | "0.9.0" | "0.10.0" | "0.11.0" | "0.12.0"),
        "{banner}"
    );
    let temp = tempfile::tempdir().unwrap();
    let destination = temp.path().join("my-scene");
    let sdk = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap();
    let output = cli()
        .arg("init")
        .arg(&destination)
        .args(["--template", "playback-scene", "--sdk-path"])
        .arg(&sdk)
        .args(["--nsh-version", version])
        .env("NSH", &nsh)
        .env("CARGO", "cargo-must-not-run-for-a-pure-scene")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(destination.join("ui/scene.tsx").is_file());
    assert!(destination.join("ui/.nsh/tsconfig.json").is_file());
    assert!(!destination.join("core").exists());
    assert!(!destination.join("Cargo.lock").exists());

    let manifest: toml::Value =
        toml::from_str(&fs::read_to_string(destination.join("extension.toml")).unwrap()).unwrap();
    assert_eq!(
        manifest["entries"]["scene"]["nsh_version"]
            .as_str()
            .unwrap(),
        format!("={version}")
    );

    let package = temp.path().join("package");
    let output = cli()
        .args(["build", "--project"])
        .arg(&destination)
        .arg("--output")
        .arg(&package)
        .env("NSH", &nsh)
        .env("CARGO", "cargo-must-not-run-for-a-pure-scene")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(package.join("ui/bundle.js").is_file());
}
