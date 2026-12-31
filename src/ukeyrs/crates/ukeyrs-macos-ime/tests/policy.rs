//! 禁止 API と UI 依存の境界を検査します。
//! Kiểm tra API bị cấm và ranh giới phụ thuộc UI.

use std::fs;
use std::path::Path;

const FORBIDDEN_TOKENS: &[&str] = &[
    "CGEventTap",
    "CGEventPost",
    "CGEventCreateKeyboardEvent",
    "NSPasteboard",
    "IsSecureEventInputEnabled",
    "NSInputMonitoringUsageDescription",
    "NSAccessibilityUsageDescription",
];

fn collect_files(root: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(root).expect("read dir") {
        let entry = entry.expect("dir entry");
        let path = entry.path();
        if path.is_dir() {
            collect_files(&path, out);
        } else if path.is_file() {
            out.push(path);
        }
    }
}

#[test]
fn imk_bridge_does_not_use_forbidden_input_apis_or_ui_crates() {
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files = Vec::new();
    for dir in ["src", "native", "resources"] {
        let path = manifest_dir.join(dir);
        if path.exists() {
            collect_files(&path, &mut files);
        }
    }
    files.push(manifest_dir.join("build.rs"));
    files.push(manifest_dir.join("Cargo.toml"));
    for file in files {
        let content = fs::read_to_string(&file).unwrap_or_default();
        for token in FORBIDDEN_TOKENS {
            assert!(
                !content.contains(token),
                "forbidden token {token:?} found in {}",
                file.display()
            );
        }
    }
    let manifest = fs::read_to_string(manifest_dir.join("Cargo.toml")).unwrap();
    let dependencies = manifest
        .split("[dependencies]")
        .nth(1)
        .unwrap_or("")
        .split("\n[")
        .next()
        .unwrap_or("");
    for forbidden in ["gpui", "ukeyrs-ui"] {
        assert!(
            !dependencies.contains(forbidden),
            "ukeyrs-macos-ime must stay headless; found {forbidden:?}"
        );
    }
    assert!(dependencies.contains("ukeyrs-config"));
    assert!(dependencies.contains("ukeyrs-platform"));
    assert!(dependencies.contains("unikey-ffi"));
}
