use extension_core::{EntryContract, ExtensionManifest, HostKind, RuntimeKind};

const SOURCE: &str = r#"
schema_version = 3
id = "example.music"
name = "Music"
version = "1.0.0"
[entries.source]
contract = "audio_provider_component"
path = "core.wasm"
api_version = "0.3.0"
supported_hosts = ["server", "client"]
[[entries.source.capabilities]]
kind = "network"
host = "music.example"
[entries.settings]
contract = "configuration_page"
path = "ui/bundle.js"
api_version = "2.0.0"
nsh_version = "=0.7.0"
supported_hosts = ["client"]
[contributes.audio_runtime_contributions.music]
title = "Music"
entry = "source"
configuration_page = "settings"
"#;

fn parse(source: &str) -> ExtensionManifest {
    toml::from_str(source).unwrap()
}

#[test]
fn configuration_page_api_accepts_only_supported_releases() {
    for (version, supported) in [
        ("2.0.0", true),
        ("2.1.0", true),
        ("2.1.0-preview.1", false),
        ("2.2.0", false),
    ] {
        let manifest = parse(&SOURCE.replace("2.0.0", version));
        assert_eq!(manifest.normalize().is_ok(), supported, "{version}");
    }
}

#[test]
fn package_has_independent_runtime_entries_and_scoped_permissions() {
    let normalized = parse(SOURCE).normalize().unwrap();
    assert_eq!(normalized.entries.len(), 2);
    assert_eq!(
        normalized.entries["source"].runtime_kind,
        RuntimeKind::WasmComponent
    );
    assert_eq!(
        normalized.entries["settings"].runtime_kind,
        RuntimeKind::Nsh
    );
    assert_eq!(
        normalized.entries["settings"].supported_hosts,
        [HostKind::Client]
    );
    assert_eq!(normalized.entries["source"].requested_capabilities.len(), 1);
    assert!(
        normalized.entries["settings"]
            .requested_capabilities
            .is_empty()
    );
    assert_eq!(
        normalized.contributions[0].entry_id.as_deref(),
        Some("source")
    );
    assert_eq!(
        normalized.contributions[0].configuration_page.as_deref(),
        Some("settings")
    );
}

#[test]
fn rejects_legacy_schema_and_package_entry_fields() {
    assert!(
        parse(&SOURCE.replace("schema_version = 3", "schema_version = 2"))
            .normalize()
            .is_err()
    );
    assert!(
        toml::from_str::<ExtensionManifest>(&SOURCE.replacen(
            "[entries.source]",
            "entry = 'core.wasm'\n[entries.source]",
            1
        ))
        .is_err()
    );
}

#[test]
fn rejects_missing_wrong_and_unbound_entry_references() {
    for source in [
        SOURCE.replace("entry = \"source\"", "entry = \"missing\""),
        SOURCE.replace("entry = \"source\"", "entry = \"settings\""),
        SOURCE.replace("entry = \"source\"\n", ""),
        SOURCE.replace(
            "configuration_page = \"settings\"",
            "configuration_page = \"source\"",
        ),
    ] {
        assert!(parse(&source).normalize().is_err(), "{source}");
    }
}

#[test]
fn rejects_server_pages_and_missing_nsh_compatibility() {
    let server_page = SOURCE.replacen(
        "supported_hosts = [\"client\"]",
        "supported_hosts = [\"server\"]",
        1,
    );
    assert!(parse(&server_page).normalize().is_err());
    assert!(
        parse(&SOURCE.replace("nsh_version = \"=0.7.0\"\n", ""))
            .normalize()
            .is_err()
    );
}

#[test]
fn validates_paths_before_extraction() {
    for path in [
        "../outside",
        "/absolute",
        "a/../b",
        "a//b",
        "C:/file",
        "a\\b",
        "./file",
    ] {
        assert!(
            extension_core::manifest::validate_package_path(path).is_err(),
            "{path}"
        );
    }
    assert!(extension_core::manifest::validate_package_path("assets/icon.svg").is_ok());
}

#[test]
fn resource_contributions_need_no_dummy_runtime() {
    let source = r#"
schema_version = 3
id = "example.theme"
name = "Theme"
version = "1.0.0"
[contributes.themes.dark]
path = "themes/dark.json"
"#;
    let normalized = parse(source).normalize().unwrap();
    assert!(normalized.entries.is_empty());
    assert_eq!(
        normalized.contributions[0].relative_entry_path(),
        Some("themes/dark.json")
    );
}

#[test]
fn multiple_wasm_contracts_have_independent_entries() {
    let mut manifest = parse(SOURCE);
    let mut lyrics = manifest.entries["source"].clone();
    lyrics.path = Some("lyrics.wasm".into());
    lyrics.contract = EntryContract::LyricsProviderComponent;
    lyrics.api_version = semver::Version::new(0, 1, 3);
    manifest.entries.insert("lyrics".into(), lyrics);
    manifest
        .contributes
        .insert(
            "lyrics_providers",
            "lyrics",
            serde_json::json!({"title":"Lyrics", "entry":"lyrics"}),
        )
        .unwrap();
    assert_eq!(manifest.normalize().unwrap().entries.len(), 3);
}

#[test]
fn rejects_unknown_contribution_and_payload_fields() {
    assert!(
        parse(&SOURCE.replace("audio_runtime_contributions", "imaginary"))
            .normalize()
            .is_err()
    );
    assert!(
        parse(&(SOURCE.to_owned() + "ignored_typo = true\n"))
            .normalize()
            .is_err()
    );
}

#[test]
fn native_page_placement_is_not_a_webview() {
    let page = &parse(SOURCE).normalize().unwrap().entries["settings"];
    assert_eq!(
        page.placement.supported_running_locations,
        [extension_core::RunningLocationTarget::NshSurface]
    );
}

#[test]
fn commands_do_not_change_a_component_runtime() {
    let mut manifest = parse(SOURCE);
    manifest
        .contributes
        .insert(
            "commands",
            "refresh",
            serde_json::json!({"title":"Refresh", "entry":"source"}),
        )
        .unwrap();
    assert_eq!(
        manifest.normalize().unwrap().entries["source"].runtime_kind,
        RuntimeKind::WasmComponent
    );
}

#[test]
fn validates_entry_versions_bytecode_and_affinity() {
    assert!(
        parse(&SOURCE.replace("api_version = \"0.3.0\"", "api_version = \"0.1.3\""))
            .normalize()
            .is_err()
    );
    assert!(
        parse(&SOURCE.replace("ui/bundle.js", "ui/bundle.nshc"))
            .normalize()
            .is_err()
    );
    let mut manifest = parse(SOURCE);
    manifest
        .entries
        .get_mut("settings")
        .unwrap()
        .extension_kinds = vec![extension_core::ExtensionKind::Service];
    assert!(manifest.normalize().is_err());
}

#[test]
fn agent_servers_bind_to_an_explicit_native_entry() {
    let manifest: extension_core::ExtensionManifest = toml::from_str(r#"
schema_version = 3
id = "example.agent"
name = "Agent"
version = "1.0.0"
[entries.agent]
contract = "system_native_toolchain"
api_version = "1.0.0"
supported_hosts = ["server"]
capabilities = [{ kind = "download_file", host = "agent.example.test" }, { kind = "process_exec", program = "tools/*" }]
[contributes.agent_servers.helper]
entry = "agent"
name = "Helper"
[contributes.agent_servers.helper.targets.linux-x64]
archive = "https://agent.example.test/helper.tar.gz"
cmd = "./helper"
"#).unwrap();
    let normalized = manifest.normalize().unwrap();
    let entry = &normalized.entries["agent"];
    assert_eq!(
        entry.entry_contract,
        extension_core::EntryContract::SystemNativeToolchain
    );
    assert_eq!(
        entry.runtime_kind,
        extension_core::RuntimeKind::NativeRunner
    );
    assert_eq!(entry.extension_tier, extension_core::ExtensionTier::System);
    assert_eq!(entry.host_placement, extension_core::HostPlacement::Service);
    assert!(entry.required_entitlements.is_empty());
    assert_eq!(
        normalized.contributions[0].entry_id.as_deref(),
        Some("agent")
    );
    let mut invalid = manifest;
    invalid.entries.get_mut("agent").unwrap().contract =
        extension_core::EntryContract::ResourceBundle;
    assert!(invalid.normalize().is_err());
}

#[test]
fn rejects_entry_ids_with_filesystem_semantics() {
    for id in [
        ".",
        "..",
        "source.",
        "CON",
        "con.txt",
        "AUX",
        "NUL",
        "COM1",
        "LPT9",
        "../other",
        "source/child",
    ] {
        let mut manifest = parse(SOURCE);
        let entry = manifest.entries.remove("source").unwrap();
        manifest.contributes = Default::default();
        manifest.entries.insert(id.into(), entry);
        assert!(manifest.normalize().is_err(), "{id}");
    }
}

#[test]
fn validates_package_identity_before_any_host_path_is_formed() {
    for id in [
        ".",
        "..",
        "../other",
        "CON",
        "NUL.txt",
        "package.",
        " spaced",
        "spaced ",
        "package/child",
    ] {
        let mut manifest = parse(SOURCE);
        manifest.id = extension_core::ExtensionId::new(id);
        assert!(manifest.normalize().is_err(), "{id}");
    }
}

#[test]
fn package_icon_is_optional_and_names_a_relative_svg_file() {
    let mut manifest = parse(SOURCE);
    assert!(manifest.normalize().unwrap().package.icon.is_none());
    for invalid in [
        "",
        "../logo.svg",
        "/logo.svg",
        "https://example.org/logo.svg",
        "art/logo.png",
    ] {
        manifest.icon = Some(invalid.into());
        assert!(manifest.normalize().is_err(), "{invalid}");
    }
    manifest.icon = Some("art/logo.svg".into());
    assert_eq!(manifest.normalize().unwrap().package.icon, manifest.icon);
}

#[test]
fn schema_three_registers_skills_mcp_and_nsh_surfaces_with_scoped_ids() {
    let manifest = parse(
        r#"
schema_version = 3
id = "example.multi"
name = "Multi capability"
version = "1.0.0"
[entries.panel]
contract = "nsh_ui_surface"
path = "ui/panel.js"
api_version = "2.0.0"
nsh_version = "=0.7.0"
supported_hosts = ["client"]
[contributes.skills.shared]
title = "Shared"
skill_md = "skills/shared/SKILL.md"
resource_roots = ["skills/shared/references"]
reference_operations = ["read", "list"]
[contributes.mcp_servers.shared]
title = "Shared MCP"
[contributes.mcp_servers.shared.transport]
kind = "http"
endpoint = "https://mcp.example.test/api"
[contributes.ui_surfaces.shared]
title = "Shared surface"
entry = "panel"
"#,
    );
    let normalized = manifest.normalize().unwrap();
    assert_eq!(normalized.entries["panel"].runtime_kind, RuntimeKind::Nsh);
    assert_eq!(normalized.contributions.len(), 3);
    let skill = normalized
        .contributions
        .iter()
        .find(|item| item.point == extension_core::ExtensionPoint::Skill)
        .unwrap();
    let mcp = normalized
        .contributions
        .iter()
        .find(|item| item.point == extension_core::ExtensionPoint::McpServer)
        .unwrap();
    let ui = normalized
        .contributions
        .iter()
        .find(|item| item.point == extension_core::ExtensionPoint::UiSurface)
        .unwrap();
    assert_eq!(skill.contribution_id, mcp.contribution_id);
    assert_ne!(skill.reference(&manifest.id), mcp.reference(&manifest.id));
    assert_eq!(ui.entry_ref(&manifest.id).unwrap().entry_id, "panel");
    assert!(skill.entry_ref(&manifest.id).is_none());
    assert_eq!(skill.package_resource_paths(), ["skills/shared/SKILL.md"]);
    assert_eq!(skill.package_resource_roots(), ["skills/shared/references"]);
}

#[test]
fn rejects_unsafe_skill_and_mcp_resources_or_credentials() {
    let source = r#"
schema_version = 3
id = "example.resources"
name = "Resources"
version = "1.0.0"
[contributes.skills.guide]
title = "Guide"
skill_md = "skills/guide/SKILL.md"
resource_roots = ["skills/guide/references"]
reference_operations = ["read"]
[contributes.mcp_servers.remote]
title = "Remote"
[contributes.mcp_servers.remote.transport]
kind = "http"
endpoint = "https://mcp.example.test/api"
"#;
    for invalid in [
        source.replace("skills/guide/SKILL.md", "../SKILL.md"),
        source.replace("skills/guide/SKILL.md", "skills/guide/README.md"),
        source.replace("skills/guide/references", "../outside"),
        source.replace(
            "https://mcp.example.test/api",
            "https://user:secret@mcp.example.test/api",
        ),
        source.replace("https://mcp.example.test/api", "file:///tmp/mcp-server"),
        source.replace(
            "https://mcp.example.test/api",
            "https://mcp.example.test:65536/api",
        ),
        source.replace(
            "https://mcp.example.test/api",
            "https://mcp.example.test/api?access_token=secret",
        ),
    ] {
        assert!(parse(&invalid).normalize().is_err(), "{invalid}");
    }
}

#[test]
fn mcp_stdio_uses_only_its_bound_entry_and_exact_process_request() {
    let source = r#"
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
args = ["--stdio", "space separated value", "Unicode 参数"]
"#;
    assert!(parse(source).normalize().is_ok());
    assert!(
        parse(&source.replace("tools/server", "../server"))
            .normalize()
            .is_err()
    );
    assert!(
        parse(&source.replace("entry = \"server\"", "entry = \"unused\""))
            .normalize()
            .is_err()
    );
    assert!(parse(&source.replace("entry = \"server\"\n", ""))
        .normalize()
        .is_err());
    assert!(parse(&source.replace("program = \"tools/server\"", "program = \"tools/*\""))
        .normalize()
        .is_err());
    for field in ["headers = { Authorization = \"secret\" }", "env = { TOKEN = \"secret\" }", "program = \"tools/server\""] {
        assert!(parse(&format!("{source}\n{field}\n"))
            .normalize()
            .is_err());
    }
}

#[test]
fn ui_surface_requires_its_own_nsh_entry_contract() {
    let source = r#"
schema_version = 3
id = "example.surface"
name = "Surface"
version = "1.0.0"
[entries.panel]
contract = "configuration_page"
path = "ui/panel.js"
api_version = "2.0.0"
nsh_version = "=0.7.0"
supported_hosts = ["client"]
[contributes.ui_surfaces.panel]
title = "Panel"
entry = "panel"
"#;
    assert!(parse(source).normalize().is_err());
    assert!(
        parse(&source.replace("configuration_page", "nsh_ui_surface"))
            .normalize()
            .is_ok()
    );
}

#[test]
fn web_is_a_configuration_page_target_only() {
    let page = SOURCE.replace(
        "[entries.settings]",
        "[entries.settings]\nsupported_platforms=['web']",
    );
    let manifest = parse(&page).normalize().unwrap();
    assert_eq!(
        manifest.entries["settings"].supported_platforms,
        [extension_core::HostPlatform::Web]
    );
    for (entry, field) in [
        ("[entries.source]", "supported_platforms"),
        ("[entries.settings]", "builtin_only_platforms"),
    ] {
        let invalid = SOURCE.replace(entry, &format!("{entry}\n{field}=['web']"));
        assert!(parse(&invalid).normalize().is_err());
    }
}
