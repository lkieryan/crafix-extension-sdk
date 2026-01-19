use extension_sdk::abi::guest::{JsonExtension, WasmExtension};
use extension_sdk::abi::host::{self, LogLevel};

struct HelloWasm;

impl WasmExtension for HelloWasm {
    fn init() -> Result<String, String> {
        host::log_str(LogLevel::Info, "hello-wasm-extension: init()");
        Ok("Hello from WASM".to_string())
    }
}

impl JsonExtension for HelloWasm {
    fn handle_json(request: String) -> Result<String, String> {
        host::log_str(
            LogLevel::Info,
            &format!("hello-wasm-extension: handle_json: {request}"),
        );
        Ok(format!("echo: {request}"))
    }
}

extension_sdk::register_extension!(HelloWasm);
extension_sdk::register_extension_json!(HelloWasm);

