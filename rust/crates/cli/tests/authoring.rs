use base64::{Engine, engine::general_purpose::STANDARD};
use crafyx_extension_package::{
    Checksums, PackageLimits, SigningIdentity, TrustedKeys, extract_verified, package_digest,
};
use std::{
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpListener,
    process::Command,
};

fn project(root: &std::path::Path) -> std::path::PathBuf {
    let path = root.join("theme");
    fs::create_dir(&path).unwrap();
    fs::write(path.join("extension.toml"), "schema_version=3\nid='test.theme'\nname='Theme'\nversion='1.0.0'\nassets=['theme.json']\n[contributes.themes.default]\npath='theme.json'\n").unwrap();
    fs::write(path.join("extension.build.toml"), "[entries]\n").unwrap();
    fs::write(path.join("theme.json"), "{}").unwrap();
    path
}
fn cli() -> Command {
    Command::new(env!("CARGO_BIN_EXE_crafyx-extension"))
}

#[test]
fn resource_project_builds_checks_and_produces_a_verified_signed_package() {
    let temp = tempfile::tempdir().unwrap();
    let source = project(temp.path());
    let brand = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 32 32"><circle r="12" fill="#0084ff"/></svg>"##;
    let manifest = source.join("extension.toml");
    fs::write(&manifest, format!("icon='assets/brand.svg'\n{}", fs::read_to_string(&manifest).unwrap())).unwrap();
    fs::create_dir(source.join("assets")).unwrap();
    fs::write(source.join("assets/brand.svg"), brand).unwrap();
    let target = temp.path().join("target");
    assert!(
        cli()
            .arg("check")
            .arg("--project")
            .arg(&source)
            .arg("--target-dir")
            .arg(&target)
            .output()
            .unwrap()
            .status
            .success()
    );
    let key = temp.path().join("key");
    fs::write(&key, [9u8; 32]).unwrap();
    let package = temp.path().join("theme.tar.gz");
    let output = cli()
        .arg("pack")
        .arg("--project")
        .arg(&source)
        .arg("--target-dir")
        .arg(&target)
        .arg("--output")
        .arg(&package)
        .args(["--key-id", "test", "--key-file"])
        .arg(key)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let identity = SigningIdentity::new("test".into(), [9; 32]).unwrap();
    let mut trusted = TrustedKeys::default();
    trusted
        .insert("test".into(), identity.public_key())
        .unwrap();
    let installed = extract_verified(
        &package,
        &temp.path().join("installed"),
        &trusted,
        PackageLimits::default(),
    )
    .unwrap();
    assert_eq!(installed.manifest.name, "Theme");
    assert_eq!(installed.normalized.package.icon.as_deref(), Some("assets/brand.svg"));
    let retained = &installed.files["assets/brand.svg"];
    assert_eq!(fs::read_to_string(retained).unwrap(), brand);
    fs::write(retained, brand.replace("#0084ff", "#ffffff")).unwrap();
    assert!(crafyx_extension_package::verify_directory(&temp.path().join("installed"), &trusted, PackageLimits::default()).is_err());
    assert!(!installed.files.contains_key("extension.build.toml"));
}

#[test]
fn development_upload_uses_package_identity_and_reports_host_diagnostics() {
    let temp = tempfile::tempdir().unwrap();
    let source = project(temp.path());
    let token = temp.path().join("token");
    fs::write(&token, "test-session-token").unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        for step in 0..3 {
            let (mut stream, _) = listener.accept().unwrap();
            stream
                .set_read_timeout(Some(std::time::Duration::from_secs(10)))
                .unwrap();
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut first = String::new();
            reader.read_line(&mut first).unwrap();
            let mut length = 0usize;
            let mut authorized = false;
            loop {
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                if line == "\r\n" {
                    break;
                }
                let lower = line.to_ascii_lowercase();
                if let Some(value) = lower.strip_prefix("content-length:") {
                    length = value.trim().parse().unwrap();
                }
                if lower.trim() == "authorization: bearer test-session-token" {
                    authorized = true;
                }
            }
            assert!(authorized);
            let mut body = vec![0; length];
            reader.read_exact(&mut body).unwrap();
            let response = match step {
                0 => {
                    assert!(first.starts_with("GET /v1/extension-development "));
                    serde_json::json!({"protocol_version":1,"manifest_schema":3,"page_protocol":2})
                }
                1 => {
                    assert!(first.starts_with("PUT /v1/extension-development "));
                    let request: extension_core::development::DevelopmentPackage =
                        serde_json::from_slice(&body).unwrap();
                    let checksum_bytes = STANDARD.decode(request.checksums_base64).unwrap();
                    assert_eq!(request.package_digest, package_digest(&checksum_bytes));
                    let contents = request
                        .files
                        .into_iter()
                        .map(|(name, bytes)| (name, STANDARD.decode(bytes).unwrap()))
                        .collect();
                    assert_eq!(
                        checksum_bytes,
                        Checksums::from_contents(&contents).to_bytes().unwrap()
                    );
                    serde_json::json!({"session_id":"session-1","package_digest":request.package_digest,"configuration_page_opened":true})
                }
                _ => {
                    assert!(first.contains("/events?"));
                    serde_json::json!({"session_id":"session-1","next_cursor":1,"state":"active","events":[{"sequence":1,"level":"error","source":"page","message":"Author-visible diagnostic","location":{"file":"configuration.tsx","line":12,"column":3}}]})
                }
            };
            let body = serde_json::to_vec(&response).unwrap();
            write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len()).unwrap();
            stream.write_all(&body).unwrap();
        }
    });
    let output = cli()
        .arg("dev")
        .arg("--project")
        .arg(source)
        .arg("--target-dir")
        .arg(temp.path().join("target"))
        .arg("--endpoint")
        .arg(address.to_string())
        .arg("--token-file")
        .arg(token)
        .arg("--once")
        .env("HTTP_PROXY", "http://127.0.0.1:1")
        .env("ALL_PROXY", "http://127.0.0.1:1")
        .output()
        .unwrap();
    server.join().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Author-visible diagnostic"));
    assert!(stderr.contains("configuration.tsx:12:3"));
}

#[test]
fn development_rejects_non_loopback_endpoints() {
    let temp = tempfile::tempdir().unwrap();
    let source = project(temp.path());
    let output = cli()
        .arg("dev")
        .arg("--project")
        .arg(source)
        .args([
            "--endpoint",
            "192.0.2.1:9000",
            "--token-file",
            "does-not-exist",
            "--once",
        ])
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("loopback"));
}
