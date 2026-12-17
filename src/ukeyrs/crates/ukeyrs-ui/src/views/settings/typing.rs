//! Trang Cài đặt › Kiểu gõ.
//! 設定 › 入力方式ページ。

use std::rc::Rc;

use gpui_kit::component::label::Label;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    ClickEvent, Context, InteractiveElement as _, IntoElement, ParentElement as _, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
};
use ukeyrs_config::{ToneStyle, TypingMethod};

use super::dialogs::{self, RestoreKind};
use crate::app::{AppWindow, state, update_config};
use crate::components::{
    SettingField, SettingGroup, SettingItem, TagTone, UiSwitch, UiTag, UiToggleGroup,
};
use crate::{i18n, tokens};

fn method_option(
    id: &'static str,
    selected: bool,
    title: String,
    description: Option<String>,
    extension: bool,
    method: TypingMethod,
) -> impl IntoElement {
    let radio = if selected {
        div()
            .size(px(15.))
            .flex()
            .items_center()
            .justify_center()
            .rounded_full()
            .bg(tokens::PRIMARY)
            .flex_shrink_0()
            .child(
                div()
                    .size(px(6.))
                    .rounded_full()
                    .bg(tokens::PRIMARY_FOREGROUND),
            )
    } else {
        div()
            .size(px(15.))
            .rounded_full()
            .bg(tokens::INPUT_BG)
            .border_1()
            .border_color(tokens::INPUT_BORDER)
            .flex_shrink_0()
    };
    let mut header = div().flex().items_center().gap(tokens::SPACE_8).child(
        Label::new(title.clone())
            .text_size(tokens::FONT_SIZE_BODY)
            .line_height(px(16.))
            .text_color(tokens::FOREGROUND),
    );
    if extension {
        header = header.child(UiTag::new(
            i18n::translate("common.extension"),
            TagTone::Info,
        ));
    }
    let text = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(px(2.))
        .child(header)
        .when_some(description, |this, description| {
            this.child(
                Label::new(description)
                    .text_size(tokens::FONT_SIZE_SMALL)
                    .line_height(px(16.))
                    .text_color(tokens::MUTED),
            )
        });
    div()
        .id(id)
        .test_support()
        .role(gpui_kit::Role::Button)
        .aria_label(title)
        .w_full()
        .flex()
        .items_start()
        .gap(px(10.))
        .when(!extension, |this| {
            this.cursor_pointer()
                .on_click(move |_: &ClickEvent, _, cx| {
                    let current = state(cx).config.typing_method;
                    if current != method {
                        let _ = update_config(cx, |config| {
                            config.typing_method = method;
                        });
                    }
                })
        })
        .when(extension, |this| this.opacity(0.45))
        .child(radio)
        .child(text)
}

fn section(title: String, card: impl IntoElement, footnote: Option<String>) -> impl IntoElement {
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
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(tokens::FOREGROUND),
                ),
        )
        .child(card)
        .when_some(footnote, |this, footnote| {
            this.child(
                div().px(px(2.)).child(
                    Label::new(footnote)
                        .text_size(tokens::FONT_SIZE_SMALL)
                        .line_height(px(16.))
                        .text_color(tokens::MUTED),
                ),
            )
        })
}

/// Render trang Kiểu gõ.
/// 入力方式ページを描画する。
pub fn render(
    view: &mut AppWindow,
    window: &mut Window,
    cx: &mut Context<AppWindow>,
) -> impl IntoElement {
    view.sync_selects(window, cx);
    let config = state(cx).config.clone();

    let method_card = div()
        .w_full()
        .flex()
        .flex_col()
        .rounded(tokens::RADIUS_GROUP)
        .bg(tokens::GROUP_BOX_BG)
        .border_1()
        .border_color(tokens::BORDER)
        .child(
            div()
                .px(px(14.))
                .py(px(12.))
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(method_option(
                    "typing-method-telex",
                    config.typing_method == TypingMethod::Telex,
                    i18n::translate("input_method.telex"),
                    Some(i18n::translate("settings.typing.telex.description")),
                    false,
                    TypingMethod::Telex,
                ))
                .child(method_option(
                    "typing-method-vni",
                    config.typing_method == TypingMethod::Vni,
                    i18n::translate("input_method.vni"),
                    Some(i18n::translate("settings.typing.vni.description")),
                    false,
                    TypingMethod::Vni,
                ))
                .child(method_option(
                    "typing-method-simple-telex",
                    config.typing_method == TypingMethod::SimpleTelex,
                    i18n::translate("input_method.simple_telex"),
                    None,
                    true,
                    TypingMethod::SimpleTelex,
                ))
                .child(method_option(
                    "typing-method-viqr",
                    config.typing_method == TypingMethod::Viqr,
                    i18n::translate("input_method.viqr"),
                    None,
                    true,
                    TypingMethod::Viqr,
                )),
        );
    let method_section = section(
        i18n::translate("input_method.label"),
        method_card,
        Some(i18n::translate("settings.typing.input_method.description")),
    );

    let tone_selected = if config.tone_style == ToneStyle::Classic {
        0
    } else {
        1
    };
    let tone_item = SettingItem::new(
        "typing-tone-placement",
        i18n::translate("tone_placement.label"),
        SettingField::Custom(Rc::new(move |_, _| {
            UiToggleGroup::new(
                "typing-tone-toggle",
                vec![
                    SharedString::from(i18n::translate("settings.typing.tone_placement.classic")),
                    SharedString::from(i18n::translate("settings.typing.tone_placement.modern")),
                ],
            )
            .selected(tone_selected)
            .accessibility_label(i18n::translate("tone_placement.label"))
            .height(px(20.))
            .on_change(|index, _, cx| {
                let style = if index == 0 {
                    ToneStyle::Classic
                } else {
                    ToneStyle::Modern
                };
                let current = state(cx).config.tone_style;
                if current != style {
                    let _ = update_config(cx, |config| {
                        config.tone_style = style;
                    });
                }
            })
            .into_any_element()
        })),
    );
    let flexible_item = SettingItem::new(
        "typing-flexible-row",
        i18n::translate("settings.typing.flexible_marks.title"),
        SettingField::Switch(
            UiSwitch::new("typing-flexible-switch")
                .checked(config.flexible_marks)
                .accessibility_label(i18n::translate("settings.typing.flexible_marks.title"))
                .on_change(|checked, _, cx| {
                    let value = *checked;
                    let current = state(cx).config.flexible_marks;
                    if current != value {
                        let _ = update_config(cx, |config| {
                            config.flexible_marks = value;
                        });
                    }
                }),
        ),
    )
    .description(i18n::translate(
        "settings.typing.flexible_marks.description",
    ));
    let repeat_item = SettingItem::new(
        "typing-repeat-row",
        i18n::translate("settings.typing.repeat_mark.title"),
        SettingField::Switch(
            UiSwitch::new("typing-repeat-switch")
                .checked(config.repeat_key_removes_mark)
                .accessibility_label(i18n::translate("settings.typing.repeat_mark.title"))
                .on_change(|checked, _, cx| {
                    let value = *checked;
                    let current = state(cx).config.repeat_key_removes_mark;
                    if current != value {
                        let _ = update_config(cx, |config| {
                            config.repeat_key_removes_mark = value;
                        });
                    }
                }),
        ),
    )
    .description(i18n::translate("settings.typing.repeat_mark.description"));
    let marks_group = SettingGroup::new("typing-marks-group")
        .title(i18n::translate("settings.typing.tone_marks"))
        .item(tone_item)
        .item(flexible_item)
        .item(repeat_item);

    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_20)
        .child(method_section)
        .child(marks_group)
}

/// Mở xác nhận khôi phục mặc định trang Kiểu gõ.
/// 入力方式ページの既定値復元確認を開く。
pub fn open_restore_dialog(view: &mut AppWindow, window: &mut Window, cx: &mut Context<AppWindow>) {
    view.restore_dialog_open = true;
    let entity = cx.entity();
    dialogs::open_restore_dialog(RestoreKind::Typing, entity, window, cx);
    cx.notify();
}
