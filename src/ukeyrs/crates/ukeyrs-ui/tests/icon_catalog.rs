//! Kiểm tra danh mục 41 icon Lucide, tài sản thương hiệu và nạp asset.
//! 41 Lucide アイコン、ブランドアセット、アセット読み込みを検証する。

extern crate gpui_kit as gpui;

use std::collections::BTreeSet;

use gpui_kit::AssetSource;
use ukeyrs_ui::assets::{APP_ASSETS_COUNT, AppAssets, DESIGN_ICONS, INTER_FONT, icon_asset_path};

const _: () = assert!(APP_ASSETS_COUNT >= 41 + 12);

const EXPECTED: [&str; 41] = [
    "arrow-left-right",
    "binary",
    "book-open",
    "check",
    "chevron-left",
    "chevron-right",
    "chevrons-up-down",
    "circle",
    "circle-check",
    "clipboard",
    "code",
    "command",
    "copy",
    "cpu",
    "download",
    "external-link",
    "eye-off",
    "file-text",
    "folder-open",
    "info",
    "keyboard",
    "languages",
    "lock",
    "minus",
    "mouse-pointer-click",
    "pencil",
    "plus",
    "rotate-ccw",
    "scale",
    "search",
    "settings-2",
    "shield-check",
    "spell-check",
    "square-plus",
    "terminal",
    "trash-2",
    "triangle-alert",
    "upload",
    "wifi-off",
    "x",
    "zap",
];

#[test]
fn catalog_covers_exactly_all_41_design_icons() {
    assert_eq!(DESIGN_ICONS.len(), 41);
    let actual: BTreeSet<&str> = DESIGN_ICONS.iter().map(|icon| icon.name).collect();
    let expected: BTreeSet<&str> = EXPECTED.into_iter().collect();
    assert_eq!(actual, expected);
    let with_variant = DESIGN_ICONS
        .iter()
        .filter(|icon| icon.variant.is_some())
        .count();
    assert_eq!(with_variant, 40, "chỉ trash-2 thiếu variant trong catalog");
    let trash = DESIGN_ICONS
        .iter()
        .find(|icon| icon.name == "trash-2")
        .expect("có trash-2");
    assert!(trash.variant.is_none());
    for icon in DESIGN_ICONS {
        assert_eq!(icon.path(), icon_asset_path(icon.name));
        if let Some(variant) = icon.variant {
            assert_eq!(variant.path().as_ref(), icon.path());
        }
    }
}

#[test]
fn every_design_icon_and_brand_asset_loads_from_app_assets() {
    let assets = AppAssets;
    for name in EXPECTED {
        let path = icon_asset_path(name);
        let bytes = assets
            .load(&path)
            .expect("load icon không lỗi")
            .unwrap_or_else(|| panic!("thiếu icon {path}"));
        let text = std::str::from_utf8(&bytes).expect("SVG phải là UTF-8");
        assert!(text.contains("<svg"), "{path}");
        assert!(text.contains("stroke-width=\"1.8\""), "{path}");
        assert!(
            text.is_ascii(),
            "{path} không được chứa emoji/ký tự ngoài ASCII"
        );
        assert!(text.contains("stroke=\"currentColor\""), "{path}");
    }

    for path in [
        "brand/logo.svg",
        "brand/app-icon.svg",
        "brand/logo@2x.png",
        "brand/app-icon-16.png",
        "brand/app-icon-32.png",
        "brand/app-icon-64.png",
        "brand/app-icon-128.png",
        "brand/app-icon-256.png",
        "brand/app-icon-512.png",
        "brand/app-icon-1024.png",
        "fonts/Inter-Variable.ttf",
        "fonts/LICENSE-Inter.txt",
    ] {
        assert!(
            assets.load(path).expect("load asset").is_some(),
            "thiếu asset {path}"
        );
    }
    let logo = assets
        .load("brand/logo.svg")
        .expect("load logo")
        .expect("logo hiện diện");
    let logo = std::str::from_utf8(&logo).expect("logo UTF-8");
    assert!(
        logo.contains("<path d=\"M"),
        "logo phải là vector path, không phụ thuộc font OS"
    );
    assert!(!logo.contains("<text"), "logo không dùng glyph text");
    assert!(logo.contains("#0B6BD8"));
    assert!(logo.contains("#FFFFFF"));

    let font = assets
        .load("fonts/Inter-Variable.ttf")
        .expect("load font")
        .expect("font hiện diện");
    assert_eq!(font.as_ref(), INTER_FONT);
}

#[test]
fn list_composes_custom_icons_with_gpui_kit_default_fallback() {
    let assets = AppAssets;
    let icons: BTreeSet<String> = assets
        .list("icons/")
        .expect("list icons")
        .into_iter()
        .map(|item| item.to_string())
        .collect();
    for name in EXPECTED {
        assert!(icons.contains(&icon_asset_path(name)), "thiếu {name}");
    }
    assert!(
        icons.contains("icons/chevron-down.svg"),
        "phải fallback về icon mặc định GPUI Kit"
    );
    assert!(icons.len() > 80);
    let brand = assets.list("brand/").expect("list brand");
    assert_eq!(brand.len(), 10);
    let loaded_default = assets
        .load("icons/chevron-down.svg")
        .expect("load icon mặc định")
        .expect("icon mặc định hiện diện");
    assert!(
        std::str::from_utf8(&loaded_default)
            .unwrap()
            .contains("<svg")
    );
    let arrow_prefix: Vec<String> = assets
        .list("icons/arrow")
        .expect("list prefix")
        .into_iter()
        .map(|item| item.to_string())
        .collect();
    assert!(arrow_prefix.contains(&"icons/arrow-left-right.svg".to_string()));
    assert!(arrow_prefix.len() >= 4);
}
