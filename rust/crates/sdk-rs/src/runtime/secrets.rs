use crate::runtime::error::{Error, Result};

pub struct Secrets;

impl Secrets {
    pub fn has(key: &str) -> Result<bool> {
        crate::runtime::sys::secrets_has(key).map_err(|e| Error::host("secrets_has", e))
    }

    pub fn get(key: &str) -> Result<Option<Vec<u8>>> {
        crate::runtime::sys::secrets_get(key).map_err(|e| Error::host("secrets_get", e))
    }

    pub fn set(key: &str, value: &[u8]) -> Result<()> {
        crate::runtime::sys::secrets_set(key, value).map_err(|e| Error::host("secrets_set", e))
    }

    pub fn delete(key: &str) -> Result<bool> {
        crate::runtime::sys::secrets_delete(key).map_err(|e| Error::host("secrets_delete", e))
    }

    pub fn list_keys() -> Result<Vec<String>> {
        crate::runtime::sys::secrets_list_keys().map_err(|e| Error::host("secrets_list_keys", e))
    }
}
