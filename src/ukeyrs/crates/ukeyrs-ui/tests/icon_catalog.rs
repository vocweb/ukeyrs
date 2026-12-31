//! Embedded reference assets checks.

use gpui_kit::{AssetSource, SharedString};
use ukeyrs_ui::assets::ReferenceAssets;

#[test]
fn reference_icons_load() {
    let paths = [
        "icons/languages.svg",
        "icons/arrow-left-right.svg",
        "icons/package.svg",
        "icons/puzzle.svg",
        "icons/refresh-cw.svg",
        "icons/trash.svg",
    ];
    for path in paths {
        let bytes = ReferenceAssets.load(path).expect("asset load ok");
        assert!(bytes.is_some(), "missing icon asset {path}");
        assert!(!bytes.unwrap().is_empty(), "empty icon asset {path}");
    }
    let listed: Vec<SharedString> = ReferenceAssets.list("icons").expect("asset list ok");
    assert!(!listed.is_empty(), "icon list is empty");
}
