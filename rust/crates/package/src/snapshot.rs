use crate::{
    CHECKSUMS_FILENAME, Checksums, PackageInventory, PackageLimits, PackageSignature,
    SIGNATURE_FILENAME, TrustedKeys, package_digest,
};
use anyhow::{Context, bail};
use flate2::{Compression, write::GzEncoder};
use std::{
    fs::File,
    io::{Read, Seek},
    path::Path,
};

/// Returns an anonymous, rewound archive only after verifying the exact bytes written.
pub fn signed_snapshot(
    root: &Path,
    expected_digest: &str,
    keys: &TrustedKeys,
    limits: PackageLimits,
    temporary_dir: &Path,
) -> anyhow::Result<File> {
    let inventory = PackageInventory::read(root, limits)?;
    let read = |name: &str| -> anyhow::Result<Vec<u8>> {
        let path = inventory
            .files
            .get(name)
            .context("missing signed package file")?;
        let mut bytes = Vec::new();
        File::open(path)?
            .take(limits.max_file_bytes.saturating_add(1))
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > limits.max_file_bytes {
            bail!("package file exceeds size limit");
        }
        Ok(bytes)
    };
    let manifest = read(CHECKSUMS_FILENAME)?;
    if package_digest(&manifest) != expected_digest {
        bail!("installed package digest changed");
    }
    let signature = read(SIGNATURE_FILENAME)?;
    keys.verify(
        &manifest,
        &serde_json::from_slice::<PackageSignature>(&signature)?,
    )?;
    let checksums: Checksums = serde_json::from_slice(&manifest)?;
    if checksums.schema_version != 1
        || !inventory
            .files
            .keys()
            .filter(|p| p.as_str() != CHECKSUMS_FILENAME && p.as_str() != SIGNATURE_FILENAME)
            .eq(checksums.files.keys())
    {
        bail!("signed package inventory differs from installed files");
    }
    let spool = tempfile::tempfile_in(temporary_dir)?;
    let mut archive = tar::Builder::new(GzEncoder::new(spool, Compression::fast()));
    let mut total = 0u64;
    let mut append = |name: &str, bytes: &[u8]| -> anyhow::Result<()> {
        total = total
            .checked_add(bytes.len() as u64)
            .context("package size overflow")?;
        if total > limits.max_total_bytes {
            bail!("package exceeds total size limit");
        }
        let mut header = tar::Header::new_gnu();
        header.set_mode(0o644);
        header.set_size(bytes.len() as u64);
        header.set_mtime(0);
        header.set_cksum();
        Ok(archive.append_data(&mut header, name, bytes)?)
    };
    append(CHECKSUMS_FILENAME, &manifest)?;
    append(SIGNATURE_FILENAME, &signature)?;
    for (name, digest) in checksums.files {
        let bytes = read(&name)?;
        if crate::signature::digest(&bytes) != digest {
            bail!("package file changed during snapshot: {name}");
        }
        append(&name, &bytes)?;
    }
    let mut file = archive.into_inner()?.finish()?;
    file.rewind()?;
    Ok(file)
}
