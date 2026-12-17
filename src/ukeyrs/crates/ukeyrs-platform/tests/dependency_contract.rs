//! グラフィック依存を持たないプラットフォーム契約の依存関係テストです。
//! Kiểm thử hợp đồng phụ thuộc không kéo phụ thuộc đồ họa cho ukeyrs-platform.

use std::path::PathBuf;

#[test]
fn platform_crate_does_not_depend_on_gpui_or_ui() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let manifest = std::fs::read_to_string(manifest_dir.join("Cargo.toml")).expect("manifest");
    let dependencies = manifest
        .split("[dependencies]")
        .nth(1)
        .unwrap_or("")
        .split("\n[")
        .next()
        .unwrap_or("");
    for forbidden in ["gpui", "gpui-kit", "gpui-kit-assets", "ukeyrs-ui"] {
        assert!(
            !dependencies.contains(forbidden),
            "ukeyrs-platform must stay headless; found {forbidden:?} in:\n{dependencies}"
        );
    }
    assert!(dependencies.contains("ukeyrs-config"));
}

#[test]
fn ffi_bridge_crate_does_not_depend_on_ui_or_gpui() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let ffi_manifest = manifest_dir
        .parent()
        .expect("crates dir")
        .join("unikey-ffi/Cargo.toml");
    let manifest = std::fs::read_to_string(ffi_manifest).expect("ffi manifest");
    for forbidden in ["gpui", "ukeyrs-ui"] {
        assert!(
            !manifest.contains(forbidden),
            "unikey-ffi bridge must not depend on {forbidden:?}"
        );
    }
    assert!(manifest.contains("ukeyrs-platform"));
}
