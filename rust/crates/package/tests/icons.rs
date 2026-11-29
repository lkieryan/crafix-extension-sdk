use crafyx_extension_package::{
    PackageInventory, PackageLimits, read_package_icon, validate_icon_svg,
};
use std::fs;

const STATIC: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" xml:space="preserve" style="enable-background:new 0 0 24 24"><defs><linearGradient id="brand"><stop offset="0" stop-color="#0084ff"/><stop offset="1" stop-color="#fff"/></linearGradient></defs><g><path style="fill:url(#brand);stroke:currentColor" d="M0 0L12 12Z"/></g></svg>"##;
const MANIFEST: &str =
    "schema_version=3\nid='logo.test'\nname='Logo'\nversion='1.0.0'\nicon='art/brand.svg'\n";

#[test]
fn author_supplies_one_static_file_and_it_is_returned_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("art")).unwrap();
    fs::write(dir.path().join("extension.toml"), MANIFEST).unwrap();
    assert!(PackageInventory::read(dir.path(), PackageLimits::default()).is_err());
    fs::write(dir.path().join("art/brand.svg"), STATIC).unwrap();
    let package = PackageInventory::read(dir.path(), PackageLimits::default()).unwrap();
    let declared = package.normalized.package.icon.unwrap();
    assert_eq!(read_package_icon(dir.path(), &declared).unwrap(), STATIC);
    assert!(read_package_icon(dir.path(), "../art/brand.svg").is_err());
    fs::write(dir.path().join("art/brand.svg"), b"not an SVG").unwrap();
    assert!(PackageInventory::read(dir.path(), Default::default()).is_err());
}

#[test]
fn only_static_graphics_and_local_paint_servers_are_accepted() {
    let wrap = |body: &str| {
        format!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">{body}</svg>"#)
    };
    for body in [
        r#"<path fill="url(https://example.invalid/paint)"/>"#,
        r#"<path style="background-image:url(art.svg)"/>"#,
        r#"<image href="art.svg"/>"#,
        r#"<path xml:base="https://example.invalid/"/>"#,
        r#"<style/>"#,
        r#"<script/>"#,
        r#"<path onload="x"/>"#,
        r#"<animate attributeName="fill"/>"#,
        r##"<use href="#part"/>"##,
        r#"<path style="fill:url(#absent)"/>"#,
        r#"<foreignObject/>"#,
        r#"<?xml-stylesheet href="style.css"?>"#,
    ] {
        assert!(validate_icon_svg(wrap(body).as_bytes()).is_err(), "{body}");
    }
    assert!(validate_icon_svg(format!("<!DOCTYPE svg>{}", wrap("")).as_bytes()).is_err());
    assert!(validate_icon_svg(&vec![b' '; 64 * 1024 + 1]).is_err());
    assert!(validate_icon_svg(wrap(&"<circle/>".repeat(2200)).as_bytes()).is_err());
    assert!(
        validate_icon_svg(wrap(&format!("{}{}", "<g>".repeat(40), "</g>".repeat(40))).as_bytes())
            .is_err()
    );
    assert!(
        validate_icon_svg(br#"<svg xmlns="http://www.w3.org/2000/svg" width="50000"/>"#).is_err()
    );
}

#[test]
fn intrinsic_dimensions_remain_bounded_when_a_renderer_infers_them() {
    for size in [
        r#"viewBox="0 0 50000 50000""#,
        r#"viewBox="0 0 1 512" width="1024""#,
        r#"width="512" height="50000""#,
        r#"width="100%" height="100%""#,
        "",
    ] {
        let image =
            format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {size}><circle r="1"/></svg>"#);
        assert!(validate_icon_svg(image.as_bytes()).is_err(), "{size}");
    }
    for size in [
        r#"viewBox="0 0 512 512""#,
        r#"viewBox="0 0 512 512" width="100%" height="100%""#,
        r#"width="12px" height="12px""#,
    ] {
        let image =
            format!(r#"<svg xmlns="http://www.w3.org/2000/svg" {size}><circle r="1"/></svg>"#);
        assert!(validate_icon_svg(image.as_bytes()).is_ok(), "{size}");
    }
}

#[cfg(unix)]
#[test]
fn linked_icon_files_and_ancestor_directories_are_not_package_assets() {
    use std::os::unix::fs::symlink;
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join("original")).unwrap();
    fs::write(dir.path().join("original/logo.svg"), STATIC).unwrap();
    symlink("original", dir.path().join("linked")).unwrap();
    symlink("original/logo.svg", dir.path().join("logo.svg")).unwrap();
    for icon in ["linked/logo.svg", "logo.svg"] {
        assert!(read_package_icon(dir.path(), icon).is_err());
    }
}
