mod archive;
mod development;
mod icon;
mod inventory;
pub use icon::{read_package_icon, validate_icon_svg};
mod signature;
mod snapshot;
pub use snapshot::signed_snapshot;

pub use archive::{extract_integrity_checked, extract_verified, pack};
pub use development::stage_development;
pub use inventory::{PackageInventory, PackageLimits, verify_directory, verify_integrity};
pub use signature::{
    CHECKSUMS_FILENAME, Checksums, PackageSignature, SIGNATURE_FILENAME, SigningIdentity,
    TrustedKeys, package_digest,
};
