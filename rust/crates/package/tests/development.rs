use base64::{Engine, engine::general_purpose::STANDARD};
use crafyx_extension_package::{Checksums, PackageLimits, package_digest, stage_development};
use extension_core::development::DevelopmentPackage;
use std::collections::BTreeMap;

fn publication(extra: &str) -> DevelopmentPackage {
    let manifest = b"schema_version=3\nid='example.preview'\nname='Preview'\nversion='1.0.0'\nassets=['theme.json']\n[contributes.themes.default]\npath='theme.json'\n";
    let files = BTreeMap::from([
        ("extension.toml".to_owned(), manifest.to_vec()),
        ("theme.json".into(), b"{}".to_vec()),
        (extra.to_owned(), vec![7; 64]),
    ]);
    let sums = Checksums::from_contents(&files).to_bytes().unwrap();
    DevelopmentPackage {
        package_digest: package_digest(&sums),
        checksums_base64: STANDARD.encode(sums),
        files: files
            .into_iter()
            .map(|(key, bytes)| (key, STANDARD.encode(bytes)))
            .collect(),
    }
}

#[test]
fn invalid_uploads_leave_no_staged_files() {
    let root = tempfile::tempdir().unwrap();
    let parent = root.path().join("publications");
    std::fs::create_dir(&parent).unwrap();
    for name in [
        "../outside",
        "SIGNATURE.json",
        "checksums.json/part",
        "THEME.JSON",
        "CON",
        "named.",
    ] {
        assert!(
            stage_development(publication(name), &parent, PackageLimits::default()).is_err(),
            "accepted {name}"
        );
    }
    let mut extra = publication("file");
    extra.files.insert("other".into(), "".into());
    let mut missing = publication("file");
    missing.files.remove("theme.json");
    let mut corrupt = publication("file");
    corrupt
        .files
        .insert("file".into(), STANDARD.encode("changed"));
    let mut malformed = publication("file");
    malformed.files.insert("file".into(), "%%".into());
    for pkg in [extra, missing, corrupt, malformed] {
        assert!(stage_development(pkg, &parent, PackageLimits::default()).is_err());
    }
    for limits in [
        PackageLimits {
            max_total_bytes: 10,
            ..Default::default()
        },
        PackageLimits {
            max_file_bytes: 10,
            ..Default::default()
        },
        PackageLimits {
            max_files: 4,
            ..Default::default()
        },
    ] {
        assert!(stage_development(publication("file"), &parent, limits).is_err());
    }
    assert_eq!(parent.read_dir().unwrap().count(), 0);
    assert_eq!(root.path().read_dir().unwrap().count(), 1);
}
