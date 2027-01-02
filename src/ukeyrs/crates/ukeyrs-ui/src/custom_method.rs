//! Kiểu gõ tự định nghĩa: gán phím cho từng dấu.
use crate::{
    dialogs, fixtures,
    parts::*,
    prefs::{self, METHODS},
    shortcuts::CloseWindow,
    toasts::{self, Toast},
    tr,
    trial::{KeysFirst, Trial},
    trv,
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme, Disableable, IndexPath, Sizable, StyledExt as _,
        button::{Button, ButtonVariants},
        h_flex,
        input::{Backspace, Input, InputEvent, InputState},
        select::{Select, SelectEvent, SelectState},
        table::{Table, TableBody, TableCell, TableHead, TableHeader, TableRow},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};

/// Khóa tên dấu, phím theo Telex, phím theo VNI, chữ gốc và chữ có dấu cho cột Ví dụ.
const MARKS: [(&str, &str, &str, &str, &str); 10] = [
    ("cm_acute", "s", "1", "a", "á"),
    ("cm_grave", "f", "2", "a", "à"),
    ("cm_hook", "r", "3", "a", "ả"),
    ("cm_tilde", "x", "4", "a", "ã"),
    ("cm_dot", "j", "5", "a", "ạ"),
    ("cm_circ", "aa ee oo", "6", "a", "â"),
    ("cm_horn", "w", "7", "o", "ơ"),
    ("cm_breve", "w", "8", "a", "ă"),
    ("cm_dd", "dd", "9", "d", "đ"),
    ("cm_clear", "z", "0", "", ""),
];
const HORN: usize = 6;
const BREVE: usize = 7;
const CLEAR: usize = 9;

/// Cửa sổ định nghĩa kiểu gõ tự định nghĩa cho tính năng Mở rộng.
/// 拡張機能のカスタム入力方式を定義するウィンドウ。
pub struct CustomMethod {
    focus: FocusHandle,
    base: Entity<Plain>,
    base_ix: usize,
    keys: Vec<Entity<InputState>>,
    trial: Trial,
    saved: Vec<String>,
}
impl CustomMethod {
    /// Tạo cửa sổ từ màn hình mở đầu và dữ liệu đã lưu.
    /// 初期画面と保存済みデータからウィンドウを生成する。
    pub fn new(screen: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let bases = METHODS[..2].iter().map(|k| tr(k)).collect::<Vec<_>>();
        let sample = !screen.is_empty();
        let loaded = if fixtures::on() {
            None
        } else {
            crate::bridge::load_custom_method(cx).filter(|(_, keys)| keys.len() == MARKS.len())
        };
        let base_ix = match loaded.as_ref().map(|(base, _)| *base) {
            Some(ukeyrs_config::TypingMethod::Vni) => 1,
            _ => 0,
        };
        let saved: Vec<String> = loaded
            .map(|(_, keys)| keys)
            .unwrap_or_else(|| MARKS.iter().map(|m| m.1.to_string()).collect());
        let base = cx.new(|cx| SelectState::new(bases, Some(IndexPath::new(base_ix)), window, cx));
        cx.subscribe_in(&base, window, |this, _, event, window, cx| {
            let SelectEvent::Confirm(Some(value)) = event else {
                return;
            };
            this.base_ix = position(&METHODS, value).unwrap_or(0);
            this.reset(window, cx);
        })
        .detach();
        let keys = MARKS
            .iter()
            .enumerate()
            .map(|(ix, _)| {
                // Màn chụp mở ở trạng thái Bỏ dấu trùng phím với Sắc.
                let value = if sample && ix == CLEAR {
                    "s".to_string()
                } else {
                    saved[ix].clone()
                };
                let input = cx.new(|cx| InputState::new(window, cx).default_value(value));
                cx.subscribe_in(
                    &input,
                    window,
                    move |this: &mut Self, _, event: &InputEvent, window, cx| match event {
                        InputEvent::Change => cx.notify(),
                        InputEvent::PressEnter { .. } => this.confirm_key(ix, window, cx),
                        _ => {}
                    },
                )
                .detach();
                input
            })
            .collect();
        let trial = cx.new(|cx| InputState::new(window, cx).placeholder(tr("t_try_ph")));
        cx.subscribe_in(
            &trial,
            window,
            |this: &mut Self, _, event: &InputEvent, window, cx| {
                // Nhấp ra ngoài ô cũng kết thúc từ, như khi rời ô nhập trong ứng dụng thật.
                if matches!(event, InputEvent::Blur) {
                    this.trial.finish_word(window, cx);
                }
            },
        )
        .detach();
        let trial = Trial::new(trial);
        // Nút đóng của cửa sổ cũng phải hỏi khi còn thay đổi.
        let this = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            this.update(cx, |this, cx| {
                let clean = !this.dirty(cx);
                if !clean {
                    this.close(window, cx);
                }
                clean
            })
            .unwrap_or(true)
        });
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self {
            focus,
            base,
            base_ix,
            keys,
            trial,
            saved,
        }
    }
    fn values(&self, cx: &App) -> Vec<String> {
        self.keys
            .iter()
            .map(|k| k.read(cx).value().to_lowercase())
            .collect()
    }
    fn dirty(&self, cx: &App) -> bool {
        self.values(cx) != self.saved
    }
    /// Dấu đứng trước đang dùng cùng phím. Móc và Trăng được dùng chung.
    fn conflict(&self, ix: usize, cx: &App) -> Option<usize> {
        let values = self.values(cx);
        let words = values[ix].split_whitespace().collect::<Vec<_>>();
        (0..ix).find(|other| {
            !(matches!(*other, HORN | BREVE) && matches!(ix, HORN | BREVE))
                && values[*other]
                    .split_whitespace()
                    .any(|w| words.contains(&w))
        })
    }
    fn valid(&self, cx: &App) -> bool {
        // Chỉ lưu bảng phím mà lõi chấp nhận, để kiểu gõ đã lưu luôn dùng được.
        // コアが受け付けるキー表だけを保存し、保存済みの方式が必ず使えるようにする。
        unikey_core::CustomMethod::parse(self.values(cx).iter().map(String::as_str)).is_ok()
    }
    fn confirm_key(&mut self, ix: usize, window: &mut Window, cx: &mut Context<Self>) {
        let Some(other) = self.conflict(ix, cx) else {
            return;
        };
        let old = self.keys[other].clone();
        let key = self.values(cx)[ix].clone();
        dialogs::reassign(
            &key,
            &tr(MARKS[other].0),
            &tr(MARKS[ix].0),
            move |window, cx| old.update(cx, |input, cx| input.set_value("", window, cx)),
            window,
            cx,
        );
    }
    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        for (mark, input) in MARKS.iter().zip(&self.keys) {
            let value = if self.base_ix == 0 { mark.1 } else { mark.2 };
            input.update(cx, |input, cx| input.set_value(value, window, cx));
        }
        cx.notify();
    }
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let keys = self.values(cx);
        let base = if self.base_ix == 0 {
            ukeyrs_config::TypingMethod::Telex
        } else {
            ukeyrs_config::TypingMethod::Vni
        };
        if crate::bridge::save_custom_method(cx, base, keys.clone()).is_err() {
            let this = cx.entity();
            let retry_keys = keys;
            let retry: dialogs::Retry = std::rc::Rc::new(move |window, cx| {
                let ok = crate::bridge::retry_save(cx).is_ok();
                if ok {
                    this.update(cx, |this, cx| {
                        this.saved = retry_keys.clone();
                        cx.notify();
                    });
                    toasts::show(Toast::MethodSaved, window, cx);
                }
                ok
            });
            dialogs::save_failed_with(retry, window, cx);
            return false;
        }
        self.saved = keys;
        toasts::show(Toast::MethodSaved, window, cx);
        cx.notify();
        true
    }
    fn trial_field(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let input = self.trial.input.clone();
        div()
            .relative()
            .capture_key_down(cx.listener(|this, event, window, cx| {
                let keys = this.values(cx);
                let prefs = prefs::get(cx).clone();
                if this.trial.key_down(event, &keys, &prefs, window, cx) {
                    cx.stop_propagation();
                }
            }))
            // Ô nhập nhận Backspace dưới dạng lệnh, nên phải chặn lệnh đó thay vì phím.
            .capture_action(cx.listener(|this, _: &Backspace, window, cx| {
                if this.trial.backspace(window, cx) {
                    cx.stop_propagation();
                }
            }))
            .child(Input::new(&self.trial.input).small())
            // Đăng ký sau ô nhập nên bộ nhận chữ này được dùng thay bộ nhận chữ mặc định.
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, cx| {
                        let focus = input.read(cx).focus_handle(cx);
                        window.handle_input(&focus, KeysFirst::new(bounds, input), cx);
                    },
                )
                .absolute()
                .size_full(),
            )
    }
    /// Hủy hoặc đóng cửa sổ. Còn thay đổi thì hỏi trước.
    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.dirty(cx) {
            return window.remove_window();
        }
        let this = cx.entity();
        dialogs::unsaved(
            move |window, cx| {
                this.update(cx, |this, cx| {
                    if this.valid(cx) && this.save(window, cx) {
                        window.remove_window();
                    }
                })
            },
            |window, _| window.remove_window(),
            window,
            cx,
        );
    }
}
impl Render for CustomMethod {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let values = self.values(cx);
        let base = tr(METHODS[self.base_ix]);
        let head = TableHeader::new().child(TableRow::new().children(
            ["cm_mark", "cm_key", "cm_sample"].map(|key| TableHead::new().child(tr(key))),
        ));
        let rows = MARKS
            .iter()
            .enumerate()
            .map(|(ix, (name, _, _, from, to))| {
                let conflict = self.conflict(ix, cx);
                let input = Input::new(&self.keys[ix])
                    .small()
                    .when(conflict.is_some(), |input| {
                        input.border_color(cx.theme().red)
                    });
                let last = match conflict {
                    Some(other) => {
                        error_line(trv("cm_conflict", &[("mark", &tr(MARKS[other].0))]), cx)
                    }
                    None => {
                        // Phím nhân đôi như aa hoặc dd thay cho chữ gốc, phím khác đứng sau chữ gốc.
                        let key = values[ix].split_whitespace().next().unwrap_or_default();
                        let typed = if key.starts_with(from) {
                            key.to_string()
                        } else {
                            format!("{from}{key}")
                        };
                        let text = if from.is_empty() || key.is_empty() {
                            String::new()
                        } else {
                            format!("{typed} → {to}")
                        };
                        muted(text, cx).font_family(cx.theme().mono_font_family.clone())
                    }
                };
                TableRow::new()
                    .child(TableCell::new().child(tr(name)))
                    .child(TableCell::new().child(div().w(px(96.)).child(input)))
                    .child(TableCell::new().child(last))
            });
        let table = Table::new()
            .small()
            .child(head)
            .child(TableBody::new().children(rows.collect::<Vec<_>>()));
        let top = h_flex()
            .justify_between()
            .child(
                h_flex().gap_2().child(muted(tr("cm_base"), cx)).child(
                    div().w(px(140.)).child(
                        Select::new(&self.base)
                            .small()
                            .accessibility_label(tr("cm_base")),
                    ),
                ),
            )
            .child(
                Button::new("reset")
                    .outline()
                    .small()
                    .icon(IconName::RotateCcw)
                    .label(trv("cm_reset", &[("base", &base)]))
                    .on_click(cx.listener(|this, _, window, cx| this.reset(window, cx))),
            );
        let content = v_flex()
            .flex_1()
            .p_5()
            .gap_3()
            .child(top)
            .child(table)
            .child(muted(tr("cm_try"), cx).font_semibold())
            // Ô gõ thử dùng bảng phím đang hiển thị, kể cả khi chưa lưu.
            .child(self.trial_field(cx))
            .child(muted(tr("cm_note"), cx));
        let footer = h_flex()
            .px_5()
            .py_3()
            .gap_2()
            .justify_end()
            .border_t_1()
            .border_color(cx.theme().border)
            .child(
                small_button("cancel", "cancel")
                    .on_click(cx.listener(|this, _, window, cx| this.close(window, cx))),
            )
            .child(
                Button::new("save")
                    .primary()
                    .small()
                    .label(tr("save"))
                    .disabled(!self.dirty(cx) || !self.valid(cx))
                    .on_click(cx.listener(|this, _, window, cx| {
                        let _ = this.save(window, cx);
                    })),
            );
        frame(
            "cm_title",
            v_flex().size_full().child(content).child(footer),
            cx,
        )
        .track_focus(&self.focus)
        .on_action(cx.listener(|this, _: &CloseWindow, window, cx| this.close(window, cx)))
    }
}
