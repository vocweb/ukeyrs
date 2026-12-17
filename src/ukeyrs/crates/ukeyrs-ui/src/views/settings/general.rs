//! Trang Cài đặt › Chung.
//! 設定 › 一般ページ。

use gpui_kit::{
    Context, IntoElement, ParentElement as _, SharedString, Styled as _, Window, div, px,
};
use ukeyrs_config::InputMode;
use ukeyrs_platform::SourceStatus;

use crate::app::{AppWindow, state, update_config};
use crate::assets::design_icon;
use crate::components::{
    SettingField, SettingGroup, SettingItem, TagTone, UiButton, UiSelect, UiSize, UiTag,
    UiToggleGroup,
};
use crate::routes;
use crate::windows::WindowKind;
use crate::{i18n, tokens, windows};

/// Render trang Chung.
/// 一般ページを描画する。
pub fn render(
    view: &mut AppWindow,
    window: &mut Window,
    cx: &mut Context<AppWindow>,
) -> impl IntoElement {
    view.sync_selects(window, cx);
    let app_state = state(cx);
    let config = app_state.config.clone();
    let source_status = app_state.platform.source_status();

    let language_title = i18n::translate("settings.general.interface_language.label");
    let language_item = SettingItem::new(
        "settings-general-language",
        language_title.clone(),
        SettingField::Select(Box::new(
            UiSelect::new(
                "settings-general-language-select",
                view.language_state
                    .clone()
                    .expect("language state for settings"),
            )
            .size(UiSize::Small)
            .accessibility_label(language_title),
        )),
    )
    .description(i18n::translate(
        "settings.general.interface_language.description",
    ));
    let theme_item = SettingItem::new(
        "settings-general-theme",
        i18n::translate("settings.general.theme.label"),
        SettingField::Custom(std::rc::Rc::new(|_, _| {
            UiTag::new(
                i18n::translate("settings.general.theme.value"),
                TagTone::Neutral,
            )
            .into_any_element()
        })),
    )
    .description(i18n::translate("settings.general.theme.description"));
    let appearance = SettingGroup::new("settings-general-appearance")
        .title(i18n::translate("settings.general.appearance"))
        .item(language_item)
        .item(theme_item);

    let (status_key, status_tone) = match source_status {
        SourceStatus::Active => ("common.active", TagTone::Success),
        SourceStatus::Inactive => ("settings.general.source_inactive", TagTone::Neutral),
        SourceStatus::Unavailable => ("settings.general.source_unavailable", TagTone::Warning),
        SourceStatus::Unverified => ("settings.general.source_unverified", TagTone::Warning),
    };
    let source_item = SettingItem::new(
        "settings-general-input-source",
        i18n::translate("settings.general.input_source.label"),
        SettingField::Custom(std::rc::Rc::new(move |_, _| {
            UiTag::new(i18n::translate(status_key), status_tone).into_any_element()
        })),
    )
    .description(i18n::translate("settings.general.input_source.description"));

    let mode_selected = if config.mode.is_vietnamese() { 0 } else { 1 };
    let mode_item = SettingItem::new(
        "settings-general-typing-mode",
        i18n::translate("settings.general.typing_mode.label"),
        SettingField::Custom(std::rc::Rc::new({
            let mode_label = i18n::translate("mode.label");
            move |_, _| {
                let toggle = UiToggleGroup::new(
                    "settings-general-mode-toggle",
                    vec![
                        SharedString::from(i18n::translate("mode.vietnamese")),
                        SharedString::from(i18n::translate("mode.direct")),
                    ],
                )
                .selected(mode_selected)
                .accessibility_label(mode_label.clone())
                .height(px(20.))
                .badges([SharedString::from("V"), SharedString::from("E")])
                .plain_badges(true)
                .on_change(|index, _, cx| {
                    let mode = if index == 0 {
                        InputMode::Vietnamese
                    } else {
                        InputMode::Direct
                    };
                    let _ = update_config(cx, |config| {
                        config.mode = mode;
                    });
                });
                toggle.into_any_element()
            }
        })),
    )
    .description(i18n::translate("settings.general.typing_mode.description"));
    let status_group = SettingGroup::new("settings-general-status")
        .title(i18n::translate("settings.general.status"))
        .item(source_item)
        .item(mode_item);

    let is_macos = cfg!(target_os = "macos");
    let source_group_title = if is_macos {
        i18n::translate("settings.general.macos_sources")
    } else {
        i18n::translate("onboarding.other.switch_modes.source_switch.title")
    };
    let (switch_title_key, switch_desc_key, open_keyboard_key) = if is_macos {
        (
            "settings.general.switch_source.label",
            "settings.general.switch_source.description",
            "actions.open_keyboard_settings",
        )
    } else {
        (
            "onboarding.other.switch_modes.source_switch.title",
            "onboarding.other.switch_modes.source_switch.description",
            "actions.open_keyboard_settings_other",
        )
    };
    let switch_item = SettingItem::new(
        "settings-general-switch-source",
        i18n::translate(switch_title_key),
        SettingField::Custom(std::rc::Rc::new(move |_, _| {
            let label = i18n::translate(open_keyboard_key);
            UiButton::secondary("settings-open-keyboard-settings")
                .size(UiSize::Medium)
                .icon(design_icon("external-link").unwrap_or_default())
                .label(label)
                .on_click(|_, _, cx| {
                    let host = state(cx).platform.clone();
                    let _ = host.open_keyboard_settings();
                })
                .into_any_element()
        })),
    )
    .description(i18n::translate(switch_desc_key));
    let guide_item = SettingItem::new(
        "settings-general-guide",
        i18n::translate("settings.general.guide.label"),
        SettingField::Custom(std::rc::Rc::new(|_, _| {
            UiButton::secondary("settings-open-guide")
                .size(UiSize::Medium)
                .label(i18n::translate("settings.general.guide.show"))
                .on_click(|_, _, cx| {
                    windows::open_window(WindowKind::Onboarding, cx);
                })
                .into_any_element()
        })),
    )
    .description(i18n::translate("settings.general.guide.description"));
    let os_group = SettingGroup::new("settings-general-os-sources")
        .title(source_group_title)
        .item(switch_item)
        .item(guide_item);

    _ = routes::current_menu_platform();
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_20)
        .child(appearance)
        .child(status_group)
        .child(os_group)
}
