//! 共有メニューモデルとロケールカタログのラベル一致テストです。
//! Kiểm thử khớp nhãn giữa mô hình menu dùng chung và catalog locale.

extern crate gpui_kit as gpui;

use std::collections::BTreeSet;

use gpui_kit::TestAppContext;
use ukeyrs_config::{AppConfig, InputMode, Language, TypingMethod};
use ukeyrs_platform::menu::{
    MenuAction, MenuCheckState, MenuEntryAction, MenuNode, MenuPlatform, MenuSpec, label_text,
};
use ukeyrs_ui::i18n::{self, Locale};

fn collect_label_keys(spec: &MenuSpec) -> BTreeSet<&'static str> {
    let mut keys = BTreeSet::new();
    fn collect_entry(entry: &ukeyrs_platform::menu::MenuEntry, keys: &mut BTreeSet<&'static str>) {
        keys.insert(entry.label_key);
        for child in &entry.submenu {
            collect_entry(child, keys);
        }
    }
    for node in &spec.nodes {
        match node {
            MenuNode::SectionHeader { label_key, .. } => {
                keys.insert(*label_key);
            }
            MenuNode::Item(entry) => collect_entry(entry, &mut keys),
            MenuNode::Separator => {}
        }
    }
    keys
}

#[gpui_kit::test]
fn platform_menu_labels_match_ui_locale_catalog(cx: &mut TestAppContext) {
    cx.update(ukeyrs_ui::init);
    let mut keys = BTreeSet::new();
    for language in [Language::Vi, Language::En] {
        let config = AppConfig {
            ui_language: language,
            ..AppConfig::default()
        };
        for platform in [
            MenuPlatform::MacOs,
            MenuPlatform::Windows,
            MenuPlatform::Linux,
        ] {
            let spec = MenuSpec::from_config(&config, platform);
            for key in collect_label_keys(&spec) {
                if key == "input_menu.ukeyrs_typing_mode" {
                    let locale = match language {
                        Language::Vi => Locale::Vi,
                        Language::En => Locale::En,
                    };
                    assert_eq!(
                        label_text(language, key),
                        format!(
                            "{} · {}",
                            i18n::translate_for(locale, "app.name"),
                            i18n::translate_for(locale, "input_menu.typing_mode")
                        )
                    );
                } else {
                    keys.insert(key);
                }
            }
        }
    }
    for key in keys {
        for language in [Language::Vi, Language::En] {
            let locale = match language {
                Language::Vi => Locale::Vi,
                Language::En => Locale::En,
            };
            let platform_text = label_text(language, key);
            let catalog_text = i18n::translate_for(locale, key);
            assert_eq!(
                platform_text, catalog_text,
                "menu label mismatch for key {key:?} ({language:?})"
            );
            assert_ne!(
                platform_text, key,
                "menu key {key:?} must resolve to a real label"
            );
        }
    }
    let _ = cx;
}

#[test]
fn menu_entries_keep_stable_action_ids_and_check_states() {
    let config = AppConfig {
        mode: InputMode::Direct,
        typing_method: TypingMethod::Vni,
        ..AppConfig::default()
    };
    let spec = MenuSpec::from_config(&config, MenuPlatform::Windows);
    let v = spec.find_entry(MenuAction::ModeVietnamese.id()).unwrap();
    let e = spec.find_entry(MenuAction::ModeDirect.id()).unwrap();
    assert_eq!(v.check, MenuCheckState::Unchecked);
    assert_eq!(e.check, MenuCheckState::Checked);
    assert_eq!(
        v.action,
        MenuEntryAction::Action(MenuAction::ModeVietnamese)
    );
    let method_submenu = spec.find_entry(MenuAction::MethodTelex.id()).unwrap();
    assert_eq!(method_submenu.submenu.len(), 2);
    assert_eq!(method_submenu.submenu[0].check, MenuCheckState::Unchecked);
    assert_eq!(method_submenu.submenu[1].check, MenuCheckState::Checked);
    assert_eq!(
        method_submenu.submenu[1].action,
        MenuEntryAction::Action(MenuAction::MethodVni)
    );
    let encoding = spec
        .find_entry(MenuAction::EncodingUnicodeNfc.id())
        .unwrap();
    assert_eq!(encoding.submenu.len(), 1);
    assert_eq!(encoding.submenu[0].check, MenuCheckState::Checked);
    assert_eq!(MenuAction::OpenControlPanel.id(), 6);
    assert_eq!(MenuAction::OpenSettings.id(), 7);
    assert_eq!(MenuAction::OpenAbout.id(), 8);
}

#[test]
fn menu_parity_for_non_macos_omits_macos_only_entries() {
    let config = AppConfig::default();
    let macos = MenuSpec::from_config(&config, MenuPlatform::MacOs);
    let linux = MenuSpec::from_config(&config, MenuPlatform::Linux);
    assert_eq!(macos.nodes.len(), 19);
    assert_eq!(linux.nodes.len(), 10);
    let macos_actions: Vec<u32> = macos
        .nodes
        .iter()
        .filter_map(|node| match node {
            MenuNode::Item(entry) => Some(entry.action.id()),
            _ => None,
        })
        .collect();
    assert!(macos_actions.contains(&1001));
    assert!(macos_actions.contains(&1005));
    let linux_actions: Vec<u32> = linux
        .nodes
        .iter()
        .filter_map(|node| match node {
            MenuNode::Item(entry) => Some(entry.action.id()),
            _ => None,
        })
        .collect();
    assert!(!linux_actions.iter().any(|id| *id >= 1000));
    assert!(linux_actions.contains(&1));
    assert!(linux_actions.contains(&8));
}
