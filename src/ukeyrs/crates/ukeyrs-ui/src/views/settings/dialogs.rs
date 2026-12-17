//! Hộp thoại xác nhận khôi phục và xung đột phím tắt theo thiết kế Dialogs.
//! Dialogs デザインに沿った復元確認とショートカット衝突のダイアログ。

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::dialog::AlertDialog;
use gpui_kit::component::label::Label;
use gpui_kit::{
    App, ClickEvent, Entity, FontWeight, InteractiveElement as _, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div,
    px, rgba,
};

use crate::app::{self, AppWindow};
use crate::assets::design_icon;
use crate::components::UiButton;
use crate::tokens;

/// Loại hộp thoại khôi phục mặc định.
/// 既定値復元ダイアログの種類。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestoreKind {
    /// Khôi phục trang Kiểu gõ.
    /// 入力方式ページの復元。
    Typing,
    /// Khôi phục phím tắt V/E.
    /// V/E ショートカットの復元。
    Shortcuts,
}

fn logo_with_badge(badge_bg: gpui_kit::Rgba, icon_name: &'static str) -> impl IntoElement {
    div()
        .relative()
        .size(px(56.))
        .child(
            div()
                .size(px(56.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(12.))
                .bg(tokens::PRIMARY)
                .border_1()
                .border_color(tokens::BRAND_TILE_BORDER)
                .child(
                    Label::new("Ư")
                        .text_size(px(28.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(tokens::PRIMARY_FOREGROUND),
                ),
        )
        .child(
            div()
                .absolute()
                .right(px(-6.))
                .bottom(px(-6.))
                .size(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .bg(badge_bg)
                .child(
                    design_icon(icon_name)
                        .unwrap_or_default()
                        .size(px(14.))
                        .text_color(tokens::PRIMARY_FOREGROUND),
                ),
        )
}

fn dialog_panel(
    panel_id: &'static str,
    badge_bg: gpui_kit::Rgba,
    badge_icon: &'static str,
    title: String,
    body: String,
) -> impl IntoElement + ParentElement {
    div()
        .id(panel_id)
        .test_support()
        .w_full()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(10.))
        .pt(px(20.))
        .pb(px(16.))
        .px(px(16.))
        .child(logo_with_badge(badge_bg, badge_icon))
        .child(
            div().mt(px(4.)).child(
                Label::new(title)
                    .text_size(tokens::FONT_SIZE_BODY)
                    .line_height(px(17.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(tokens::FOREGROUND),
            ),
        )
        .child(
            div().w_full().text_center().child(
                Label::new(body)
                    .text_size(tokens::FONT_SIZE_SMALL)
                    .line_height(px(16.))
                    .text_color(tokens::SUBTLE_TEXT),
            ),
        )
}

/// Mở hộp thoại xác nhận khôi phục mặc định (mặc định Enter = hủy an toàn).
/// 既定値復元確認ダイアログを開く（Enter の既定は安全なキャンセル）。
pub fn open_restore_dialog(
    kind: RestoreKind,
    entity: Entity<AppWindow>,
    window: &mut Window,
    cx: &mut App,
) {
    let (title_key, body_key) = match kind {
        RestoreKind::Typing => (
            "dialogs.restore_defaults.title",
            "dialogs.restore_defaults.body",
        ),
        RestoreKind::Shortcuts => (
            "dialogs.restore_shortcuts.title",
            "dialogs.restore_shortcuts.body",
        ),
    };
    let title = crate::i18n::translate(title_key);
    let body = crate::i18n::translate(body_key);
    let confirm_label = crate::i18n::translate("dialogs.restore_defaults.confirm");
    let cancel_label = crate::i18n::translate("common.cancel");
    let entity_ok = entity.clone();
    let entity_cancel_dialog = entity.clone();
    let entity_confirm = entity.clone();
    let entity_cancel_button = entity.clone();
    window.open_alert_dialog(cx, move |alert: AlertDialog, _window, _cx| {
        let confirm_entity = entity_confirm.clone();
        let cancel_entity = entity_cancel_button.clone();
        let ok_entity = entity_ok.clone();
        let cancel_dialog_entity = entity_cancel_dialog.clone();
        let panel_title = title.clone();
        let panel_body = body.clone();
        let confirm_text = confirm_label.clone();
        let cancel_text = cancel_label.clone();
        alert
            .width(px(280.))
            .p(px(0.))
            .gap(px(0.))
            .bg(tokens::DIALOG_SURFACE_SOLID)
            .border_1()
            .border_color(tokens::DIALOG_BORDER)
            .rounded(tokens::RADIUS_GROUP)
            .footer(div())
            .content(move |content, _window, _cx| {
                let panel = dialog_panel(
                    match kind {
                        RestoreKind::Typing => "restore-typing-dialog",
                        RestoreKind::Shortcuts => "restore-shortcuts-dialog",
                    },
                    rgba(0x636366FF),
                    "rotate-ccw",
                    panel_title.clone(),
                    panel_body.clone(),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(tokens::SPACE_8)
                        .mt(px(6.))
                        .child(
                            UiButton::danger("restore-confirm-button")
                                .label(confirm_text.clone())
                                .h(px(28.))
                                .w_full()
                                .on_click({
                                    let confirm_entity = confirm_entity.clone();
                                    move |_, window, cx| {
                                        let _ = match kind {
                                            RestoreKind::Typing => app::restore_typing_defaults(cx),
                                            RestoreKind::Shortcuts => {
                                                app::restore_shortcut_defaults(cx)
                                            }
                                        };
                                        confirm_entity.update(cx, |view, cx| {
                                            view.restore_dialog_open = false;
                                            cx.notify();
                                        });
                                        window.close_dialog(cx);
                                    }
                                }),
                        )
                        .child(
                            UiButton::secondary("restore-cancel-button")
                                .label(cancel_text.clone())
                                .h(px(28.))
                                .w_full()
                                .on_click({
                                    let cancel_entity = cancel_entity.clone();
                                    move |_, window, cx| {
                                        cancel_entity.update(cx, |view, cx| {
                                            view.restore_dialog_open = false;
                                            cx.notify();
                                        });
                                        window.close_dialog(cx);
                                    }
                                }),
                        ),
                );
                content.child(panel)
            })
            .on_ok(move |_, window, cx| {
                ok_entity.update(cx, |view, cx| {
                    view.restore_dialog_open = false;
                    cx.notify();
                });
                window.close_dialog(cx);
                true
            })
            .on_cancel(move |_, window, cx| {
                cancel_dialog_entity.update(cx, |view, cx| {
                    view.restore_dialog_open = false;
                    cx.notify();
                });
                window.close_dialog(cx);
                true
            })
    });
    let _ = cx;
}

/// Mở hộp thoại xung đột phím tắt; xác nhận quay lại trình ghi tổ hợp.
/// ショートカット衝突ダイアログを開き、確認で記録ポップオーバーへ戻る。
pub fn open_conflict_dialog(entity: Entity<AppWindow>, window: &mut Window, cx: &mut App) {
    let title = crate::i18n::translate("dialogs.shortcut_conflict.title");
    let body = crate::i18n::translate("dialogs.shortcut_conflict.body");
    let choose_label = crate::i18n::translate("dialogs.shortcut_conflict.choose_another");
    let cancel_label = crate::i18n::translate("common.cancel");
    let entity_cancel_dialog = entity.clone();
    let entity_ok = entity.clone();
    let entity_choose = entity.clone();
    let entity_cancel_button = entity.clone();
    window.open_alert_dialog(cx, move |alert: AlertDialog, _window, _cx| {
        let choose_entity = entity_choose.clone();
        let cancel_entity = entity_cancel_button.clone();
        let ok_entity = entity_ok.clone();
        let cancel_dialog_entity = entity_cancel_dialog.clone();
        let panel_title = title.clone();
        let panel_body = body.clone();
        let choose_text = choose_label.clone();
        let cancel_text = cancel_label.clone();
        alert
            .width(px(280.))
            .p(px(0.))
            .gap(px(0.))
            .bg(tokens::DIALOG_SURFACE_SOLID)
            .border_1()
            .border_color(tokens::DIALOG_BORDER)
            .rounded(tokens::RADIUS_GROUP)
            .footer(div())
            .content(move |content, _window, _cx| {
                let panel = dialog_panel(
                    "shortcut-conflict-dialog",
                    rgba(0xC77700FF),
                    "triangle-alert",
                    panel_title.clone(),
                    panel_body.clone(),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(tokens::SPACE_8)
                        .mt(px(6.))
                        .child(
                            UiButton::primary("conflict-choose-button")
                                .label(choose_text.clone())
                                .h(px(28.))
                                .w_full()
                                .on_click({
                                    let choose_entity = choose_entity.clone();
                                    move |_, window, cx| {
                                        reopen_recorder(choose_entity.clone(), window, cx);
                                        window.close_dialog(cx);
                                    }
                                }),
                        )
                        .child(
                            UiButton::secondary("conflict-cancel-button")
                                .label(cancel_text.clone())
                                .h(px(28.))
                                .w_full()
                                .on_click({
                                    let cancel_entity = cancel_entity.clone();
                                    move |_, window, cx| {
                                        close_conflict(cancel_entity.clone(), cx);
                                        window.close_dialog(cx);
                                    }
                                }),
                        ),
                );
                content.child(panel)
            })
            .on_ok(move |_, window, cx| {
                reopen_recorder(ok_entity.clone(), window, cx);
                window.close_dialog(cx);
                true
            })
            .on_cancel(move |_, window, cx| {
                close_conflict(cancel_dialog_entity.clone(), cx);
                window.close_dialog(cx);
                true
            })
    });
    let _ = cx;
}

fn reopen_recorder(entity: Entity<AppWindow>, window: &mut Window, cx: &mut App) {
    entity.update(cx, |view, cx| {
        view.conflict_dialog_open = false;
        view.conflict_combo = None;
        view.recorder_open = true;
        view.recorder_unverified = false;
        view.pending_shortcut = None;
        view.recorder_focus.focus(window, cx);
        cx.notify();
    });
}

fn close_conflict(entity: Entity<AppWindow>, cx: &mut App) {
    entity.update(cx, |view, cx| {
        view.conflict_dialog_open = false;
        view.conflict_combo = None;
        view.recorder_open = false;
        view.pending_shortcut = None;
        view.recorder_unverified = false;
        cx.notify();
    });
}

/// Nút nhỏ trong popover ghi tổ hợp.
/// ショートカット記録ポップオーバー内の小ボタン。
pub fn small_button(
    id: &'static str,
    label: String,
    height: f32,
    text_color: gpui_kit::Rgba,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let label_for_aria = SharedString::from(label.clone());
    div()
        .id(id)
        .test_support()
        .role(gpui_kit::Role::Button)
        .aria_label(label_for_aria)
        .h(px(height))
        .px(px(12.))
        .flex()
        .items_center()
        .justify_center()
        .rounded(tokens::RADIUS_CONTROL)
        .bg(tokens::SECONDARY_BG)
        .border_1()
        .border_color(tokens::SUBTLE_BORDER)
        .text_size(tokens::FONT_SIZE_BODY)
        .font_weight(FontWeight::MEDIUM)
        .text_color(text_color)
        .child(
            Label::new(label)
                .text_size(tokens::FONT_SIZE_BODY)
                .text_color(text_color),
        )
        .on_click(on_click)
}
