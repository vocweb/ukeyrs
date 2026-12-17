//! Trang Cài đặt › Phím tắt, popover ghi tổ hợp và hộp thoại xung đột.
//! 設定 › ショートカット、記録ポップオーバー、衝突ダイアログ。

use std::rc::Rc;

use gpui_kit::component::label::Label;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    ClickEvent, Context, FontWeight, InteractiveElement as _, IntoElement, KeyDownEvent,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, px, rgba,
};
use ukeyrs_config::{KeyCombo, Modifiers};

use super::dialogs::{self, RestoreKind};
use crate::app::{self, AppWindow, state};
use crate::assets::design_icon;
use crate::components::{
    SettingField, SettingGroup, SettingItem, UiButton, UiKbd, UiSize, UiSwitch,
};
use crate::{i18n, tokens};

fn kbd_tokens(items: &[String]) -> impl IntoElement {
    div().flex().items_center().gap(tokens::SPACE_4).children(
        items
            .iter()
            .map(|token| UiKbd::label(SharedString::from(token.clone()))),
    )
}

fn modifier_tokens(mods: Modifiers) -> Vec<String> {
    let mut out = Vec::new();
    if mods.ctrl {
        out.push("⌃".to_string());
    }
    if mods.alt {
        out.push("⌥".to_string());
    }
    if mods.shift {
        out.push("⇧".to_string());
    }
    if mods.meta {
        out.push("⌘".to_string());
    }
    out
}

fn open_recorder(view: &mut AppWindow, window: &mut Window, cx: &mut Context<AppWindow>) {
    view.recorder_open = true;
    view.recorder_unverified = false;
    view.pending_shortcut = None;
    view.recorder_focus.focus(window, cx);
    cx.notify();
}

fn close_recorder(view: &mut AppWindow, cx: &mut Context<AppWindow>) {
    view.recorder_open = false;
    view.recorder_unverified = false;
    view.pending_shortcut = None;
    cx.notify();
}

/// Xử lý phím khi popover ghi tổ hợp đang mở.
/// 記録ポップオーバー表示中のキー入力処理。
pub fn handle_recorder_key(
    view: &mut AppWindow,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut Context<AppWindow>,
) {
    let keystroke = &event.keystroke;
    let key = keystroke.key.as_str();
    if key.eq_ignore_ascii_case("escape") {
        close_recorder(view, cx);
        return;
    }
    if matches!(
        key,
        "control"
            | "ctrl"
            | "alt"
            | "option"
            | "shift"
            | "platform"
            | "cmd"
            | "command"
            | "super"
            | "win"
            | "function"
            | "fn"
    ) {
        return;
    }
    let modifiers = Modifiers {
        ctrl: keystroke.modifiers.control,
        alt: keystroke.modifiers.alt,
        shift: keystroke.modifiers.shift,
        meta: keystroke.modifiers.platform,
    };
    if modifiers.count() == 0 {
        return;
    }
    let key = key.to_ascii_lowercase();
    let Ok(combo) = KeyCombo::new(modifiers, &key) else {
        return;
    };
    view.pending_shortcut = Some(combo.clone());
    let platform = state(cx).platform.clone();
    match platform.check_shortcut(&combo) {
        ukeyrs_platform::ShortcutCheck::Available => {
            let _ = app::apply_shortcut_combo(cx, combo);
            view.recorder_open = false;
            view.recorder_unverified = false;
            view.pending_shortcut = None;
            cx.notify();
        }
        ukeyrs_platform::ShortcutCheck::Conflict(_) => {
            view.recorder_open = false;
            view.conflict_dialog_open = true;
            view.conflict_combo = Some(combo);
            cx.notify();
            let entity = cx.entity();
            dialogs::open_conflict_dialog(entity, window, cx);
        }
        ukeyrs_platform::ShortcutCheck::Unverified => {
            view.recorder_unverified = true;
            cx.notify();
        }
    }
}

/// Vẽ popover ghi tổ hợp ở lớp phủ trên cùng của cửa sổ Cài đặt.
/// 設定ウィンドウ最前面に記録ポップオーバーを描画する。
pub fn recorder_overlay(view: &AppWindow, cx: &mut Context<AppWindow>) -> impl IntoElement {
    let config_combo = state(cx).config.shortcut.combo.clone();
    let combo_for_display = view.pending_shortcut.as_ref().unwrap_or(&config_combo);
    let modifiers = modifier_tokens(combo_for_display.modifiers());
    let key_slot = view
        .pending_shortcut
        .as_ref()
        .map(|combo| combo.key().to_string());
    let title = i18n::translate("dialogs.record_shortcut.title");
    let body = i18n::translate("dialogs.record_shortcut.body");
    let turn_off = i18n::translate("dialogs.record_shortcut.turn_off");
    let cancel = i18n::translate("common.cancel");
    let unverified = view.recorder_unverified;

    let mut capture = div()
        .h(px(44.))
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .gap(px(6.))
        .rounded(px(8.))
        .bg(rgba(0x0A84FF14))
        .border(px(1.5))
        .border_dashed()
        .border_color(tokens::LINK)
        .child(kbd_tokens(&modifiers));
    if let Some(key) = key_slot {
        capture = capture.child(UiKbd::label(key));
    } else {
        capture = capture.child(
            div()
                .size(px(22.))
                .rounded(px(5.))
                .border_1()
                .border_dashed()
                .border_color(tokens::INPUT_BORDER),
        );
    }

    let entity = cx.entity();
    let disable_entity = entity.clone();
    let cancel_entity = entity.clone();
    let panel = div()
        .id("shortcut-recorder-panel")
        .test_support()
        .occlude()
        .w(px(300.))
        .min_h(px(178.))
        .flex()
        .flex_col()
        .gap(px(10.))
        .p(px(14.))
        .rounded(tokens::RADIUS_GROUP)
        .bg(tokens::DIALOG_SURFACE_SOLID)
        .border_1()
        .border_color(tokens::DIALOG_BORDER)
        .child(
            Label::new(title)
                .text_size(tokens::FONT_SIZE_BODY)
                .line_height(px(16.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(tokens::FOREGROUND),
        )
        .child(capture)
        .child(
            div().w(px(276.)).child(
                Label::new(body)
                    .text_size(tokens::FONT_SIZE_SMALL)
                    .line_height(px(16.))
                    .text_color(tokens::MUTED),
            ),
        )
        .when(unverified, |this| {
            this.child(
                Label::new(i18n::translate("dialogs.shortcut_unverified.message"))
                    .text_size(tokens::FONT_SIZE_SMALL)
                    .line_height(px(16.))
                    .text_color(tokens::DANGER_FG),
            )
        })
        .child(
            div()
                .w_full()
                .flex()
                .items_center()
                .justify_between()
                .child(dialogs::small_button(
                    "shortcut-recorder-disable",
                    turn_off,
                    24.,
                    tokens::DANGER_FG,
                    move |_, window, cx| {
                        let _ = app::set_shortcut_enabled(cx, false);
                        disable_entity.update(cx, |this, cx| {
                            close_recorder(this, cx);
                        });
                        let _ = window;
                    },
                ))
                .child(dialogs::small_button(
                    "shortcut-recorder-cancel",
                    cancel,
                    24.,
                    tokens::FOREGROUND,
                    move |_, _window, cx| {
                        cancel_entity.update(cx, |this, cx| {
                            close_recorder(this, cx);
                        });
                    },
                )),
        );
    div()
        .absolute()
        .inset_0()
        .child(
            div()
                .id("shortcut-recorder-backdrop")
                .absolute()
                .inset_0()
                .on_click(cx.listener(|this, _: &ClickEvent, _window, cx| {
                    close_recorder(this, cx);
                })),
        )
        .child(div().absolute().top(px(92.)).right(px(24.)).child(panel))
}

fn shortcut_card_section(
    title: String,
    config_enabled: bool,
    combo: &KeyCombo,
    cx: &mut Context<AppWindow>,
) -> impl IntoElement {
    let enable_item = SettingItem::new(
        "shortcuts-enable",
        i18n::translate("settings.shortcuts.enable"),
        SettingField::Switch(
            UiSwitch::new("shortcuts-enable-switch")
                .checked(config_enabled)
                .accessibility_label(i18n::translate("settings.shortcuts.enable"))
                .on_change(|checked, _, cx| {
                    let value = *checked;
                    let current = state(cx).config.shortcut.enabled;
                    if current != value {
                        let _ = app::set_shortcut_enabled(cx, value);
                    }
                }),
        ),
    );
    let tokens_list = crate::routes::shortcut_tokens(combo);
    let entity = cx.entity();
    let combo_item = SettingItem::new(
        "shortcuts-combination",
        i18n::translate("settings.shortcuts.combination.label"),
        SettingField::Custom(Rc::new(move |_, _| {
            div()
                .flex()
                .items_center()
                .gap(tokens::SPACE_8)
                .child(kbd_tokens(&tokens_list))
                .child({
                    let entity = entity.clone();
                    UiButton::secondary("shortcuts-record-button")
                        .size(UiSize::Medium)
                        .label(i18n::translate("settings.shortcuts.record"))
                        .on_click(move |_, window, cx| {
                            entity.update(cx, |this, cx| {
                                open_recorder(this, window, cx);
                            });
                        })
                })
                .into_any_element()
        })),
    )
    .description(i18n::translate(
        "settings.shortcuts.combination.description",
    ));

    let conflict_title = i18n::translate("settings.shortcuts.conflict.title");
    let conflict_body = i18n::translate("settings.shortcuts.conflict.body");
    let alert = div()
        .flex()
        .items_start()
        .gap(px(10.))
        .p(px(10.))
        .px(px(12.))
        .rounded(px(8.))
        .bg(tokens::INFO_SOFT_BG)
        .border_1()
        .border_color(tokens::INFO_SOFT_BORDER)
        .child(
            div().mt(px(1.)).flex_shrink_0().child(
                design_icon("info")
                    .unwrap_or_default()
                    .size(px(14.))
                    .text_color(tokens::LINK),
            ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(
                    Label::new(conflict_title)
                        .text_size(tokens::FONT_SIZE_BODY)
                        .line_height(px(16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tokens::FOREGROUND),
                )
                .child(
                    Label::new(conflict_body)
                        .text_size(tokens::FONT_SIZE_SMALL)
                        .line_height(px(16.))
                        .text_color(tokens::SUBTLE_TEXT),
                ),
        );

    let card = div()
        .w_full()
        .flex()
        .flex_col()
        .rounded(tokens::RADIUS_GROUP)
        .bg(tokens::GROUP_BOX_BG)
        .border_1()
        .border_color(tokens::BORDER)
        .child(div().px(px(14.)).py(px(10.)).child(enable_item))
        .child(
            div()
                .border_t_1()
                .border_color(tokens::BORDER)
                .px(px(14.))
                .py(px(10.))
                .child(combo_item),
        )
        .child(
            div()
                .border_t_1()
                .border_color(tokens::BORDER)
                .px(px(12.))
                .py(px(10.))
                .child(alert),
        );

    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_8)
        .child(
            div()
                .flex()
                .items_center()
                .gap(tokens::SPACE_8)
                .px(px(2.))
                .child(
                    Label::new(title)
                        .text_size(tokens::FONT_SIZE_BODY)
                        .line_height(px(16.))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(tokens::FOREGROUND),
                ),
        )
        .child(card)
}

/// Render trang Phím tắt.
/// ショートカットページを描画する。
pub fn render(
    view: &mut AppWindow,
    window: &mut Window,
    cx: &mut Context<AppWindow>,
) -> impl IntoElement {
    view.sync_selects(window, cx);
    let config = state(cx).config.clone();
    let ve_section = shortcut_card_section(
        i18n::translate("settings.shortcuts.ve_mode"),
        config.shortcut.enabled,
        &config.shortcut.combo,
        cx,
    );

    let source_section: gpui_kit::AnyElement = if cfg!(target_os = "macos") {
        let previous = SettingItem::new(
            "shortcuts-previous-source",
            i18n::translate("settings.shortcuts.previous_source"),
            SettingField::Custom(Rc::new(|_, _| {
                kbd_tokens(&["⌃".to_string(), "Space".to_string()]).into_any_element()
            })),
        );
        let next = SettingItem::new(
            "shortcuts-next-source",
            i18n::translate("settings.shortcuts.next_source"),
            SettingField::Custom(Rc::new(|_, _| {
                kbd_tokens(&["⌃".to_string(), "⌥".to_string(), "Space".to_string()])
                    .into_any_element()
            })),
        );
        let open_settings = SettingItem::new(
            "shortcuts-open-keyboard",
            i18n::translate("settings.shortcuts.open_shortcuts"),
            SettingField::Custom(Rc::new(|_, _| {
                UiButton::secondary("shortcuts-open-keyboard-settings")
                    .size(UiSize::Medium)
                    .icon(design_icon("external-link").unwrap_or_default())
                    .label(i18n::translate("actions.open_keyboard_settings"))
                    .on_click(|_, _, cx| {
                        let host = state(cx).platform.clone();
                        let _ = host.open_keyboard_settings();
                    })
                    .into_any_element()
            })),
        );
        SettingGroup::new("shortcuts-source-group")
            .title(i18n::translate("settings.shortcuts.macos_switching.label"))
            .item(previous)
            .item(next)
            .item(open_settings)
            .footnote(i18n::translate("settings.shortcuts.macos_switching.note"))
            .into_any_element()
    } else {
        let info = SettingItem::new(
            "shortcuts-source-framework",
            i18n::translate("onboarding.other.switch_modes.source_switch.title"),
            SettingField::Custom(Rc::new(|_, _| {
                UiButton::secondary("shortcuts-open-keyboard-settings")
                    .size(UiSize::Medium)
                    .icon(design_icon("external-link").unwrap_or_default())
                    .label(i18n::translate("actions.open_keyboard_settings_other"))
                    .on_click(|_, _, cx| {
                        let host = state(cx).platform.clone();
                        let _ = host.open_keyboard_settings();
                    })
                    .into_any_element()
            })),
        )
        .description(i18n::translate(
            "onboarding.other.switch_modes.source_switch.description",
        ));
        SettingGroup::new("shortcuts-source-group")
            .title(i18n::translate(
                "onboarding.other.switch_modes.source_switch.title",
            ))
            .item(info)
            .into_any_element()
    };

    let terminal = SettingGroup::new("shortcuts-terminal-group")
        .title(i18n::translate("settings.shortcuts.terminal.label"))
        .item(
            SettingItem::new(
                "shortcuts-terminal",
                i18n::translate("settings.shortcuts.terminal.title"),
                SettingField::Custom(Rc::new(|_, _| div().into_any_element())),
            )
            .description(i18n::translate("settings.shortcuts.terminal.description"))
            .leading_icon("terminal", rgba(0x3A3A3CFF)),
        );

    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_20)
        .child(ve_section)
        .child(source_section)
        .child(terminal)
}

/// Mở xác nhận khôi phục mặc định phím tắt.
/// ショートカットの既定値復元確認を開く。
pub fn open_restore_dialog(view: &mut AppWindow, window: &mut Window, cx: &mut Context<AppWindow>) {
    view.restore_dialog_open = true;
    let entity = cx.entity();
    dialogs::open_restore_dialog(RestoreKind::Shortcuts, entity, window, cx);
    cx.notify();
}
