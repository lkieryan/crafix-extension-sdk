use crate::runtime::error::{Error, Result};

pub use crate::runtime::sys::{DownloadRequest, DownloadResponse};

pub fn download_file(request: DownloadRequest) -> Result<DownloadResponse> {
    crate::runtime::sys::download_file(request).map_err(|e| Error::host("download_file", e))
}

