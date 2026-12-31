use std::{fs, path::Path, process::Command};

fn init(destination: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_crafyx-extension"));
    command
        .arg("init")
        .arg(destination)
        .env("CARGO", "cargo-must-not-run")
        .env("NSH", "nsh-must-not-run");
    command
}

#[cfg(unix)]
#[test]
fn init_pins_the_runtime_independently_of_the_ui_dependency() {
    use std::os::unix::fs::PermissionsExt;

    let temp = tempfile::tempdir().unwrap();
    let cargo = temp.path().join("cargo-fixture");
    let nsh = temp.path().join("nsh-fixture");
    fs::write(
        &cargo,
        "#!/bin/sh\n[ \"$1\" = generate-lockfile ] && [ \"$2\" = --manifest-path ] && [ -f \"$3\" ]\n",
    )
    .unwrap();
    fs::write(
        &nsh,
        "#!/bin/sh\n[ \"$1\" = check ] && [ -f \"$2/nsh.json\" ]\n",
    )
    .unwrap();
    for tool in [&cargo, &nsh] {
        fs::set_permissions(tool, fs::Permissions::from_mode(0o755)).unwrap();
    }

    for (args, entry, version, tag) in [
        (&[] as &[&str], "configuration", "0.7.0", "v0.3.0"),
        (
            &["--nsh-version", "0.9.0"],
            "configuration",
            "0.9.0",
            "v0.3.0",
        ),
        (
            &["--nsh-version", "0.7.1"],
            "configuration",
            "0.7.1",
            "v0.3.0",
        ),
        (
            &["--nsh-version", "0.10.0"],
            "configuration",
            "0.10.0",
            "v0.3.0",
        ),
        (
            &["--nsh-version", "0.10.1"],
            "configuration",
            "0.10.1",
            "v0.3.0",
        ),
        (
            &["--nsh-version", "0.11.0"],
            "configuration",
            "0.11.0",
            "v0.3.0",
        ),
        (
            &["--nsh-version", "0.12.0"],
            "configuration",
            "0.12.0",
            "v0.3.0",
        ),
        (
            &["--template", "playback-scene"],
            "scene",
            "0.8.0",
            "v0.4.0",
        ),
        (
            &[
                "--template",
                "playback-scene",
                "--sdk-version",
                "0.4.2",
                "--nsh-version",
                "0.9.0",
            ],
            "scene",
            "0.9.0",
            "v0.4.2",
        ),
        (
            &["--template", "playback-scene", "--nsh-version", "0.10.0"],
            "scene",
            "0.10.0",
            "v0.4.0",
        ),
        (
            &["--template", "playback-scene", "--nsh-version", "0.11.0"],
            "scene",
            "0.11.0",
            "v0.4.0",
        ),
        (
            &["--template", "playback-scene", "--nsh-version", "0.12.0"],
            "scene",
            "0.12.0",
            "v0.4.0",
        ),
    ] {
        let directory = tempfile::tempdir_in(temp.path()).unwrap();
        let destination = directory.path().join("my-extension");
        let mut command = init(&destination);
        if entry == "configuration" {
            command.env("CARGO", &cargo);
        }
        let output = command.env("NSH", &nsh).args(args).output().unwrap();
        assert!(
            output.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let manifest = fs::read_to_string(destination.join("extension.toml")).unwrap();
        let manifest: extension_core::ExtensionManifest = toml::from_str(&manifest).unwrap();
        let normalized = manifest.normalize().unwrap();
        assert_eq!(
            normalized.entries[entry]
                .nsh_version
                .as_ref()
                .unwrap()
                .to_string(),
            format!("={version}")
        );
        let ui: serde_json::Value =
            serde_json::from_slice(&fs::read(destination.join("ui/nsh.json")).unwrap()).unwrap();
        assert_eq!(ui["dependencies"]["crafyx-extension-ui"]["tag"], tag);
        if entry == "scene" {
            let readme = fs::read_to_string(destination.join("README.md")).unwrap();
            assert!(readme.contains(&format!("NSH {version}")));
        }
    }
}

#[test]
fn init_rejects_invalid_or_unsupported_nsh_versions_before_creating_a_project() {
    let temp = tempfile::tempdir().unwrap();
    let destination = temp.path().join("my-extension");
    let sdk: serde_json::Value = serde_json::from_slice(
        &fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../nsh.json")).unwrap(),
    )
    .unwrap();
    for version in [
        "0.9",
        "=0.9.0",
        "^0.9.0",
        "0.9.0-beta.1",
        "0.9.0+build",
        "0.10",
        "=0.10.0",
        "^0.10.0",
        "0.10.0-beta.1",
        "0.10.0+build",
        "0.11.0-beta.1",
        "0.11.0+build",
        "0.12.0-beta.1",
        "0.12.0+build",
        "0.6.99",
        "0.13.0",
    ] {
        let output = init(&destination)
            .args(["--nsh-version", version])
            .output()
            .unwrap();
        let error = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "{version}");
        assert!(error.contains("--nsh-version"), "{error}");
        if semver::Version::parse(version).is_ok() {
            assert!(error.contains(sdk["nsh"].as_str().unwrap()), "{error}");
        }
        assert!(!destination.exists());
    }
}

#[test]
fn sdk_version_remains_scene_only_with_an_explicit_runtime() {
    let temp = tempfile::tempdir().unwrap();
    let destination = temp.path().join("my-source");
    let output = init(&destination)
        .args(["--nsh-version", "0.9.0", "--sdk-version", "0.4.0"])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("--sdk-version"));
    assert!(!destination.exists());
}
