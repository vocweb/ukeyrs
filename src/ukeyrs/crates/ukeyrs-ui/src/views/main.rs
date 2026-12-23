//! Màn hình Bảng điều khiển chính theo thiết kế oracle.
//! オラクルデザイン準拠のメインコントロールパネル画面。

use std::rc::Rc;

use gpui_kit::component::label::Label;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    SharedString, StatefulInteractiveElement as _, Styled as _, Window, div, px, size,
};
use ukeyrs_platform::SourceStatus;

use crate::app::{AppWindow, open_settings, state, update_config};
use crate::assets::design_icon;
use crate::components::{
    AppShell, SettingField, SettingGroup, SettingItem, UiButton, UiKbd, UiSelect, UiSize, UiSwitch,
    UiToggleGroup,
};
use crate::i18n;
use crate::routes::{self, SettingsSection};
use crate::tokens;
use crate::windows::{self, WindowKind};

fn kbd_row(tokens_list: &[String]) -> impl IntoElement {
    div().flex().items_center().gap(tokens::SPACE_4).children(
        tokens_list
            .iter()
            .map(|token| UiKbd::label(SharedString::from(token.clone()))),
    )
}

fn brand_tile(size: f32, font_size: f32) -> impl IntoElement {
    div()
        .size(px(size))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(10.))
        .bg(tokens::PRIMARY)
        .border_1()
        .border_color(tokens::BRAND_TILE_BORDER)
        .flex_shrink_0()
        .child(
            Label::new("Ư")
                .text_size(px(font_size))
                .font_weight(gpui_kit::FontWeight::BOLD)
                .text_color(tokens::PRIMARY_FOREGROUND),
        )
}

fn select_field(
    id: &'static str,
    state: Entity<crate::components::UiSelectState>,
    label: SharedString,
) -> SettingField {
    let state = state.clone();
    let label = label.clone();
    SettingField::Custom(Rc::new(move |_window, _cx| -> AnyElement {
        div()
            .w(px(if cfg!(windows) { 208. } else { 170. }))
            .flex_shrink_0()
            .child(
                UiSelect::new(id, state.clone())
                    .size(UiSize::Small)
                    .accessibility_label(label.clone()),
            )
            .into_any_element()
    }))
}

/// Render Bảng điều khiển.
/// コントロールパネルを描画する。
pub fn render(
    view: &mut AppWindow,
    window: &mut Window,
    cx: &mut Context<AppWindow>,
) -> impl IntoElement {
    view.sync_selects(window, cx);
    let app_state = state(cx);
    let config = app_state.config.clone();
    let source_status = app_state.platform.source_status();
    let active = source_status == SourceStatus::Active;

    // Oracle: Main rộng 460; cao 450 khi nguồn hoạt động, 536 khi có cảnh báo.
    // オラクル: Main 幅 460。ソース有効時は高さ 450、警告時は 536。
    let desired_height = if active {
        450.
    } else if i18n::current(cx) == crate::i18n::Locale::En {
        520.
    } else {
        536.
    };
    let desired = size(px(460.), px(desired_height));
    if window.viewport_size() != desired {
        window.resize(desired);
    }

    let status_text = if active {
        i18n::translate("main.active.title")
    } else {
        i18n::translate("main.inactive.title")
    };
    let status_dot_color = if active {
        tokens::SUCCESS
    } else {
        tokens::WARNING
    };

    let header = div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_12)
        .child(brand_tile(44., 22.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(tokens::SPACE_4)
                .child(
                    Label::new(i18n::translate("app.name"))
                        .text_size(tokens::FONT_SIZE_TITLE)
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(tokens::FOREGROUND),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(
                            div()
                                .size(px(8.))
                                .rounded_full()
                                .bg(status_dot_color)
                                .flex_shrink_0(),
                        )
                        .child(
                            Label::new(status_text)
                                .text_size(tokens::FONT_SIZE_SMALL)
                                .text_color(tokens::MUTED),
                        ),
                ),
        );

    let warning = (!active).then(|| {
        div()
            .flex()
            .items_start()
            .gap(px(10.))
            .px(px(12.))
            .py(px(10.))
            .rounded(px(8.))
            .bg(tokens::WARNING_SOFT_BG)
            .border_1()
            .border_color(tokens::WARNING_SOFT_BORDER)
            .child(
                div()
                    .flex()
                    .items_center()
                    .mt(px(1.))
                    .flex_shrink_0()
                    .child(
                        design_icon("info")
                            .unwrap_or_default()
                            .size(px(16.))
                            .text_color(tokens::WARNING_ICON),
                    ),
            )
            .child(
                div().flex_1().min_w_0().child(
                    Label::new(i18n::translate("main.inactive.description"))
                        .text_size(tokens::FONT_SIZE_SMALL)
                        .line_height(px(16.))
                        .text_color(tokens::SUBTLE_TEXT),
                ),
            )
            .child(
                UiButton::secondary("main-guide-button")
                    .size(UiSize::Small)
                    .label(i18n::translate("main.guide"))
                    .on_click(|_, _, cx| {
                        windows::open_window(WindowKind::Onboarding, cx);
                    }),
            )
    });

    let mode_label = i18n::translate("mode.label");
    let mode_row = div()
        .flex()
        .items_center()
        .justify_between()
        .child(
            Label::new(mode_label)
                .text_size(tokens::FONT_SIZE_SMALL)
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(tokens::MUTED),
        )
        .child(div().flex().items_center().gap(tokens::SPACE_8).when(
            config.shortcut.enabled,
            |this| {
                this.child(
                    Label::new(i18n::translate("main.switch_key"))
                        .text_size(tokens::FONT_SIZE_SMALL)
                        .text_color(tokens::MUTED),
                )
                .child(kbd_row(&routes::shortcut_tokens(&config.shortcut.combo)))
            },
        ));

    let mode_selected = if config.mode.is_vietnamese() { 0 } else { 1 };
    let mode_toggle = UiToggleGroup::new(
        "main-mode-toggle",
        vec![
            SharedString::from(i18n::translate("mode.vietnamese")),
            SharedString::from(i18n::translate("mode.direct")),
        ],
    )
    .selected(mode_selected)
    .accessibility_label(i18n::translate("mode.label"))
    .height(tokens::CONTROL_HEIGHT_XL)
    .fill(true)
    .badges([SharedString::from("V"), SharedString::from("E")])
    .on_change(|index, _, cx| {
        let mode = if index == 0 {
            ukeyrs_config::InputMode::Vietnamese
        } else {
            ukeyrs_config::InputMode::Direct
        };
        let _ = update_config(cx, |config| {
            config.mode = mode;
        });
    });

    let mode_section = div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child(mode_row)
        .child(mode_toggle);

    let method_title = i18n::translate("input_menu.input_method");
    let charset_title = i18n::translate("input_menu.encoding");
    let tone_title = i18n::translate("tone_placement.label");
    let flexible_title = i18n::translate("main.flexible_mark_order");

    let settings_rows = [
        SettingItem::new(
            "main-row-method",
            method_title.clone(),
            select_field(
                "main-method-select",
                view.method_state
                    .clone()
                    .expect("method state for dashboard"),
                SharedString::from(method_title),
            ),
        ),
        SettingItem::new(
            "main-row-charset",
            charset_title.clone(),
            select_field(
                "main-charset-select",
                view.charset_state
                    .clone()
                    .expect("charset state for dashboard"),
                SharedString::from(charset_title),
            ),
        ),
        SettingItem::new(
            "main-row-tone",
            tone_title.clone(),
            select_field(
                "main-tone-select",
                view.tone_state.clone().expect("tone state for dashboard"),
                SharedString::from(tone_title),
            ),
        ),
        SettingItem::new(
            "main-row-flexible",
            flexible_title.clone(),
            SettingField::Switch(
                UiSwitch::new("main-flexible-switch")
                    .checked(config.flexible_marks)
                    .accessibility_label(flexible_title.clone())
                    .on_change(|checked, _, cx| {
                        let _ = update_config(cx, |config| {
                            config.flexible_marks = *checked;
                        });
                    }),
            ),
        ),
    ];
    let settings_group = SettingGroup::new("main-settings-group").items(settings_rows);

    let language_selected = if config.ui_language == ukeyrs_config::Language::Vi {
        0
    } else {
        1
    };
    let language_label = i18n::translate("main.interface_language");
    let footer = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(tokens::SPACE_12)
        .child(
            div()
                .id("main-language-row")
                .flex()
                .items_center()
                .gap(tokens::SPACE_8)
                .aria_label(language_label.clone())
                .child(
                    div()
                        .flex()
                        .text_color(tokens::MUTED)
                        .child(design_icon("languages").unwrap_or_default().size(px(16.))),
                )
                .child(
                    UiToggleGroup::new(
                        "main-language-toggle",
                        vec![SharedString::from("VI"), SharedString::from("EN")],
                    )
                    .selected(language_selected)
                    .accessibility_label(language_label)
                    .height(px(22.))
                    .on_change(|index, _, cx| {
                        let language = if index == 0 {
                            ukeyrs_config::Language::Vi
                        } else {
                            ukeyrs_config::Language::En
                        };
                        let _ = update_config(cx, |config| {
                            config.ui_language = language;
                        });
                    }),
                ),
        )
        .child(
            div().flex().gap(tokens::SPACE_8).child(
                UiButton::primary("main-settings-button")
                    .label(i18n::translate("main.settings"))
                    .on_click(|_, _, cx| {
                        open_settings(cx, SettingsSection::General);
                    }),
            ),
        );

    let body = div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .p(tokens::SPACE_20)
        .child(header)
        .when_some(warning, |this, warning| this.child(warning))
        .child(mode_section)
        .child(settings_group)
        .child(footer);

    let shell = AppShell::new("main-shell");
    #[cfg(not(windows))]
    let shell = shell.title(i18n::translate("main.title"));
    shell.content(body)
}
