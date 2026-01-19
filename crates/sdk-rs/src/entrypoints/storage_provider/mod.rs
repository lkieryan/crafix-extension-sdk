//! Storage provider entrypoint (supported by the runtime).

use extension_core::{music, storage};

pub trait StorageProviderExtension: Send + Sync + 'static {
    fn new() -> Self
    where
        Self: Sized;

    fn init(&mut self) -> Result<(), String> {
        Ok(())
    }

    fn list(
        &mut self,
        path: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<storage::Page, String>;

    fn resolve_stream(&mut self, entry_id: String) -> Result<music::StreamRequest, String>;
}

static mut EXTENSION: Option<Box<dyn StorageProviderExtension>> = None;

#[doc(hidden)]
pub fn register_extension(build_extension: fn() -> Box<dyn StorageProviderExtension>) {
    unsafe { EXTENSION = Some((build_extension)()) }
}

#[cfg(target_arch = "wasm32")]
fn extension_mut() -> Option<&'static mut dyn StorageProviderExtension> {
    #[expect(static_mut_refs)]
    unsafe {
        EXTENSION.as_deref_mut()
    }
}

#[cfg(target_arch = "wasm32")]
mod wit {
    wit_bindgen::generate!({
        skip: ["init-extension"],
        world: "storage-provider",
        path: "../../wit/v0.1.0",
        with: {
            "crafix:extension/host": crate::runtime::sys::bindings,
        },
    });
}

#[cfg(target_arch = "wasm32")]
use wit::crafix::extension::{music as wit_music, storage as wit_storage};

#[cfg(target_arch = "wasm32")]
impl From<storage::EntryKind> for wit_storage::EntryKind {
    fn from(kind: storage::EntryKind) -> Self {
        match kind {
            storage::EntryKind::File => Self::File,
            storage::EntryKind::Dir => Self::Dir,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<storage::Entry> for wit_storage::Entry {
    fn from(entry: storage::Entry) -> Self {
        Self {
            id: entry.id,
            stable_id: entry.stable_id,
            etag: entry.etag,
            name: entry.name,
            path: entry.path,
            kind: entry.kind.into(),
            size_bytes: entry.size_bytes,
            mime_type: entry.mime_type,
            modified_ms: entry.modified_ms,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<storage::Page> for wit_storage::Page {
    fn from(page: storage::Page) -> Self {
        Self {
            items: page.items.into_iter().map(Into::into).collect(),
            next_cursor: page.next_cursor,
        }
    }
}

#[cfg(target_arch = "wasm32")]
impl From<music::StreamRequest> for wit_music::StreamRequest {
    fn from(req: music::StreamRequest) -> Self {
        Self {
            url: req.url,
            headers: req.headers,
            mime_type: req.mime_type,
        }
    }
}

#[cfg(target_arch = "wasm32")]
wit::export!(Component with_types_in wit);

#[cfg(target_arch = "wasm32")]
struct Component;

#[cfg(target_arch = "wasm32")]
impl wit::Guest for Component {
    fn list_entries(
        path: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<wit_storage::Page, String> {
        let Some(ext) = extension_mut() else {
            return Err("extension is not registered (init-extension not called)".into());
        };

        let page = ext.list(path, cursor, limit)?;
        Ok(page.into())
    }

    fn resolve_stream(entry_id: String) -> Result<wit_music::StreamRequest, String> {
        let Some(ext) = extension_mut() else {
            return Err("extension is not registered (init-extension not called)".into());
        };

        let req = ext.resolve_stream(entry_id)?;
        Ok(req.into())
    }
}
