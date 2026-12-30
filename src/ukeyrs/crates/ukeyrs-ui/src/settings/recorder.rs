//! Popover ghi phím tắt V/E.
use super::{conflict, locked};
use crate::{
    OS,
    parts::*,
    prefs::{self, hotkey_text},
    toasts::{self, Toast},
    tr,
};
use gpui_kit::{
    component::{
        ActiveTheme, Sizable, StyledExt as _, button::Button, h_flex, popover::Popover, v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};

pub struct Recorder {
    open: bool,
    /// Phím đang giữ hoặc tổ hợp vừa nhấn.
    pressed: Vec<SharedString>,
    invalid: bool,
    focus: FocusHandle,
}
impl Recorder {
    pub fn new(screen: &str, cx: &mut Context<Self>) -> Self {
        let (open, pressed, invalid): (bool, &[&'static str], bool) = match screen {
            "settings-shortcuts-record" => (
                true,
                if OS == "macos" {
                    &["⌃", "⌥"]
                } else {
                    &["Ctrl", "Alt"]
                },
                false,
            ),
            "settings-shortcuts-record-invalid" => (true, &["V"], true),
            _ => (false, &[], false),
        };
        Self {
            open,
            pressed: pressed.iter().map(|k| (*k).into()).collect(),
            invalid,
            focus: cx.focus_handle(),
        }
    }
    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = true;
        self.pressed.clear();
        self.invalid = false;
        self.focus.focus(window, cx);
        cx.notify();
    }
    fn close(&mut self, cx: &mut Context<Self>) {
        self.open = false;
        cx.notify();
    }
    fn press(&mut self, stroke: &Keystroke, window: &mut Window, cx: &mut Context<Self>) {
        if stroke.key == "escape" {
            return self.close(cx);
        }
        let mut combo = modifier_labels(&stroke.modifiers);
        combo.push(key_label(&stroke.key));
        self.pressed = combo.clone();
        // Thiếu phím bổ trợ: báo lỗi ngay trong popover, không đóng.
        self.invalid = !enough(&stroke.modifiers);
        if self.invalid {
            return cx.notify();
        }
        self.close(cx);
        if combo == source_keys() || combo == next_keys() {
            // Giữ phím tắt cũ, hỏi người dùng chọn tổ hợp khác.
            let this = cx.entity();
            return window.defer(cx, move |window, cx| conflict(this, window, cx));
        }
        prefs::update(cx, |p| p.hotkey = combo);
        let text = hotkey_text(prefs::get(cx));
        toasts::show(Toast::HotkeySaved(&text), window, cx);
    }
}
fn enough(m: &Modifiers) -> bool {
    match OS {
        "macos" => m.control || m.alt || m.shift || m.platform,
        "windows" => m.control || m.alt,
        _ => m.control || m.alt || m.platform,
    }
}
fn modifier_labels(m: &Modifiers) -> Vec<SharedString> {
    let names: [&'static str; 4] = match OS {
        "macos" => ["⌃", "⌥", "⇧", "⌘"],
        "windows" => ["Ctrl", "Alt", "Shift", "Win"],
        _ => ["Ctrl", "Alt", "Shift", "Super"],
    };
    [m.control, m.alt, m.shift, m.platform]
        .into_iter()
        .zip(names)
        .filter(|(on, _)| *on)
        .map(|(_, name)| name.into())
        .collect()
}
fn key_label(key: &str) -> SharedString {
    if key == "space" {
        "Space".into()
    } else {
        key.to_uppercase().into()
    }
}

/// Nút Ghi lại và popover bám vào nó.
pub fn popover(recorder: &Entity<Recorder>, enabled: bool, cx: &App) -> impl IntoElement + use<> {
    let state = recorder.read(cx);
    let (open, invalid, pressed, focus) = (
        state.open,
        state.invalid,
        state.pressed.clone(),
        state.focus.clone(),
    );
    let color = if invalid {
        cx.theme().red
    } else {
        cx.theme().link
    };
    let field = div()
        .h(px(44.))
        .w_full()
        .rounded(cx.theme().radius)
        .border_1()
        .border_dashed()
        .border_color(color)
        .bg(color.opacity(0.08))
        .flex()
        .items_center()
        .justify_center()
        .gap_1()
        .child(keys(&pressed))
        .when(!invalid, |this| {
            this.child(
                div()
                    .size(px(17.))
                    .rounded(px(3.))
                    .border_1()
                    .border_dashed()
                    .border_color(cx.theme().input),
            )
        });
    let hint = if invalid {
        error_line(tr("es_hotkey"), cx)
    } else {
        muted(tr("d_rec_b"), cx)
    };
    let (on_key, on_mods, turn_off, cancel, toggle) = (
        recorder.clone(),
        recorder.clone(),
        recorder.clone(),
        recorder.clone(),
        recorder.clone(),
    );
    let content = v_flex()
        .id("recorder")
        .track_focus(&focus)
        .on_key_down(move |event, window, cx| {
            cx.stop_propagation();
            on_key.update(cx, |r, cx| r.press(&event.keystroke, window, cx));
        })
        .on_modifiers_changed(move |event, _, cx| {
            on_mods.update(cx, |r, cx| {
                if !r.invalid {
                    r.pressed = modifier_labels(&event.modifiers);
                    cx.notify();
                }
            });
        })
        .w(px(300.))
        .gap_3()
        .text_sm()
        .child(div().font_semibold().child(tr("d_rec_h")))
        .child(field)
        .child(hint)
        .child(
            h_flex()
                .justify_between()
                .child(
                    Button::new("hotkey-off")
                        .outline()
                        .small()
                        .label(tr("d_rec_clear"))
                        .text_color(cx.theme().red)
                        .on_click(move |_, _, cx| {
                            prefs::update(cx, |p| p.hotkey_on = false);
                            turn_off.update(cx, |r, cx| r.close(cx));
                        }),
                )
                .child(
                    small_button("record-cancel", "cancel").on_click(move |_, _, cx| {
                        cancel.update(cx, |r, cx| r.close(cx));
                    }),
                ),
        );
    Popover::new("record-popover")
        .anchor(Anchor::TopRight)
        .p_3()
        .open(open)
        .track_focus(&focus)
        .on_open_change(move |open, window, cx| {
            let open = *open;
            toggle.update(cx, |r, cx| {
                if open {
                    r.open(window, cx)
                } else {
                    r.close(cx)
                }
            });
        })
        .trigger(locked(
            Button::new("record")
                .outline()
                .small()
                .label(tr("s_record")),
            enabled,
        ))
        .child(content)
}
