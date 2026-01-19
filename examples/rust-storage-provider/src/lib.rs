use extension_sdk::entrypoints::storage_provider::StorageProviderExtension;
use extension_sdk::{music, storage};

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
struct ExampleStorageProvider;

impl StorageProviderExtension for ExampleStorageProvider {
    fn new() -> Self {
        Self
    }

    fn list(
        &mut self,
        path: String,
        cursor: Option<String>,
        limit: u32,
    ) -> Result<storage::Page, String> {
        if limit == 0 {
            return Ok(storage::Page {
                items: Vec::new(),
                next_cursor: None,
            });
        }

        if path != "/" && path != "" {
            return Ok(storage::Page {
                items: Vec::new(),
                next_cursor: None,
            });
        }

        let items = [
            storage::Entry {
                id: "dir-music".to_string(),
                stable_id: Some("dir-music".to_string()),
                etag: Some("v1".to_string()),
                name: "Music".to_string(),
                path: "/Music".to_string(),
                kind: storage::EntryKind::Dir,
                size_bytes: None,
                mime_type: None,
                modified_ms: None,
            },
            storage::Entry {
                id: "file-hello".to_string(),
                stable_id: Some("file-hello".to_string()),
                etag: Some("v1".to_string()),
                name: "Hello.mp3".to_string(),
                path: "/Hello.mp3".to_string(),
                kind: storage::EntryKind::File,
                size_bytes: None,
                mime_type: Some("audio/mpeg".to_string()),
                modified_ms: None,
            },
        ];

        let cursor = cursor.as_deref();
        let (start, next_cursor) = match cursor {
            None => (0usize, Some("1".to_string())),
            Some("1") => (1usize, None),
            Some(_) => {
                return Ok(storage::Page {
                    items: Vec::new(),
                    next_cursor: None,
                });
            }
        };

        let slice = &items[start..];
        let count = limit.min(slice.len() as u32) as usize;
        let page_items = slice[..count].to_vec();

        let has_more = start + count < items.len();
        let next_cursor = if has_more { next_cursor } else { None };

        Ok(storage::Page {
            items: page_items,
            next_cursor,
        })
    }

    fn resolve_stream(&mut self, entry_id: String) -> Result<music::StreamRequest, String> {
        if entry_id != "file-hello" {
            return Err(format!("unknown entry_id: {entry_id}"));
        }

        Ok(music::StreamRequest {
            url: "https://example.com/hello.mp3".to_string(),
            headers: Vec::new(),
            mime_type: Some("audio/mpeg".to_string()),
        })
    }
}

extension_sdk::register_storage_provider_extension!(ExampleStorageProvider);
