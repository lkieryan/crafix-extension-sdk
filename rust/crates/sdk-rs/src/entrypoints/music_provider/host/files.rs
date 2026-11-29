use super::*;

/// An owned host grant. The raw component handle never crosses the SDK boundary.
pub struct GrantedFile {
    inner: wire::GrantedFile,
}

impl GrantedFile {
    pub(crate) fn new(inner: wire::GrantedFile) -> Self {
        Self { inner }
    }
    pub(crate) fn into_inner(self) -> wire::GrantedFile {
        self.inner
    }
    pub fn length(&self) -> ProviderResult<u64> {
        self.inner.length().map_err(Into::into)
    }
    pub fn read_at(&self, offset: u64, max_bytes: u32) -> ProviderResult<Vec<u8>> {
        self.inner.read_at(offset, max_bytes).map_err(Into::into)
    }
    pub fn write_at(&self, offset: u64, data: &[u8]) -> ProviderResult<u32> {
        self.inner.write_at(offset, data).map_err(Into::into)
    }
    pub fn flush(&self) -> ProviderResult<()> {
        self.inner.flush().map_err(Into::into)
    }
    pub fn close(self) {
        drop(self);
    }

    pub fn read_to_end(&self, max_bytes: u64) -> ProviderResult<Vec<u8>> {
        let length = self.length()?;
        if length > max_bytes {
            return Err(invalid_data("granted file exceeds read limit"));
        }
        let mut bytes = Vec::new();
        while (bytes.len() as u64) < length {
            let remaining = length - bytes.len() as u64;
            let chunk = self.read_at(bytes.len() as u64, remaining.min(64 * 1024) as u32)?;
            if chunk.is_empty() {
                return Err(invalid_data(
                    "granted file ended before its declared length",
                ));
            }
            if chunk.len() as u64 > remaining {
                return Err(invalid_data("granted file returned excess bytes"));
            }
            bytes.extend(chunk);
        }
        Ok(bytes)
    }
    pub fn write_all_at(&self, mut offset: u64, mut bytes: &[u8]) -> ProviderResult<()> {
        while !bytes.is_empty() {
            let chunk = &bytes[..bytes.len().min(64 * 1024)];
            let written = self.write_at(offset, chunk)? as usize;
            if written == 0 || written > chunk.len() {
                return Err(invalid_data("granted file write did not advance correctly"));
            }
            offset = offset
                .checked_add(written as u64)
                .ok_or_else(|| invalid_data("file offset overflow"))?;
            bytes = &bytes[written..];
        }
        Ok(())
    }
}
