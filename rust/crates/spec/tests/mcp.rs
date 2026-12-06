use extension_core::{
    Capability, EntryContract, EntryKind, ExtensionContributionPayload, ExtensionManifest,
    ExtensionMcpTransport, RuntimeKind,
};
use serde_json::json;

const LOCAL: &str = r#"
schema_version = 3
id = "example.local"
name = "Local MCP"
version = "1.0.0"
[entries.server]
contract = "mcp_server_stdio"
path = "tools/server"
api_version = "1.0.0"
supported_hosts = ["client", "server"]
capabilities = [{ kind = "process_exec", program = "tools/server" }]
[contributes.mcp_servers.local]
title = "Local"
entry = "server"
[contributes.mcp_servers.local.transport]
kind = "local_process"
args = ["--stdio", "space separated value", "Unicode 参数", ""]
"#;

fn local() -> ExtensionManifest {
    toml::from_str(LOCAL).unwrap()
}

fn with_args(args: Vec<String>) -> ExtensionManifest {
    let mut manifest = local();
    manifest.contributes = Default::default();
    manifest
        .contributes
        .insert(
            "mcp_servers",
            "local",
            json!({
                "title":"Local", "entry":"server", "transport":{"kind":"local_process", "args":args}
            }),
        )
        .unwrap();
    manifest
}

#[test]
fn local_program_and_permissions_come_only_from_the_bound_entry() {
    let normalized = local().normalize().unwrap();
    let entry = &normalized.entries["server"];
    assert_eq!(entry.entry_kind, EntryKind::McpServerStdio);
    assert_eq!(entry.entry_contract, EntryContract::McpServerStdio);
    assert_eq!(entry.path.as_deref(), Some("tools/server"));
    assert_eq!(entry.runtime_kind, RuntimeKind::NativeRunner);
    assert!(!entry.entry_contract.is_wasm());
    assert_eq!(
        entry.requested_capabilities,
        [Capability::ProcessExec {
            program: "tools/server".into()
        }]
    );
    let ExtensionContributionPayload::McpServer(server) = &normalized.contributions[0].payload
    else {
        panic!("MCP server payload")
    };
    assert_eq!(
        server.transport,
        ExtensionMcpTransport::LocalProcess {
            args: vec![
                "--stdio".into(),
                "space separated value".into(),
                "Unicode 参数".into(),
                "".into()
            ],
        }
    );
    for source in [
        LOCAL.replace("mcp_server_stdio", "system_native_toolchain"),
        LOCAL.replace("mcp_server_stdio", "lyrics_provider_component"),
        LOCAL.replace("api_version = \"1.0.0\"", "api_version = \"1.1.0\""),
        LOCAL.replace("path = \"tools/server\"\n", ""),
        LOCAL.replace(
            "capabilities = [{ kind = \"process_exec\", program = \"tools/server\" }]",
            "capabilities = []",
        ),
        LOCAL.replace("program = \"tools/server\"", "program = \"tools/*\""),
        LOCAL.replace("program = \"tools/server\"", "program = \"tools/other\""),
    ] {
        let manifest: ExtensionManifest = toml::from_str(&source).unwrap();
        assert!(manifest.normalize().is_err(), "{source}");
    }
    let mut manifest = local();
    let mut other = manifest.entries["server"].clone();
    manifest
        .entries
        .get_mut("server")
        .unwrap()
        .capabilities
        .clear();
    other.path = Some("tools/other".into());
    manifest.entries.insert("other".into(), other);
    assert!(manifest.normalize().is_err());
}

#[test]
fn local_arguments_preserve_argv_and_enforce_count_utf8_bytes_and_nul_limits() {
    for args in [
        vec![String::new(); 128],
        vec!["x".repeat(8192); 8],
        vec!["\t空白 参数\n".into()],
    ] {
        assert!(with_args(args).normalize().is_ok());
    }
    for args in [
        vec![String::new(); 129],
        vec!["x".repeat(8193)],
        vec!["界".repeat(2731)],
        vec!["x".repeat(8192); 9],
        vec!["before\0after".into()],
    ] {
        assert!(with_args(args).normalize().is_err());
    }
}

#[test]
fn http_mcp_is_static_and_rejects_entry_bindings_and_secret_configuration() {
    let source = r#"
schema_version = 3
id = "example.remote"
name = "Remote MCP"
version = "1.0.0"
[contributes.mcp_servers.remote]
title = "Remote"
[contributes.mcp_servers.remote.transport]
kind = "http"
endpoint = "https://mcp.example.test/api"
"#;
    let parse = |source: &str| {
        toml::from_str::<ExtensionManifest>(source)
            .unwrap()
            .normalize()
    };
    let normalized = parse(source).unwrap();
    assert!(normalized.entries.is_empty());
    assert!(normalized.contributions[0].entry_id.is_none());
    assert!(
        parse(&source.replace(
            "title = \"Remote\"",
            "title = \"Remote\"\nentry = \"server\""
        ))
        .is_err()
    );
    for field in [
        "args = ['--stdio']",
        "env = { TOKEN = 'secret' }",
        "headers = { Authorization = 'secret' }",
        "credentials = 'secret'",
        "program = 'tools/server'",
    ] {
        assert!(parse(&format!("{source}\n{field}\n")).is_err());
    }
}

#[test]
fn http_endpoints_require_valid_bracketed_ipv6_addresses() {
    for endpoint in [
        "https://[::1]/mcp",
        "https://[2001:db8::1]:443/mcp",
        "https://[::ffff:192.0.2.1]/mcp",
    ] {
        assert!(
            extension_core::manifest::validate_mcp_endpoint(endpoint).is_ok(),
            "{endpoint}"
        );
    }
    for endpoint in [
        "https://[::::]/mcp",
        "https://[1:2:3:4:5:6:7:8:9]/mcp",
        "https://[127.0.0.1]/mcp",
        "https://[::1]extra/mcp",
    ] {
        assert!(
            extension_core::manifest::validate_mcp_endpoint(endpoint).is_err(),
            "{endpoint}"
        );
    }
}
