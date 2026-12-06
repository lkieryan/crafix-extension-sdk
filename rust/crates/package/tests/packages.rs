use crafyx_extension_package::*;
use std::{fs, io::Write};
use tempfile::TempDir;

fn source(temp: &TempDir) -> std::path::PathBuf {
    let root = temp.path().join("source");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("extension.toml"), "schema_version = 3\nid = 'example.theme'\nname = 'Theme'\nversion = '1.0.0'\nassets = ['theme.json']\n[contributes.themes.default]\npath = 'theme.json'\n").unwrap();
    fs::write(root.join("theme.json"), "{}").unwrap();
    root
}

fn resource_extension(temp: &TempDir) -> std::path::PathBuf {
    let root = temp.path().join("resource-extension");
    fs::create_dir_all(root.join("skills/guide/references")).unwrap();
    fs::create_dir_all(root.join("tools")).unwrap();
    fs::write(
        root.join("extension.toml"),
        r#"
schema_version = 3
id = "example.resources"
name = "Resources"
version = "1.0.0"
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
reference_operations = ["read", "list"]
[contributes.mcp_servers.local]
title = "Local MCP"
entry = "server"
[contributes.mcp_servers.local.transport]
kind = "local_process"
args = ["--stdio"]
"#,
    )
    .unwrap();
    fs::write(root.join("skills/guide/SKILL.md"), "# Guide\n").unwrap();
    fs::write(root.join("skills/guide/references/topic.md"), "Reference\n").unwrap();
    fs::write(root.join("tools/server"), b"binary").unwrap();
    root
}
fn identity() -> SigningIdentity {
    SigningIdentity::new("test-key".into(), [7; 32]).unwrap()
}
fn trust(identity: &SigningIdentity) -> TrustedKeys {
    let mut keys = TrustedKeys::default();
    keys.insert(identity.key_id.clone(), identity.public_key())
        .unwrap();
    keys
}

#[test]
fn snapshot_pins_a_signed_version_and_survives_replacement() {
    let temp = TempDir::new().unwrap();
    let source = source(&temp);
    let key = identity();
    let keys = trust(&key);
    let limits = PackageLimits::default();
    let archive = temp.path().join("install.tar.gz");
    pack(&source, &archive, &key, limits).unwrap();
    let root = temp.path().join("installed");
    extract_verified(&archive, &root, &keys, limits).unwrap();
    let sums = fs::read(root.join(CHECKSUMS_FILENAME)).unwrap();
    let signature = fs::read(root.join(SIGNATURE_FILENAME)).unwrap();
    let digest = package_digest(&sums);
    assert!(signed_snapshot(&root, &"0".repeat(64), &keys, limits, temp.path()).is_err());
    assert!(signed_snapshot(&root, &digest, &TrustedKeys::default(), limits, temp.path()).is_err());
    let mut file = signed_snapshot(&root, &digest, &keys, limits, temp.path()).unwrap();
    fs::write(root.join("theme.json"), "replaced").unwrap();
    assert!(signed_snapshot(&root, &digest, &keys, limits, temp.path()).is_err());
    let downloaded = temp.path().join("downloaded.tar.gz");
    std::io::copy(&mut file, &mut fs::File::create(&downloaded).unwrap()).unwrap();
    let cache = temp.path().join("cache");
    extract_verified(&downloaded, &cache, &keys, limits).unwrap();
    assert_eq!(fs::read(cache.join(CHECKSUMS_FILENAME)).unwrap(), sums);
    assert_eq!(fs::read(cache.join(SIGNATURE_FILENAME)).unwrap(), signature);
    assert_eq!(fs::read(cache.join("theme.json")).unwrap(), b"{}");
}

#[test]
fn signed_package_roundtrip_and_tamper_detection() {
    let temp = TempDir::new().unwrap();
    let root = source(&temp);
    let key = identity();
    let output = temp.path().join("extension.tar.gz");
    pack(&root, &output, &key, PackageLimits::default()).unwrap();
    let destination = temp.path().join("installed");
    let result = extract_verified(
        &output,
        &destination,
        &trust(&key),
        PackageLimits::default(),
    )
    .unwrap();
    assert_eq!(result.manifest.name, "Theme");
    fs::write(destination.join("theme.json"), "tampered").unwrap();
    assert!(verify_directory(&destination, &trust(&key), PackageLimits::default()).is_err());
}

#[test]
fn unknown_signer_leaves_no_partial_install() {
    let temp = TempDir::new().unwrap();
    let root = source(&temp);
    let output = temp.path().join("extension.tar.gz");
    pack(&root, &output, &identity(), PackageLimits::default()).unwrap();
    let destination = temp.path().join("installed");
    assert!(
        extract_verified(
            &output,
            &destination,
            &TrustedKeys::default(),
            PackageLimits::default()
        )
        .is_err()
    );
    assert!(!destination.exists());
    assert!(!fs::read_dir(temp.path()).unwrap().any(|e| {
        e.unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".extension-install-")
    }));
}

#[test]
fn reproducible_archive_refuses_overwrite_and_nested_output() {
    let temp = TempDir::new().unwrap();
    let root = source(&temp);
    let first = temp.path().join("one.tar.gz");
    let second = temp.path().join("two.tar.gz");
    pack(&root, &first, &identity(), PackageLimits::default()).unwrap();
    pack(&root, &second, &identity(), PackageLimits::default()).unwrap();
    assert_eq!(fs::read(&first).unwrap(), fs::read(&second).unwrap());
    assert!(pack(&root, &first, &identity(), PackageLimits::default()).is_err());
    assert!(
        pack(
            &root,
            &root.join("nested.tar.gz"),
            &identity(),
            PackageLimits::default()
        )
        .is_err()
    );
}

fn hostile_archive(temp: &TempDir, names: &[(&str, u8)]) -> std::path::PathBuf {
    let path = temp.path().join("hostile.tar.gz");
    let file = fs::File::create(&path).unwrap();
    let mut archive = tar::Builder::new(flate2::write::GzEncoder::new(
        file,
        flate2::Compression::default(),
    ));
    for (name, kind) in names {
        let mut header = tar::Header::new_gnu();
        header.set_size(1);
        header.set_mode(0o644);
        header.set_entry_type(tar::EntryType::new(*kind));
        let bytes = header.as_mut_bytes();
        bytes[..100].fill(0);
        bytes[..name.len()].copy_from_slice(name.as_bytes());
        header.set_cksum();
        archive.append(&header, &[0u8][..]).unwrap();
    }
    archive
        .into_inner()
        .unwrap()
        .finish()
        .unwrap()
        .flush()
        .unwrap();
    path
}

#[test]
fn extraction_rejects_escape_links_duplicates_and_case_collisions() {
    for names in [
        vec![("../escaped", b'0')],
        vec![("/absolute", b'0')],
        vec![("C:/drive", b'0')],
        vec![("a\\b", b'0')],
        vec![("a", b'2')],
        vec![("a", b'1')],
        vec![("a", b'0'), ("a", b'0')],
        vec![("A", b'0'), ("a", b'0')],
    ] {
        let temp = TempDir::new().unwrap();
        let archive = hostile_archive(&temp, &names);
        let output = temp.path().join("out");
        assert!(
            extract_verified(
                &archive,
                &output,
                &trust(&identity()),
                PackageLimits::default()
            )
            .is_err(),
            "{names:?}"
        );
        assert!(!output.exists());
    }
}

#[test]
fn limits_and_bytecode_are_enforced_before_signing() {
    let temp = TempDir::new().unwrap();
    let root = source(&temp);
    let output = temp.path().join("out.tar.gz");
    assert!(
        pack(
            &root,
            &output,
            &identity(),
            PackageLimits {
                max_file_bytes: 1,
                ..PackageLimits::default()
            }
        )
        .is_err()
    );
    fs::write(root.join("bundle.nshc"), [1, 2, 3]).unwrap();
    assert!(pack(&root, &output, &identity(), PackageLimits::default()).is_err());
}

#[test]
fn rejects_truncated_gzip_and_extra_members() {
    let temp = TempDir::new().unwrap();
    let root = source(&temp);
    let key = identity();
    let archive = temp.path().join("valid.tar.gz");
    pack(&root, &archive, &key, PackageLimits::default()).unwrap();
    let original = fs::read(&archive).unwrap();
    for (name, bytes) in [
        ("truncated", original[..original.len() - 4].to_vec()),
        (
            "member",
            [original.as_slice(), original.as_slice()].concat(),
        ),
        ("garbage", [original.as_slice(), b"garbage"].concat()),
    ] {
        let path = temp.path().join(format!("{name}.tar.gz"));
        fs::write(&path, bytes).unwrap();
        let destination = temp.path().join(name);
        assert!(
            extract_verified(&path, &destination, &trust(&key), PackageLimits::default()).is_err(),
            "{name}"
        );
        assert!(!destination.exists());
    }
}

#[test]
fn development_digest_matches_the_signed_checksums_bytes() {
    let temp = TempDir::new().unwrap();
    let root = source(&temp);
    let key = identity();
    let inventory = PackageInventory::read(&root, PackageLimits::default()).unwrap();
    let contents = inventory
        .files
        .into_iter()
        .map(|(name, path)| (name, fs::read(path).unwrap()))
        .collect();
    let expected = Checksums::from_contents(&contents).to_bytes().unwrap();
    let archive = temp.path().join("valid.tar.gz");
    pack(&root, &archive, &key, PackageLimits::default()).unwrap();
    let destination = temp.path().join("out");
    extract_verified(
        &archive,
        &destination,
        &trust(&key),
        PackageLimits::default(),
    )
    .unwrap();
    let actual = fs::read(destination.join("checksums.json")).unwrap();
    assert_eq!(expected, actual);
    assert_eq!(package_digest(&expected), package_digest(&actual));
}

#[test]
fn archive_metadata_is_also_subject_to_decompression_budget() {
    let temp = TempDir::new().unwrap();
    let path = temp.path().join("metadata.tar.gz");
    let file = fs::File::create(&path).unwrap();
    let mut archive = tar::Builder::new(flate2::write::GzEncoder::new(
        file,
        flate2::Compression::default(),
    ));
    let payload = vec![b'x'; 32 * 1024];
    let mut header = tar::Header::new_gnu();
    header.set_entry_type(tar::EntryType::GNULongName);
    header.set_size(payload.len() as u64);
    header.set_cksum();
    archive.append(&header, &payload[..]).unwrap();
    archive.into_inner().unwrap().finish().unwrap();
    assert!(
        extract_verified(
            &path,
            &temp.path().join("out"),
            &trust(&identity()),
            PackageLimits {
                max_files: 1,
                max_total_bytes: 1024,
                max_file_bytes: 1024
            }
        )
        .is_err()
    );
}

#[test]
fn package_inventory_checks_skill_and_local_mcp_files() {
    let temp = TempDir::new().unwrap();
    let root = resource_extension(&temp);
    let package = PackageInventory::read(&root, PackageLimits::default()).unwrap();
    assert_eq!(package.normalized.contributions.len(), 2);

    fs::remove_file(root.join("skills/guide/references/topic.md")).unwrap();
    assert!(PackageInventory::read(&root, PackageLimits::default()).is_err());
    fs::write(root.join("skills/guide/references/topic.md"), "Reference\n").unwrap();

    fs::remove_file(root.join("tools/server")).unwrap();
    assert!(PackageInventory::read(&root, PackageLimits::default()).is_err());
}

#[test]
fn skill_instructions_must_be_utf8() {
    let temp = TempDir::new().unwrap();
    let root = resource_extension(&temp);
    fs::write(root.join("skills/guide/SKILL.md"), [0xff, 0xfe]).unwrap();
    assert!(PackageInventory::read(&root, PackageLimits::default()).is_err());
}

#[test]
fn integrity_only_checks_unknown_signers_without_skipping_hashes() {
    let temp = TempDir::new().unwrap();
    let root = source(&temp);
    let archive = temp.path().join("unknown.tar.gz");
    pack(&root, &archive, &identity(), Default::default()).unwrap();
    let destination = temp.path().join("installed");
    extract_integrity_checked(&archive, &destination, Default::default()).unwrap();
    assert!(verify_directory(&destination, &TrustedKeys::default(), Default::default()).is_err());
    fs::write(destination.join("theme.json"), "changed").unwrap();
    assert!(verify_integrity(&destination, Default::default()).is_err());
}

#[test]
fn integrity_only_rejects_incomplete_signature_metadata() {
    for missing in [CHECKSUMS_FILENAME, SIGNATURE_FILENAME] {
        let temp = TempDir::new().unwrap();
        let root = source(&temp);
        let archive = temp.path().join("signed.tar.gz");
        pack(&root, &archive, &identity(), Default::default()).unwrap();
        let destination = temp.path().join("installed");
        extract_integrity_checked(&archive, &destination, Default::default()).unwrap();
        fs::remove_file(destination.join(missing)).unwrap();
        assert!(verify_integrity(&destination, Default::default()).is_err());
    }
}
