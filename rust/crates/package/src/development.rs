use crate::{
    CHECKSUMS_FILENAME, Checksums, PackageInventory, PackageLimits, SIGNATURE_FILENAME,
    inventory::safe_path, package_digest,
};
use anyhow::{Context, Result, ensure};
use base64::{Engine, engine::general_purpose::STANDARD};
use extension_core::development::DevelopmentPackage;
use std::{collections::BTreeSet, fs, path::Path};

/// Materialize an SDK development publication in a new, private staging directory.
/// No file in the caller's directory is replaced, even if validation fails.
pub fn stage_development(
    package: DevelopmentPackage,
    parent: &Path,
    limits: PackageLimits,
) -> Result<(tempfile::TempDir, PackageInventory)> {
    ensure!(
        package.files.len().saturating_add(2) <= limits.max_files,
        "too many development package files"
    );
    let checksum_limit = limits.max_file_bytes.min(limits.max_total_bytes);
    let decode = |encoded: &str, limit: u64| -> Result<Vec<u8>> {
        ensure!(
            (encoded.len() as u64) <= limit.div_ceil(3).saturating_mul(4),
            "development package exceeds byte limit"
        );
        let bytes = STANDARD
            .decode(encoded)
            .context("invalid development package encoding")?;
        ensure!(
            (bytes.len() as u64) <= limit,
            "development package exceeds byte limit"
        );
        Ok(bytes)
    };
    let bytes = decode(&package.checksums_base64, checksum_limit)?;
    ensure!(
        package_digest(&bytes) == package.package_digest,
        "development package digest mismatch"
    );
    let sums: Checksums = serde_json::from_slice(&bytes)?;
    ensure!(
        sums.schema_version == 1
            && sums.files.keys().eq(package.files.keys())
            && sums.to_bytes()? == bytes,
        "invalid development checksum inventory"
    );
    let dir = tempfile::Builder::new()
        .prefix("source-")
        .tempdir_in(parent)?;
    let mut names = BTreeSet::from([CHECKSUMS_FILENAME.to_owned(), SIGNATURE_FILENAME.to_owned()]);
    let mut remaining = limits.max_total_bytes - bytes.len() as u64;
    for (name, content) in package.files {
        safe_path(&name)?;
        let root = name.split('/').next().unwrap_or_default();
        ensure!(
            ![CHECKSUMS_FILENAME, SIGNATURE_FILENAME]
                .iter()
                .any(|reserved| root.eq_ignore_ascii_case(reserved)),
            "reserved signing metadata path"
        );
        ensure!(
            names.insert(name.to_lowercase()),
            "reserved or colliding development package path"
        );
        let bytes = decode(&content, remaining.min(limits.max_file_bytes))?;
        ensure!(
            sums.files[&name] == package_digest(&bytes),
            "development file checksum mismatch"
        );
        remaining -= bytes.len() as u64;
        let file = dir.path().join(name);
        fs::create_dir_all(file.parent().context("invalid development file")?)?;
        use std::io::Write;
        fs::File::create_new(file)?.write_all(&bytes)?;
    }
    let inventory = PackageInventory::read(dir.path(), limits)?;
    ensure!(
        inventory.files.keys().eq(sums.files.keys()),
        "filesystem changed the development package paths"
    );
    Ok((dir, inventory))
}
