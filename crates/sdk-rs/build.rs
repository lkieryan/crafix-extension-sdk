fn main() {
    let out_dir = std::env::var("OUT_DIR").unwrap();

    let version = extension_core::WASM_API_VERSION;
    let major = (version.major as u16).to_be_bytes();
    let minor = (version.minor as u16).to_be_bytes();
    let patch = (version.patch as u16).to_be_bytes();

    std::fs::write(
        std::path::Path::new(&out_dir).join("version_bytes"),
        [major[0], major[1], minor[0], minor[1], patch[0], patch[1]],
    )
    .unwrap();
}
