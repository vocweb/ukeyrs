//! Trang Cài đặt › Quyền riêng tư.
//! 設定 › プライバシーページ。

use std::rc::Rc;

use gpui_kit::{
    Context, IntoElement, ParentElement as _, SharedString, Styled as _, Window, div, rgba,
};

use crate::app::{AppWindow, state};
use crate::assets::design_icon;
use crate::components::{SettingField, SettingGroup, SettingItem, UiButton, UiKbd, UiSize};
use crate::{i18n, tokens};

fn empty_field() -> SettingField {
    SettingField::Custom(Rc::new(|_, _| div().into_any_element()))
}

fn kbd_pair(items: &[String]) -> impl IntoElement {
    div().flex().items_center().gap(tokens::SPACE_4).children(
        items
            .iter()
            .map(|token| UiKbd::label(SharedString::from(token.clone()))),
    )
}

fn privacy_row(
    id: &'static str,
    icon: &'static str,
    tile_bg: gpui_kit::Rgba,
    title_key: &'static str,
    description_key: &'static str,
) -> SettingItem {
    SettingItem::new(id, i18n::translate(title_key), empty_field())
        .description(i18n::translate(description_key))
        .leading_icon(icon, tile_bg)
}

/// Render trang Quyền riêng tư.
/// プライバシーページを描画する。
pub fn render(
    _view: &mut AppWindow,
    _window: &mut Window,
    cx: &mut Context<AppWindow>,
) -> impl IntoElement {
    let green = tokens::SIDEBAR_ICON_PRIVACY;
    let gray = rgba(0x3A3A3CFF);
    let amber = rgba(0x8A5A00FF);

    let commitments = SettingGroup::new("settings-privacy-commitments")
        .title(i18n::translate("settings.privacy.commitments"))
        .item(privacy_row(
            "privacy-offline",
            "wifi-off",
            green,
            "settings.privacy.offline.title",
            "settings.privacy.offline.description",
        ))
        .item(privacy_row(
            "privacy-logging",
            "eye-off",
            green,
            "settings.privacy.no_logging.title",
            "settings.privacy.no_logging.description",
        ))
        .item(privacy_row(
            "privacy-clipboard",
            "clipboard",
            green,
            "settings.privacy.no_clipboard.title",
            "settings.privacy.no_clipboard.description",
        ))
        .item(privacy_row(
            "privacy-permissions",
            "lock",
            green,
            "settings.privacy.no_permissions.title",
            "settings.privacy.no_permissions.description",
        ));

    let terminal_kbd = SettingItem::new(
        "privacy-terminal",
        i18n::translate("settings.privacy.terminal_warning.title"),
        SettingField::Custom(Rc::new(|_, _| {
            let modifier = if cfg!(windows) { "Win" } else { "⌃" };
            kbd_pair(&[modifier.to_string(), "Space".to_string()]).into_any_element()
        })),
    )
    .description(i18n::translate("settings.privacy.terminal_warning.body"))
    .leading_icon("triangle-alert", amber);

    let sensitive = SettingGroup::new("settings-privacy-sensitive")
        .title(i18n::translate("settings.privacy.sensitive_fields"))
        .item(privacy_row(
            "privacy-password-fields",
            "lock",
            gray,
            "settings.privacy.password_fields.title",
            "settings.privacy.password_fields.description",
        ))
        .item(privacy_row(
            "privacy-secure-input",
            "shield-check",
            gray,
            "settings.privacy.secure_input.title",
            "settings.privacy.secure_input.description",
        ))
        .item(terminal_kbd);

    let config_path = state(cx).paths.config_file();
    let path_text = config_path.to_string_lossy().to_string();
    let reveal_item = SettingItem::new(
        "privacy-config-row",
        i18n::translate("settings.privacy.configuration.title"),
        SettingField::Custom(Rc::new(move |_, _| {
            let path_for_click = config_path.clone();
            let label = i18n::translate("settings.privacy.reveal_data");
            let accessible = format!("{label} ({path_text})");
            UiButton::secondary("privacy-reveal-config-button")
                .size(UiSize::Medium)
                .icon(design_icon("folder-open").unwrap_or_default())
                .label(label)
                .accessibility_label(accessible)
                .tooltip(path_text.clone())
                .on_click(move |_, _, cx| {
                    let host = state(cx).platform.clone();
                    let _ = host.reveal_config_file(&path_for_click);
                })
                .into_any_element()
        })),
    )
    .description(i18n::translate(
        "settings.privacy.configuration.description",
    ));
    let stored = SettingGroup::new("settings-privacy-stored")
        .title(i18n::translate("settings.privacy.stored_data"))
        .item(reveal_item);

    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_20)
        .child(commitments)
        .child(sensitive)
        .child(stored)
}
