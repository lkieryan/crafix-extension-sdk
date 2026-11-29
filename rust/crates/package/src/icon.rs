use anyhow::{Context, Result, ensure};
use cap_std::{ambient_authority, fs::Dir};
use roxmltree::{Document, ParsingOptions};
use std::{collections::HashMap, io::Read, path::Path};
use svgtypes::{Color, FuncIRI, Length, LengthUnit, NumberListParser, Paint, ViewBox};

const SVG: &str = "http://www.w3.org/2000/svg";
const MAX_BYTES: usize = 64 * 1024;

/// Read a declared package icon without exposing the caller's filesystem to the image renderer.
pub fn read_package_icon(root: &Path, relative_path: &str) -> Result<String> {
    extension_core::manifest::validate_icon_path(relative_path).map_err(anyhow::Error::msg)?;
    crate::inventory::safe_path(relative_path)?;
    let dir = Dir::open_ambient_dir(root, ambient_authority())?;
    let mut relative = std::path::PathBuf::new();
    for part in relative_path.split('/') {
        relative.push(part);
        ensure!(
            !dir.symlink_metadata(&relative)?.is_symlink(),
            "icon path contains a symlink"
        );
    }
    let meta = dir.metadata(&relative)?;
    ensure!(
        meta.is_file() && meta.len() <= MAX_BYTES as u64,
        "icon must be a regular SVG file of at most 64 KiB"
    );
    let file = dir.open(relative)?;
    let mut bytes = Vec::new();
    file.take(MAX_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    validate_icon_svg(&bytes)?;
    Ok(String::from_utf8(bytes)?)
}

/// Validates a standalone, static SVG. No scripts, stylesheets, external assets or embedded images.
pub fn validate_icon_svg(bytes: &[u8]) -> Result<&str> {
    ensure!(bytes.len() <= MAX_BYTES, "SVG icon exceeds 64 KiB");
    let svg = std::str::from_utf8(bytes).context("icon must be UTF-8")?;
    let doc = Document::parse_with_options(
        svg,
        ParsingOptions {
            nodes_limit: 2048,
            ..Default::default()
        },
    )?;
    let root = doc.root_element();
    ensure!(
        root.has_tag_name((SVG, "svg")),
        "icon root must be svg in the SVG namespace"
    );
    validate_viewport(root)?;
    let mut ids = HashMap::new();
    let mut references = Vec::new();
    for node in doc.descendants() {
        ensure!(
            !node.is_pi(),
            "SVG processing instructions are not supported"
        );
        if !node.is_element() {
            continue;
        }
        let tag = node.tag_name().name();
        ensure!(
            node.tag_name().namespace() == Some(SVG)
                && (node == root
                    || matches!(
                        tag,
                        "g" | "defs"
                            | "path"
                            | "rect"
                            | "circle"
                            | "ellipse"
                            | "line"
                            | "polyline"
                            | "polygon"
                            | "linearGradient"
                            | "radialGradient"
                            | "stop"
                            | "clipPath"
                            | "title"
                            | "desc"
                    )),
            "unsupported icon element {tag}"
        );
        ensure!(
            node.ancestors().take(34).count() <= 33,
            "SVG icon is nested too deeply"
        );
        for attr in node.attributes() {
            let (name, value) = (attr.name(), attr.value().trim());
            if attr.namespace() == Some("http://www.w3.org/XML/1998/namespace")
                && name == "space"
                && matches!(value, "default" | "preserve")
            {
                continue;
            }
            ensure!(
                attr.namespace().is_none(),
                "unsupported namespaced SVG attribute {name}"
            );
            let valid = match name {
                "style" => {
                    for declaration in value.split(';').map(str::trim).filter(|s| !s.is_empty()) {
                        let (property, val) = declaration
                            .split_once(':')
                            .context("invalid icon style declaration")?;
                        ensure!(
                            presentation(property.trim(), val.trim(), &mut references),
                            "unsupported icon style property or value: {property}"
                        );
                    }
                    true
                }
                "id" => identifier(value) && ids.insert(value, tag).is_none(),
                "viewBox" => tag == "svg",
                "version" => tag == "svg" && matches!(value, "1.0" | "1.1" | "2.0"),
                "preserveAspectRatio" => value.parse::<svgtypes::AspectRatio>().is_ok(),
                "width" | "height" if tag == "svg" => true,
                "x" | "y" | "cx" | "cy" | "r" | "rx" | "ry" | "fx" | "fy" | "fr" | "x1" | "x2"
                | "y1" | "y2" | "width" | "height" | "offset" | "pathLength" => {
                    value.parse::<Length>().is_ok()
                }
                "d" => tag == "path" && svgtypes::PathParser::from(value).all(|v| v.is_ok()),
                "points" => {
                    matches!(tag, "polyline" | "polygon")
                        && NumberListParser::from(value).all(|n| n.is_ok())
                }
                "transform" | "gradientTransform" => {
                    svgtypes::TransformListParser::from(value).all(|t| t.is_ok())
                }
                "gradientUnits" | "clipPathUnits" => {
                    matches!(value, "userSpaceOnUse" | "objectBoundingBox")
                }
                "spreadMethod" => matches!(value, "pad" | "repeat" | "reflect"),
                _ => presentation(name, value, &mut references),
            };
            ensure!(valid, "unsupported icon attribute or value: {name}");
        }
        if node.ancestors().any(|n| n.has_tag_name((SVG, "clipPath"))) {
            ensure!(
                node.attribute("clip-path").is_none() && node.attribute("style").is_none(),
                "nested clipping is not supported"
            );
        }
    }
    for (id, clip) in references {
        ensure!(
            matches!(
                (ids.get(id).copied(), clip),
                (Some("clipPath"), true) | (Some("linearGradient" | "radialGradient"), false)
            ),
            "unknown or invalid icon fragment"
        );
    }
    Ok(svg)
}

fn validate_viewport(root: roxmltree::Node<'_, '_>) -> Result<()> {
    const LIMIT: f64 = 4096.0;
    let within = |n: f64| n > 0.0 && n <= LIMIT;
    let view = root
        .attribute("viewBox")
        .map(str::parse::<ViewBox>)
        .transpose()?;
    if let Some(v) = view {
        ensure!(
            within(v.w) && within(v.h),
            "icon viewBox exceeds intrinsic size limit"
        );
    }
    let dimension = |key| -> Result<Option<f64>> {
        let Some(length) = root.attribute(key).map(str::parse::<Length>).transpose()? else {
            return Ok(None);
        };
        if length.unit == LengthUnit::Percent {
            ensure!(
                length.number > 0.0 && length.number <= 100.0 && view.is_some(),
                "relative icon dimensions require a viewBox"
            );
            return Ok(None);
        }
        ensure!(
            matches!(length.unit, LengthUnit::None | LengthUnit::Px) && within(length.number),
            "invalid intrinsic icon dimension"
        );
        Ok(Some(length.number))
    };
    match (dimension("width")?, dimension("height")?, view) {
        (Some(_), Some(_), _) | (None, None, Some(_)) => Ok(()),
        (Some(w), None, Some(v)) if within(w * v.h / v.w) => Ok(()),
        (None, Some(h), Some(v)) if within(h * v.w / v.h) => Ok(()),
        _ => anyhow::bail!("icon must have a bounded viewBox or explicit width and height"),
    }
}

fn identifier(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
}

fn presentation<'a>(name: &str, value: &'a str, refs: &mut Vec<(&'a str, bool)>) -> bool {
    match name {
        "fill" | "stroke" => match Paint::from_str(value) {
            Ok(Paint::FuncIRI(id, _)) if identifier(id) => {
                refs.push((id, false));
                true
            }
            Ok(Paint::None | Paint::CurrentColor | Paint::Color(_) | Paint::Inherit) => true,
            _ => false,
        },
        "clip-path" => {
            if value == "none" {
                true
            } else if let Ok(FuncIRI(id)) = FuncIRI::from_str(value)
                && identifier(id)
            {
                refs.push((id, true));
                true
            } else {
                false
            }
        }
        "color" | "stop-color" => value == "currentColor" || value.parse::<Color>().is_ok(),
        "opacity" | "fill-opacity" | "stroke-opacity" | "stop-opacity" | "stroke-width"
        | "stroke-dashoffset" | "stroke-miterlimit" => value.parse::<Length>().is_ok(),
        "stroke-dasharray" => {
            value == "none" || svgtypes::LengthListParser::from(value).all(|v| v.is_ok())
        }
        "fill-rule" | "clip-rule" => matches!(value, "nonzero" | "evenodd"),
        "stroke-linecap" => matches!(value, "butt" | "round" | "square"),
        "stroke-linejoin" => matches!(value, "round" | "bevel" | "miter"),
        "vector-effect" => matches!(value, "none" | "non-scaling-stroke"),
        "enable-background" => {
            value == "new"
                || value.strip_prefix("new ").is_some_and(|bounds| {
                    NumberListParser::from(bounds)
                        .collect::<Result<Vec<_>, _>>()
                        .is_ok_and(|v| v.len() == 4)
                })
        }
        _ => false,
    }
}
