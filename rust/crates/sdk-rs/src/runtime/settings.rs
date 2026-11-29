use crate::runtime::error::{Error, Result};

pub struct Settings;

impl Settings {
    pub fn revision() -> Result<u64> {
        crate::runtime::sys::settings_revision().map_err(|e| Error::host("settings_revision", e))
    }

    pub fn has(key: &str) -> Result<bool> {
        crate::runtime::sys::settings_has(key).map_err(|e| Error::host("settings_has", e))
    }

    pub fn get(key: &str) -> Result<Option<String>> {
        crate::runtime::sys::settings_get(key).map_err(|e| Error::host("settings_get", e))
    }

    pub fn set(key: &str, value: &str) -> Result<()> {
        crate::runtime::sys::settings_set(key, value).map_err(|e| Error::host("settings_set", e))
    }

    pub fn delete(key: &str) -> Result<bool> {
        crate::runtime::sys::settings_delete(key).map_err(|e| Error::host("settings_delete", e))
    }

    pub fn list_keys() -> Result<Vec<String>> {
        crate::runtime::sys::settings_list_keys().map_err(|e| Error::host("settings_list_keys", e))
    }

    pub fn get_json<T: serde::de::DeserializeOwned>(key: &str) -> Result<Option<T>> {
        let Some(raw) = Self::get(key)? else {
            return Ok(None);
        };
        let value = serde_json::from_str(&raw).map_err(|e| Error::Json {
            message: format!("decode settings json failed for {key:?}: {e}"),
        })?;
        Ok(Some(value))
    }

    pub fn set_json<T: serde::Serialize>(key: &str, value: &T) -> Result<()> {
        let raw = serde_json::to_string(value).map_err(|e| Error::Json {
            message: format!("encode settings json failed for {key:?}: {e}"),
        })?;
        Self::set(key, &raw)
    }
}
