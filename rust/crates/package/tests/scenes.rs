use crafyx_extension_package::{
    PackageInventory, PackageLimits, SigningIdentity, TrustedKeys, extract_verified, pack,
    verify_directory,
};
use std::fs;

fn scene(root: &std::path::Path) -> std::path::PathBuf {
    let source = root.join("source");
    fs::create_dir_all(source.join("ui/assets/images")).unwrap();
    fs::create_dir_all(source.join("assets")).unwrap();
    fs::write(
        source.join("extension.toml"),
        r#"schema_version=3
id="test.scene"
name="Scene"
version="1.0.0"
assets=["assets/preview.svg"]
[entries.scene]
contract="playback_scene"
path="ui/bundle.js"
api_version="1.0.0"
nsh_version="=0.8.0"
supported_hosts=["client"]
settings_schema="scene.settings.toml"
[contributes.playback_scenes.main]
entry="scene"
title="Scene"
preview="assets/preview.svg"
"#,
    )
    .unwrap();
    fs::write(source.join("ui/bundle.js"), "import './layout.js';\n").unwrap();
    fs::write(
        source.join("ui/capabilities.json"),
        r#"{"host":["crafyx.extension.scene"]}"#,
    )
    .unwrap();
    fs::write(
        source.join("ui/layout.js"),
        "export const title = '场景';\n",
    )
    .unwrap();
    fs::write(source.join("ui/assets/images/cover.png"), b"image fixture").unwrap();
    fs::write(
        source.join("scene.settings.toml"),
        "schema_version=1\n[fields.compact]\nkind='boolean'\ntitle='Compact'\ndefault=false\n",
    )
    .unwrap();
    fs::write(source.join("assets/preview.svg"), "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 640 400'><rect width='640' height='400' fill='#17332f'/></svg>").unwrap();
    source
}

#[test]
fn signed_scene_retains_utf8_chunks_preview_and_scoped_toml_settings() {
    let temp = tempfile::tempdir().unwrap();
    let source = scene(temp.path());
    let key = SigningIdentity::new("scene-test".into(), [7; 32]).unwrap();
    let mut trusted = TrustedKeys::default();
    trusted
        .insert("scene-test".into(), key.public_key())
        .unwrap();
    let archive = temp.path().join("scene.tar.gz");
    pack(&source, &archive, &key, PackageLimits::default()).unwrap();
    let destination = temp.path().join("installed");
    let installed =
        extract_verified(&archive, &destination, &trusted, PackageLimits::default()).unwrap();
    assert_eq!(
        installed.normalized.entries["scene"].entry_contract,
        extension_core::EntryContract::PlaybackScene
    );
    assert_eq!(
        fs::read_to_string(&installed.files["ui/layout.js"]).unwrap(),
        "export const title = '场景';\n"
    );
    assert!(installed.files.contains_key("assets/preview.svg"));
    assert!(installed.files.contains_key("scene.settings.toml"));
    assert!(installed.files.contains_key("ui/assets/images/cover.png"));
    assert!(installed.files.contains_key("ui/capabilities.json"));
    fs::write(destination.join("ui/capabilities.json"), r#"{"host":true}"#).unwrap();
    assert!(verify_directory(&destination, &trusted, PackageLimits::default()).is_err());
    fs::write(
        destination.join("ui/capabilities.json"),
        r#"{"host":["crafyx.extension.scene"]}"#,
    )
    .unwrap();
    fs::write(
        destination.join("scene.settings.toml"),
        "schema_version=1\n[fields.compact]\nkind='boolean'\ntitle='Compact'\ndefault=true\n",
    )
    .unwrap();
    assert!(verify_directory(&destination, &trusted, PackageLimits::default()).is_err());
}

#[test]
fn scene_check_and_pack_reject_sources_the_host_cannot_run() {
    for invalid in [
        "entry_size",
        "total_size",
        "chunk_count",
        "nested_chunk",
        "invalid_utf8",
        "map_size",
        "asset_size",
        "capabilities_size",
    ] {
        let temp = tempfile::tempdir().unwrap();
        let source = scene(temp.path());
        match invalid {
            "entry_size" => {
                fs::write(source.join("ui/bundle.js"), vec![b' '; 9 * 1024 * 1024]).unwrap()
            }
            "total_size" => {
                fs::write(source.join("ui/bundle.js"), vec![b' '; 4 * 1024 * 1024]).unwrap();
                fs::write(source.join("ui/layout.js"), vec![b' '; 4 * 1024 * 1024 + 1]).unwrap();
            }
            "chunk_count" => {
                for index in 0..64 {
                    fs::write(source.join(format!("ui/chunk-{index}.js")), "export {};\n").unwrap();
                }
            }
            "nested_chunk" => {
                fs::create_dir_all(source.join("ui/chunks")).unwrap();
                fs::rename(
                    source.join("ui/layout.js"),
                    source.join("ui/chunks/layout.js"),
                )
                .unwrap();
                fs::write(
                    source.join("ui/bundle.js"),
                    "import './chunks/layout.js';\n",
                )
                .unwrap();
            }
            "invalid_utf8" => fs::write(source.join("ui/layout.js"), [0xff]).unwrap(),
            "map_size" => fs::write(
                source.join("ui/bundle.js.map"),
                vec![b' '; 8 * 1024 * 1024 + 1],
            )
            .unwrap(),
            "asset_size" => fs::write(
                source.join("ui/assets/images/cover.png"),
                vec![0; 8 * 1024 * 1024 + 1],
            )
            .unwrap(),
            "capabilities_size" => {
                let mut declaration = br#"{"host":["crafyx.extension.scene"]}"#.to_vec();
                declaration.resize(8 * 1024 * 1024 + 1, b' ');
                fs::write(source.join("ui/capabilities.json"), declaration).unwrap();
            }
            _ => unreachable!(),
        }
        assert!(
            PackageInventory::read(&source, PackageLimits::default()).is_err(),
            "{invalid}"
        );
        let key = SigningIdentity::new("scene-test".into(), [7; 32]).unwrap();
        assert!(
            pack(
                &source,
                &temp.path().join("scene.tar.gz"),
                &key,
                PackageLimits::default()
            )
            .is_err(),
            "{invalid}"
        );
    }
}

#[test]
fn scene_accepts_exact_source_and_chunk_budgets_with_nested_images() {
    let temp = tempfile::tempdir().unwrap();
    let source = scene(temp.path());
    fs::write(source.join("ui/layout.js"), "").unwrap();
    for index in 0..63 {
        fs::write(source.join(format!("ui/chunk-{index}.js")), "").unwrap();
    }
    fs::write(source.join("ui/bundle.js"), vec![b' '; 8 * 1024 * 1024]).unwrap();
    let inventory = PackageInventory::read(&source, PackageLimits::default()).unwrap();
    assert_eq!(
        inventory
            .files
            .keys()
            .filter(|name| name.ends_with(".js"))
            .count(),
        65
    );
    assert!(inventory.files.contains_key("ui/assets/images/cover.png"));
}

fn assert_scene_rejected(source: &std::path::Path, archive: &std::path::Path) {
    assert!(PackageInventory::read(source, PackageLimits::default()).is_err());
    let key = SigningIdentity::new("scene-test".into(), [7; 32]).unwrap();
    assert!(pack(source, archive, &key, PackageLimits::default()).is_err());
    assert!(!archive.exists());
}

fn scene_with_preview(root: &std::path::Path, preview: &str, bytes: &[u8]) -> std::path::PathBuf {
    let source = scene(root);
    let manifest_path = source.join("extension.toml");
    fs::write(
        &manifest_path,
        fs::read_to_string(&manifest_path)
            .unwrap()
            .replace("assets/preview.svg", preview),
    )
    .unwrap();
    fs::write(source.join(preview), bytes).unwrap();
    source
}

#[test]
fn scene_preview_accepts_rasters_at_one_mib() {
    for extension in ["png", "jpg", "jpeg", "webp"] {
        for directory in ["assets", "ui/assets/images"] {
            let temp = tempfile::tempdir().unwrap();
            let preview = format!("{directory}/preview.{extension}");
            let source = scene_with_preview(temp.path(), &preview, &vec![0; 1024 * 1024]);
            let inventory = PackageInventory::read(&source, PackageLimits::default()).unwrap();
            assert_eq!(
                fs::metadata(&inventory.files[&preview]).unwrap().len(),
                1024 * 1024,
                "{preview}"
            );
            let key = SigningIdentity::new("scene-test".into(), [7; 32]).unwrap();
            pack(
                &source,
                &temp.path().join("scene.tar.gz"),
                &key,
                PackageLimits::default(),
            )
            .unwrap();
        }
    }
}

#[test]
fn scene_preview_rejects_images_above_one_mib() {
    for extension in ["png", "jpg", "jpeg", "webp", "svg"] {
        for directory in ["assets", "ui/assets/images"] {
            let temp = tempfile::tempdir().unwrap();
            let preview = format!("{directory}/preview.{extension}");
            let source = scene_with_preview(temp.path(), &preview, &vec![0; 1024 * 1024 + 1]);
            assert!(
                PackageInventory::read(&source, PackageLimits::default()).is_err(),
                "accepted {preview} at 1 MiB + 1 byte"
            );
            assert_scene_rejected(&source, &temp.path().join("scene.tar.gz"));
        }
    }
}

#[test]
fn scene_preview_preserves_svg_size_and_safety_checks() {
    let temp = tempfile::tempdir().unwrap();
    let mut svg = b"<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 640 400'/>".to_vec();
    svg.resize(64 * 1024, b' ');
    let source = scene_with_preview(temp.path(), "assets/preview.svg", &svg);
    PackageInventory::read(&source, PackageLimits::default()).unwrap();
    svg.push(b' ');
    fs::write(source.join("assets/preview.svg"), svg).unwrap();
    assert_scene_rejected(&source, &temp.path().join("large-svg.tar.gz"));
    fs::write(
        source.join("assets/preview.svg"),
        "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 640 400'><script/></svg>",
    )
    .unwrap();
    assert_scene_rejected(&source, &temp.path().join("unsafe-svg.tar.gz"));
}

#[test]
fn scene_check_and_pack_require_capabilities_beside_the_entry() {
    let temp = tempfile::tempdir().unwrap();
    let source = scene(temp.path());
    fs::rename(
        source.join("ui/capabilities.json"),
        source.join("capabilities.json"),
    )
    .unwrap();
    assert_scene_rejected(&source, &temp.path().join("scene.tar.gz"));
}

#[test]
fn scene_check_and_pack_reject_invalid_capabilities_json() {
    let temp = tempfile::tempdir().unwrap();
    let source = scene(temp.path());
    fs::write(source.join("ui/capabilities.json"), "{\"host\":[").unwrap();
    assert_scene_rejected(&source, &temp.path().join("scene.tar.gz"));
}

#[test]
fn scene_check_and_pack_reject_capabilities_without_the_scene_channel() {
    for declaration in [
        r#"{}"#,
        r#"[]"#,
        r#"{"host":false}"#,
        r#"{"host":["crafyx.extension.page"]}"#,
        r#"{"host":["crafyx.extension.scene.other"]}"#,
        r#"{"host":"crafyx.extension.scene"}"#,
        r#"{"host":["crafyx.extension.scene",false]}"#,
        r#"{"host":["crafyx.extension.scene","invalid*name"]}"#,
        r#"{"host":["crafyx.extension.scene","invalid..name"]}"#,
    ] {
        let temp = tempfile::tempdir().unwrap();
        let source = scene(temp.path());
        fs::write(source.join("ui/capabilities.json"), declaration).unwrap();
        assert_scene_rejected(&source, &temp.path().join("scene.tar.gz"));
    }
}

#[test]
fn scene_accepts_host_channel_grants_supported_by_nsh() {
    for declaration in [
        r#"{"host":["crafyx.extension.scene"]}"#,
        r#"{"host":true}"#,
        r#"{"host":["*"]}"#,
        r#"{"host":["crafyx.extension.*"]}"#,
        r#"{"host":["crafyx.extension.scene"],"future_capability":true}"#,
        r#"{"host":["crafyx.extension.scene"],"clipboard":"future_form"}"#,
    ] {
        let temp = tempfile::tempdir().unwrap();
        let source = scene(temp.path());
        fs::write(source.join("ui/capabilities.json"), declaration).unwrap();
        let inventory = PackageInventory::read(&source, PackageLimits::default()).unwrap();
        assert!(inventory.files.contains_key("ui/capabilities.json"));
        let key = SigningIdentity::new("scene-test".into(), [7; 32]).unwrap();
        pack(
            &source,
            &temp.path().join("scene.tar.gz"),
            &key,
            PackageLimits::default(),
        )
        .unwrap();
    }
}

#[test]
fn scene_entry_in_package_root_uses_root_capabilities() {
    let temp = tempfile::tempdir().unwrap();
    let source = scene(temp.path());
    let manifest_path = source.join("extension.toml");
    fs::write(
        &manifest_path,
        fs::read_to_string(&manifest_path)
            .unwrap()
            .replace("ui/bundle.js", "bundle.js"),
    )
    .unwrap();
    for name in ["bundle.js", "layout.js", "capabilities.json"] {
        fs::rename(source.join("ui").join(name), source.join(name)).unwrap();
    }
    let inventory = PackageInventory::read(&source, PackageLimits::default()).unwrap();
    assert!(inventory.files.contains_key("capabilities.json"));
    let key = SigningIdentity::new("scene-test".into(), [7; 32]).unwrap();
    pack(
        &source,
        &temp.path().join("scene.tar.gz"),
        &key,
        PackageLimits::default(),
    )
    .unwrap();
}

#[test]
fn scene_entries_require_their_own_relative_capabilities() {
    let temp = tempfile::tempdir().unwrap();
    let source = scene(temp.path());
    let manifest_path = source.join("extension.toml");
    let mut manifest = fs::read_to_string(&manifest_path).unwrap();
    manifest.push_str(
        r#"
[entries.second]
contract="playback_scene"
path="other/bundle.js"
api_version="1.0.0"
nsh_version="=0.8.0"
supported_hosts=["client"]
[contributes.playback_scenes.second]
entry="second"
title="Second scene"
preview="assets/preview.svg"
"#,
    );
    fs::write(manifest_path, manifest).unwrap();
    fs::create_dir(source.join("other")).unwrap();
    fs::write(source.join("other/bundle.js"), "export {};\n").unwrap();
    assert_scene_rejected(&source, &temp.path().join("missing-second.tar.gz"));
    fs::write(
        source.join("other/capabilities.json"),
        r#"{"host":["crafyx.extension.page"]}"#,
    )
    .unwrap();
    assert_scene_rejected(&source, &temp.path().join("wrong-second.tar.gz"));
    fs::write(
        source.join("other/capabilities.json"),
        r#"{"host":["crafyx.extension.scene"]}"#,
    )
    .unwrap();
    let inventory = PackageInventory::read(&source, PackageLimits::default()).unwrap();
    assert_eq!(inventory.normalized.entries.len(), 2);
    let key = SigningIdentity::new("scene-test".into(), [7; 32]).unwrap();
    pack(
        &source,
        &temp.path().join("both-scenes.tar.gz"),
        &key,
        PackageLimits::default(),
    )
    .unwrap();
}

#[test]
fn scene_package_rejects_invalid_settings_missing_preview_and_untrusted_bytecode() {
    let temp = tempfile::tempdir().unwrap();
    let source = scene(temp.path());
    fs::write(source.join("scene.settings.toml"), "schema_version=1\n[fields.size]\nkind='number'\ntitle='Size'\ndefault=9\nminimum=0\nmaximum=2\n").unwrap();
    assert!(PackageInventory::read(&source, PackageLimits::default()).is_err());
    fs::write(
        source.join("scene.settings.toml"),
        "schema_version=1\n[fields]\n",
    )
    .unwrap();
    fs::rename(
        source.join("assets/preview.svg"),
        source.join("assets/other.svg"),
    )
    .unwrap();
    assert!(PackageInventory::read(&source, PackageLimits::default()).is_err());
    fs::rename(
        source.join("assets/other.svg"),
        source.join("assets/preview.svg"),
    )
    .unwrap();
    fs::write(source.join("ui/bundle.nshc"), "bytecode").unwrap();
    assert!(PackageInventory::read(&source, PackageLimits::default()).is_err());
}
