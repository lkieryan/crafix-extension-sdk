use crate::{
    inventory::{PackageInventory, PackageLimits, safe_path, verify_directory, verify_integrity},
    signature::{CHECKSUMS_FILENAME, Checksums, SIGNATURE_FILENAME, SigningIdentity, TrustedKeys},
};
use anyhow::{Context, bail};
use flate2::{Compression, bufread::GzDecoder, write::GzEncoder};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{BufReader, Read, Write},
    path::Path,
};
use tempfile::{Builder, NamedTempFile};

pub fn pack(
    root: &Path,
    output: &Path,
    identity: &SigningIdentity,
    limits: PackageLimits,
) -> anyhow::Result<()> {
    let root = root.canonicalize()?;
    let parent = output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let parent = parent.canonicalize()?;
    if parent.starts_with(&root) {
        bail!("package output must be outside the input directory");
    }
    let inventory = PackageInventory::read(&root, limits)?;
    let mut contents = BTreeMap::new();
    for (name, path) in &inventory.files {
        if name == CHECKSUMS_FILENAME || name == SIGNATURE_FILENAME {
            continue;
        }
        let mut bytes = Vec::new();
        File::open(path)?
            .take(limits.max_file_bytes + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > limits.max_file_bytes {
            bail!("package file grew beyond its size limit");
        }
        contents.insert(name.clone(), bytes);
    }
    if contents
        .values()
        .map(|bytes| bytes.len() as u64)
        .sum::<u64>()
        > limits.max_total_bytes
    {
        bail!("package grew beyond total size limit");
    }
    let checksum_bytes = Checksums::from_contents(&contents).to_bytes()?;
    let signature_bytes = serde_json::to_vec_pretty(&identity.sign(&checksum_bytes))?;
    contents.insert(CHECKSUMS_FILENAME.into(), checksum_bytes);
    contents.insert(SIGNATURE_FILENAME.into(), signature_bytes);
    let mut temp = NamedTempFile::new_in(parent)?;
    {
        let encoder = GzEncoder::new(&mut temp, Compression::default());
        let mut archive = tar::Builder::new(encoder);
        for (name, bytes) in contents {
            let mut header = tar::Header::new_gnu();
            header.set_size(bytes.len() as u64);
            header.set_mode(0o644);
            header.set_mtime(0);
            header.set_cksum();
            archive.append_data(&mut header, name, bytes.as_slice())?;
        }
        archive.into_inner()?.finish()?;
    }
    temp.flush()?;
    temp.as_file().sync_all()?;
    temp.persist_noclobber(output)
        .context("refusing to overwrite package output")?;
    Ok(())
}

pub fn extract_verified(
    archive_path: &Path,
    destination: &Path,
    trusted: &TrustedKeys,
    limits: PackageLimits,
) -> anyhow::Result<PackageInventory> {
    extract_with(archive_path, destination, limits, |root| {
        verify_directory(root, trusted, limits).map(|_| ())
    })
}

pub fn extract_integrity_checked(
    archive_path: &Path,
    destination: &Path,
    limits: PackageLimits,
) -> anyhow::Result<PackageInventory> {
    extract_with(archive_path, destination, limits, |root| {
        verify_integrity(root, limits).map(|_| ())
    })
}

fn extract_with(
    archive_path: &Path,
    destination: &Path,
    limits: PackageLimits,
    verify: impl FnOnce(&Path) -> anyhow::Result<()>,
) -> anyhow::Result<PackageInventory> {
    if destination.exists() {
        bail!("package destination already exists");
    }
    let parent = destination
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let temp = Builder::new()
        .prefix(".extension-install-")
        .tempdir_in(parent)?;
    let compressed = File::open(archive_path)?;
    let decoder = GzDecoder::new(BufReader::new(compressed));
    let budget = limits
        .max_total_bytes
        .saturating_add((limits.max_files as u64).saturating_mul(2048))
        .saturating_add(1024);
    let mut archive = tar::Archive::new(decoder.take(budget));
    let mut seen = BTreeSet::new();
    let mut total = 0u64;
    let mut count = 0usize;
    for item in archive.entries()? {
        let mut item = item?;
        if !item.header().entry_type().is_file() {
            bail!("only regular package files are allowed");
        }
        let raw = item.path_bytes();
        let name = std::str::from_utf8(&raw)
            .context("archive path must be UTF-8")?
            .to_owned();
        safe_path(&name)?;
        if !seen.insert(name.to_lowercase()) {
            bail!("duplicate or case-colliding archive path");
        }
        count += 1;
        let size = item.size();
        total = total.checked_add(size).context("archive size overflow")?;
        if count > limits.max_files
            || size > limits.max_file_bytes
            || total > limits.max_total_bytes
        {
            bail!("archive exceeds resource limits");
        }
        let target = temp.path().join(&name);
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut output = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(target)?;
        let written = std::io::copy(&mut item, &mut output)?;
        if written != size {
            bail!("truncated archive file");
        }
        output.flush()?;
    }
    let mut decoder = archive.into_inner();
    let mut trailing = Vec::new();
    Read::by_ref(&mut decoder)
        .take(1024 * 1024)
        .read_to_end(&mut trailing)?;
    if trailing.iter().any(|b| *b != 0) || trailing.len() == 1024 * 1024 {
        bail!("unexpected data after package archive");
    }
    if decoder.limit() == 0 {
        bail!("archive exceeds decompression budget");
    }
    let mut compressed = decoder.into_inner().into_inner();
    let mut extra = [0u8; 1];
    if compressed.read(&mut extra)? != 0 {
        bail!("unexpected data after gzip member");
    }
    verify(temp.path())?;
    if destination.exists() {
        bail!("package destination appeared during verification");
    }
    fs::rename(temp.path(), destination)?;
    PackageInventory::read(destination, limits)
}
