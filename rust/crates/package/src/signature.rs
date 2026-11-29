use anyhow::{Context, bail};
use base64::{Engine, engine::general_purpose::STANDARD};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const CHECKSUMS_FILENAME: &str = "checksums.json";
pub const SIGNATURE_FILENAME: &str = "signature.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Checksums {
    pub schema_version: u32,
    pub files: BTreeMap<String, String>,
}

impl Checksums {
    pub fn from_contents(contents: &BTreeMap<String, Vec<u8>>) -> Self {
        Self {
            schema_version: 1,
            files: contents
                .iter()
                .map(|(name, bytes)| (name.clone(), digest(bytes)))
                .collect(),
        }
    }
    pub fn to_bytes(&self) -> anyhow::Result<Vec<u8>> {
        Ok(serde_json::to_vec_pretty(self)?)
    }
}

pub fn package_digest(checksums_bytes: &[u8]) -> String {
    digest(checksums_bytes)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PackageSignature {
    pub schema_version: u32,
    pub key_id: String,
    pub algorithm: String,
    pub signed_file: String,
    pub signature_base64: String,
}

impl PackageSignature {
    pub fn validate(&self) -> anyhow::Result<()> {
        if self.schema_version != 1
            || self.algorithm != "ed25519"
            || self.signed_file != CHECKSUMS_FILENAME
        {
            bail!("unsupported package signature metadata");
        }
        if self.key_id.is_empty()
            || self.key_id.len() > 128
            || self.key_id.chars().any(char::is_control)
        {
            bail!("invalid signing key identifier");
        }
        Signature::from_slice(
            &STANDARD
                .decode(&self.signature_base64)
                .context("invalid signature encoding")?,
        )?;
        Ok(())
    }
}

pub struct SigningIdentity {
    pub key_id: String,
    key: SigningKey,
}

impl SigningIdentity {
    pub fn new(key_id: String, secret: [u8; 32]) -> anyhow::Result<Self> {
        if key_id.is_empty() || key_id.len() > 128 || key_id.chars().any(char::is_control) {
            bail!("invalid signing key identifier");
        }
        Ok(Self {
            key_id,
            key: SigningKey::from_bytes(&secret),
        })
    }
    pub fn public_key(&self) -> [u8; 32] {
        self.key.verifying_key().to_bytes()
    }
    pub(crate) fn sign(&self, bytes: &[u8]) -> PackageSignature {
        PackageSignature {
            schema_version: 1,
            key_id: self.key_id.clone(),
            algorithm: "ed25519".into(),
            signed_file: CHECKSUMS_FILENAME.into(),
            signature_base64: STANDARD.encode(self.key.sign(bytes).to_bytes()),
        }
    }
}

#[derive(Default)]
pub struct TrustedKeys(BTreeMap<String, VerifyingKey>);

impl TrustedKeys {
    pub fn insert(&mut self, id: String, public_key: [u8; 32]) -> anyhow::Result<()> {
        self.0.insert(id, VerifyingKey::from_bytes(&public_key)?);
        Ok(())
    }
    pub(crate) fn verify(&self, bytes: &[u8], signature: &PackageSignature) -> anyhow::Result<()> {
        signature.validate()?;
        let key = self
            .0
            .get(&signature.key_id)
            .context("package signer is not trusted")?;
        let signature = STANDARD
            .decode(&signature.signature_base64)
            .context("invalid signature encoding")?;
        key.verify_strict(bytes, &Signature::from_slice(&signature)?)
            .context("package signature verification failed")
    }
}

pub(crate) fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
