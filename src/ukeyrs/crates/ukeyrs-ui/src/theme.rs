//! Áp dụng token Foundations vào theme GPUI Kit chỉ ở chế độ tối.
//! Foundations トークンを GPUI Kit のダークテーマへ適用する。

use std::borrow::Cow;

use gpui_kit::component::{Theme, ThemeMode, ThemeRegistry};
use gpui_kit::{App, Hsla, Rgba};

use crate::{assets, tokens};

/// Tên theme được đăng ký trong `ThemeRegistry`.
/// `ThemeRegistry` に登録するテーマ名。
pub const THEME_NAME: &str = "UKeyRs Dark";

/// Nội dung theme JSON dùng dotted key theo schema GPUI Kit.
/// GPUI Kit スキーマのドット区切りキーを使うテーマ JSON。
pub const THEME_JSON: &str = include_str!("../assets/themes/ukeyrs-dark.json");

/// Đăng ký font Inter đã bundle để Windows/Linux không cần mạng.
/// 同梱 Inter を登録し、Windows/Linux でネットワーク不要にする。
pub fn install_fonts(cx: &mut App) -> Result<(), String> {
    cx.text_system()
        .add_fonts(vec![Cow::Borrowed(assets::INTER_FONT)])
        .map_err(|error| error.to_string())
}

/// Dựng theme và áp dụng lên GPUI Kit, luôn ở dark mode và không gradient.
/// GPUI Kit にテーマを適用する。常にダークモードでグラデーションなし。
pub fn install(cx: &mut App) {
    install_fonts(cx).expect("font Inter đã bundle phải nạp được");
    let config = {
        let registry = ThemeRegistry::global_mut(cx);
        registry
            .load_themes_from_str(THEME_JSON)
            .expect("theme JSON UKeyRs phải hợp lệ");
        registry
            .themes()
            .get(THEME_NAME)
            .cloned()
            .expect("theme JSON phải chứa UKeyRs Dark")
    };
    Theme::update(cx, |theme| {
        theme.apply_config(&config);
        theme.mode = ThemeMode::Dark;
        theme.font_family = tokens::ui_font_family().into();
        theme.font_size = tokens::FONT_SIZE_BODY;
        theme.mono_font_family = tokens::mono_font_family().into();
        theme.mono_font_size = tokens::FONT_SIZE_BODY;
        theme.radius = tokens::RADIUS_CONTROL;
        theme.radius_lg = tokens::RADIUS_GROUP;
        theme.window_radius = tokens::RADIUS_WINDOW;
        theme.shadow = false;
        theme.focus_ring = true;
    });
}

/// Chuyển token màu sang `Hsla` để đối chiếu với GPUI.
/// GPUI との照合用に色トークンを `Hsla` へ変換する。
pub fn hsla(color: Rgba) -> Hsla {
    color.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::TestAppContext;
    use gpui_kit::component::{Colorize as _, Theme, ThemeMode, ThemeSet};
    use gpui_kit::px;
    use sha2::{Digest as _, Sha256};

    fn hex(value: &str) -> Hsla {
        gpui_kit::component::try_parse_color(value).expect("màu test hợp lệ")
    }

    #[gpui_kit::test]
    fn dark_theme_applies_foundations_tokens_without_gradients(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            install(cx);
            let theme = Theme::global(cx);
            assert_eq!(theme.mode, ThemeMode::Dark);
            assert_eq!(theme.font_size, tokens::FONT_SIZE_BODY);
            assert_eq!(theme.font_family.as_ref(), tokens::ui_font_family());
            assert_eq!(theme.mono_font_size, tokens::FONT_SIZE_BODY);
            assert_eq!(theme.radius, px(6.));
            assert_eq!(theme.radius_lg, px(10.));
            assert_eq!(theme.window_radius, px(12.));
            assert!(!theme.shadow);
            assert!(theme.focus_ring);

            let expected = [
                ("background", theme.background, "#1E1E20"),
                ("title_bar.background", theme.title_bar, "#232326"),
                ("sidebar.background", theme.sidebar, "#252528"),
                ("group_box.background", theme.group_box, "#2A2A2D"),
                ("border", theme.border, "#38383B"),
                ("input.border", theme.input, "#4A4A4E"),
                ("foreground", theme.foreground, "#F2F2F7"),
                ("muted.foreground", theme.muted_foreground, "#A1A1A6"),
                ("primary.background", theme.primary, "#0B6BD8"),
                ("link", theme.link, "#4DA3FF"),
                ("success.background", theme.success, "#30D158"),
                ("success.foreground", theme.success_foreground, "#30D158"),
                ("warning.foreground", theme.warning_foreground, "#FF9F0A"),
                ("danger.foreground", theme.danger_foreground, "#FF7B73"),
                ("danger.background", theme.danger, "#D70015"),
                ("tab_bar.background", theme.tab_bar, "#2C2C2E"),
                ("tab.active.background", theme.tab_active, "#5A5A5E"),
                ("switch.background", theme.switch, "#48484A"),
                ("ring", theme.ring, "#005FCC"),
            ];
            for (name, actual, value) in expected {
                assert_eq!(actual.to_hex().to_uppercase(), value, "{name}");
                assert_eq!(actual, hex(value), "{name} parsed via schema");
            }
            let debug = format!("{:?}", theme.tokens);
            assert!(!debug.to_lowercase().contains("gradient"));
            assert!(!THEME_JSON.to_lowercase().contains("gradient"));
        });
    }

    #[test]
    fn every_theme_json_color_key_is_recognized_by_the_schema() {
        let raw: serde_json::Value =
            serde_json::from_str(THEME_JSON).expect("theme JSON phải là JSON hợp lệ");
        let parsed_set: ThemeSet =
            serde_json::from_str(THEME_JSON).expect("theme JSON phải khớp schema GPUI Kit");
        assert_eq!(parsed_set.themes.len(), 1);
        assert_eq!(parsed_set.themes[0].name.as_ref(), THEME_NAME);
        assert_eq!(parsed_set.themes[0].mode, ThemeMode::Dark);

        let parsed = serde_json::to_value(&parsed_set).expect("serialize theme");
        let declared = raw["themes"][0]["colors"]
            .as_object()
            .expect("colors object");
        let known = parsed["themes"][0]["colors"]
            .as_object()
            .expect("parsed colors object");
        for key in declared.keys() {
            assert!(
                known.contains_key(key),
                "khóa theme chưa được schema hiểu: {key}"
            );
        }
        assert!(declared.contains_key("button.primary.background"));
        assert!(declared.contains_key("sidebar.background"));
        assert!(declared.contains_key("tab.active.background"));
    }

    #[test]
    fn bundled_inter_font_matches_the_pinned_digest_and_license() {
        let digest = Sha256::digest(assets::INTER_FONT);
        let actual = format!("{digest:x}");
        assert_eq!(actual, assets::INTER_FONT_SHA256);
        assert!(
            assets::INTER_FONT.starts_with(&[0x00, 0x01, 0x00, 0x00])
                || assets::INTER_FONT.starts_with(b"OTTO")
                || assets::INTER_FONT.starts_with(b"true")
        );
        let license = std::str::from_utf8(assets::INTER_LICENSE).expect("license UTF-8");
        assert!(license.contains("SIL OPEN FONT LICENSE Version 1.1"));
    }

    #[gpui_kit::test]
    fn installing_bundled_font_succeeds(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            assert_eq!(install_fonts(cx), Ok(()));
        });
    }
}
