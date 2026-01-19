use serde::{Deserialize, Serialize};

pub const ABI_VERSION_V1: u32 = 1;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InitResponse {
    pub ok: bool,
    #[serde(default)]
    pub value: Option<String>,
    #[serde(default)]
    pub error: Option<String>,
}

impl InitResponse {
    pub fn ok(value: impl Into<String>) -> Self {
        Self {
            ok: true,
            value: Some(value.into()),
            error: None,
        }
    }

    pub fn err(error: impl Into<String>) -> Self {
        Self {
            ok: false,
            value: None,
            error: Some(error.into()),
        }
    }
}

pub trait WasmExtension {
    fn init() -> Result<String, String>;
}

pub trait JsonExtension {
    fn handle_json(request: String) -> Result<String, String>;
}

fn pack_ptr_len(ptr: u32, len: u32) -> i64 {
    (((len as u64) << 32) | (ptr as u64)) as i64
}

fn return_string(value: String) -> i64 {
    let bytes = value.into_bytes();
    let ptr = bytes.as_ptr() as u32;
    let len = bytes.len() as u32;
    std::mem::forget(bytes);
    pack_ptr_len(ptr, len)
}

/// Allocate a guest buffer (host writes into it).
#[unsafe(no_mangle)]
pub extern "C" fn crafix_alloc(len: u32) -> u32 {
    let mut buf = Vec::<u8>::with_capacity(len as usize);
    let ptr = buf.as_mut_ptr();
    std::mem::forget(buf);
    ptr as u32
}

/// Deallocate a guest buffer previously returned by the guest.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn crafix_dealloc(ptr: u32, len: u32) {
    if ptr == 0 || len == 0 {
        return;
    }
    unsafe {
        let _ = Vec::<u8>::from_raw_parts(ptr as *mut u8, len as usize, len as usize);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn crafix_extension_abi_version() -> u32 {
    ABI_VERSION_V1
}

#[doc(hidden)]
pub fn __crafix_extension_init_impl<T: WasmExtension>() -> i64 {
    let resp = match T::init() {
        Ok(v) => InitResponse::ok(v),
        Err(e) => InitResponse::err(e),
    };
    match serde_json::to_string(&resp) {
        Ok(json) => return_string(json),
        Err(e) => return_string(
            serde_json::json!({
                "ok": false,
                "error": format!("failed to serialize init response: {e}"),
            })
            .to_string(),
        ),
    }
}

#[doc(hidden)]
pub fn __crafix_extension_handle_json_impl<T: JsonExtension>(ptr: u32, len: u32) -> i64 {
    let bytes = unsafe {
        if ptr == 0 || len == 0 {
            Vec::new()
        } else {
            std::slice::from_raw_parts(ptr as *const u8, len as usize).to_vec()
        }
    };

    let req = match String::from_utf8(bytes) {
        Ok(s) => s,
        Err(e) => {
            return return_string(
                serde_json::json!({
                    "ok": false,
                    "error": format!("invalid utf-8 request: {e}"),
                })
                .to_string(),
            );
        }
    };

    let resp = match T::handle_json(req) {
        Ok(v) => InitResponse::ok(v),
        Err(e) => InitResponse::err(e),
    };

    match serde_json::to_string(&resp) {
        Ok(json) => return_string(json),
        Err(e) => return_string(
            serde_json::json!({
                "ok": false,
                "error": format!("failed to serialize response: {e}"),
            })
            .to_string(),
        ),
    }
}
