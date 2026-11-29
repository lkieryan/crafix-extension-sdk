//! Host capabilities use the instance namespace and grants bound to the current Store.
use super::__bindings::crafix::music_provider::provider_host as wire;
use super::*;

mod files;
mod http;
pub use files::GrantedFile;
pub use http::{HttpBody, JsonResponse, http, http_json, http_open, with_json_body};

macro_rules! imported {
    ($operation:ident($($arg:expr),*)) => {{
        #[cfg(target_arch = "wasm32")]
        { wire::$operation($($arg),*).map_err(ProviderError::from) }
        #[cfg(not(target_arch = "wasm32"))]
        { let _ = || wire::$operation($($arg),*); Err::<_, ProviderError>(super::not_supported(concat!("host::", stringify!($operation)))) }
    }};
}
pub(crate) use imported;

pub fn now_ms() -> ProviderResult<i64> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(wire::now_ms())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Err(not_supported("host::now_ms"))
    }
}
pub fn is_cancelled() -> ProviderResult<bool> {
    #[cfg(target_arch = "wasm32")]
    {
        Ok(wire::is_cancelled())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Err(not_supported("host::is_cancelled"))
    }
}
pub fn check_cancelled() -> ProviderResult<()> {
    if is_cancelled()? {
        return Err(ProviderError {
            code: ErrorCode::Cancelled,
            message: "request cancelled".into(),
            retryable: false,
            retry_after_ms: None,
        });
    }
    Ok(())
}
pub fn log(entry: LogRecord) -> ProviderResult<()> {
    #[cfg(target_arch = "wasm32")]
    {
        wire::log(&entry.into());
        Ok(())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = entry;
        Err(not_supported("host::log"))
    }
}
pub fn storage_get(key: &str) -> ProviderResult<Option<StoredValue>> {
    let value: Option<wire::StoredValue> = imported!(storage_get(key))?;
    Ok(value.map(Into::into))
}
pub fn storage_put(request: StorageWrite) -> ProviderResult<String> {
    imported!(storage_put(&request.into()))
}
pub fn storage_delete(request: StorageDelete) -> ProviderResult<bool> {
    imported!(storage_delete(&request.into()))
}
pub fn storage_list(prefix: &str, page: PageRequest) -> ProviderResult<StoragePage> {
    let value: wire::StoragePage = imported!(storage_list(prefix, &page.into()))?;
    Ok(value.into())
}
pub fn cache_get(key: &str) -> ProviderResult<Option<Vec<u8>>> {
    imported!(cache_get(key))
}
pub fn cache_put(request: CacheWrite) -> ProviderResult<()> {
    imported!(cache_put(&request.into()))
}
pub fn cache_delete(key: &str) -> ProviderResult<bool> {
    imported!(cache_delete(key))
}
pub fn open_file(grant_id: &str, access: FileAccess) -> ProviderResult<GrantedFile> {
    let file = imported!(open_file(grant_id, access.into()))?;
    Ok(GrantedFile::new(file))
}
pub fn create_temp_file() -> ProviderResult<GrantedFile> {
    let file = imported!(create_temp_file())?;
    Ok(GrantedFile::new(file))
}

pub(crate) fn invalid_data(message: &str) -> ProviderError {
    ProviderError {
        code: ErrorCode::InvalidData,
        message: message.into(),
        retryable: false,
        retry_after_ms: None,
    }
}

pub(crate) fn report_cleanup_error(resource: &str, error: &ProviderError) {
    let entry = LogRecord {
        level: LogLevel::Warn,
        target: "music_provider.resource".into(),
        message: format!("{resource} cleanup failed"),
        fields: vec![KeyValue {
            key: "code".into(),
            value: format!("{:?}", error.code),
        }],
    };
    if let Err(log_error) = log(entry) {
        eprintln!(
            "{resource} cleanup failed ({:?}); diagnostic unavailable ({:?})",
            error.code, log_error.code
        );
    }
}
