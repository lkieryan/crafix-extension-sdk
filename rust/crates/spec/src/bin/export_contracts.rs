use extension_core::{ExtensionManifest, page::*, scene::*, surface::*};
use std::{env, fs, path::PathBuf};
use ts_rs::TS;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let root = PathBuf::from(
        env::args_os()
            .nth(1)
            .ok_or("usage: export_contracts <sdk-root> [--check]")?,
    );
    let check = env::args().skip(2).any(|arg| arg == "--check");
    let temporary = tempfile::tempdir()?;
    let destination = if check {
        temporary.path()
    } else {
        root.as_path()
    };
    let schema_dir = destination.join("schema");
    let types_dir = destination.join("packages/ui/src/internal/generated");
    fs::create_dir_all(&schema_dir)?;
    fs::create_dir_all(&types_dir)?;
    let schemas = [
        (
            "manifest",
            serde_json::to_value(schemars::schema_for!(ExtensionManifest))?,
        ),
        (
            "bootstrap",
            serde_json::to_value(schemars::schema_for!(PageBootstrap))?,
        ),
        (
            "request",
            serde_json::to_value(schemars::schema_for!(PageRequest))?,
        ),
        (
            "response",
            serde_json::to_value(schemars::schema_for!(PageResponse))?,
        ),
        (
            "event",
            serde_json::to_value(schemars::schema_for!(PageEvent))?,
        ),
        (
            "surface-bootstrap",
            serde_json::to_value(schemars::schema_for!(UiSurfaceBootstrap))?,
        ),
        (
            "surface-request",
            serde_json::to_value(schemars::schema_for!(UiSurfaceRequest))?,
        ),
        (
            "surface-response",
            serde_json::to_value(schemars::schema_for!(UiSurfaceResponse))?,
        ),
        (
            "surface-event",
            serde_json::to_value(schemars::schema_for!(UiSurfaceEvent))?,
        ),
    ];
    for (name, schema) in &schemas {
        if *name != "manifest" {
            check_page_schema(schema)?;
        }
        fs::write(
            schema_dir.join(format!("{name}.schema.json")),
            format!("{}\n", serde_json::to_string_pretty(schema)?),
        )?;
    }
    let page: serde_json::Map<String, serde_json::Value> = schemas
        .into_iter()
        .filter(|(name, _)| *name != "manifest")
        .map(|(name, value)| (name.into(), value))
        .collect();
    fs::write(
        types_dir.join("schemas.ts"),
        format!(
            "export const schemas = {} as const;\n",
            serde_json::to_string_pretty(&page)?
        ),
    )?;
    fs::write(
        types_dir.join("constants.ts"),
        format!(
            "export const protocolVersion = {PAGE_PROTOCOL_VERSION};\nexport const channel = {PAGE_CHANNEL:?};\nexport const eventName = {PAGE_EVENT:?};\nexport const maxMessageBytes = {MAX_PAGE_MESSAGE_BYTES};\n"
        ),
    )?;
    let config = ts_rs::Config::default().with_out_dir(&types_dir);
    PageBootstrap::export_all(&config)?;
    PageRequest::export_all(&config)?;
    PageResponse::export_all(&config)?;
    PageEvent::export_all(&config)?;
    UiSurfaceBootstrap::export_all(&config)?;
    UiSurfaceRequest::export_all(&config)?;
    UiSurfaceResponse::export_all(&config)?;
    UiSurfaceEvent::export_all(&config)?;
    let scene_dir = types_dir.join("scene");
    fs::create_dir_all(&scene_dir)?;
    let scene_schemas = [
        (
            "bootstrap",
            serde_json::to_value(schemars::schema_for!(SceneBootstrap))?,
        ),
        (
            "request",
            serde_json::to_value(schemars::schema_for!(SceneRequest))?,
        ),
        (
            "response",
            serde_json::to_value(schemars::schema_for!(SceneResponse))?,
        ),
        (
            "event",
            serde_json::to_value(schemars::schema_for!(SceneEvent))?,
        ),
    ];
    let mut scene = serde_json::Map::new();
    for (name, schema) in scene_schemas {
        check_page_schema(&schema)?;
        fs::write(
            schema_dir.join(format!("scene-{name}.schema.json")),
            format!("{}\n", serde_json::to_string_pretty(&schema)?),
        )?;
        scene.insert(name.into(), schema);
    }
    fs::write(
        scene_dir.join("schemas.ts"),
        format!(
            "export const schemas = {} as const;\n",
            serde_json::to_string_pretty(&scene)?
        ),
    )?;
    fs::write(
        scene_dir.join("constants.ts"),
        format!(
            "export const protocolVersion = {PLAYBACK_SCENE_PROTOCOL_VERSION};\nexport const channel = {PLAYBACK_SCENE_CHANNEL:?};\nexport const eventName = {PLAYBACK_SCENE_EVENT:?};\nexport const maxMessageBytes = {MAX_SCENE_MESSAGE_BYTES};\nexport const maxSettingsBytes = {MAX_SCENE_SETTINGS_BYTES};\nexport const maxRange = {MAX_SCENE_RANGE};\n"
        ),
    )?;
    let scene_config = ts_rs::Config::default().with_out_dir(&scene_dir);
    SceneBootstrap::export_all(&scene_config)?;
    SceneRequest::export_all(&scene_config)?;
    SceneResponse::export_all(&scene_config)?;
    SceneEvent::export_all(&scene_config)?;
    fs::write(
        schema_dir.join("scene-settings.schema.json"),
        format!(
            "{}\n",
            serde_json::to_string_pretty(&schemars::schema_for!(
                extension_core::scene_settings::SceneSettingsSchema
            ))?
        ),
    )?;
    if check {
        for relative in ["schema", "packages/ui/src/internal/generated"] {
            let expected = files(&destination.join(relative))?;
            let actual = files(&root.join(relative))?;
            let actual = if relative == "schema" {
                actual
                    .into_iter()
                    .filter(|(name, _)| name.ends_with(".schema.json"))
                    .collect()
            } else {
                actual
            };
            if expected != actual {
                return Err(format!("generated {relative} differs; rerun export_contracts").into());
            }
        }
    }
    Ok(())
}

fn files(
    directory: &std::path::Path,
) -> std::io::Result<std::collections::BTreeMap<String, Vec<u8>>> {
    let mut result = std::collections::BTreeMap::new();
    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_dir() {
            for (child, bytes) in files(&entry.path())? {
                result.insert(format!("{name}/{child}"), bytes);
            }
        } else {
            result.insert(name, fs::read(entry.path())?);
        }
    }
    Ok(result)
}

fn check_page_schema(schema: &serde_json::Value) -> Result<(), Box<dyn std::error::Error>> {
    let Some(object) = schema.as_object() else {
        return Ok(());
    };
    for (key, value) in object {
        match key.as_str() {
            "$schema" | "title" | "description" | "default" | "format" | "type" | "enum"
            | "const" | "required" | "minimum" | "maximum" | "minLength" | "maxLength"
            | "minItems" | "maxItems" | "$ref" => {}
            "$defs" | "properties" => {
                for schema in value
                    .as_object()
                    .ok_or("invalid schema definitions")?
                    .values()
                {
                    check_page_schema(schema)?;
                }
            }
            "additionalProperties" | "items" => check_page_schema(value)?,
            "anyOf" | "oneOf" => {
                for schema in value.as_array().ok_or("invalid schema alternatives")? {
                    check_page_schema(schema)?;
                }
            }
            _ => {
                return Err(
                    format!("page validator must implement new schema keyword {key}").into(),
                );
            }
        }
    }
    Ok(())
}
