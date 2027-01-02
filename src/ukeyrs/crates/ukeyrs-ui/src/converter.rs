//! Công cụ chuyển mã. Không lưu văn bản, chỉ đọc clipboard khi nhấn Dán.
use crate::{
    fixtures,
    parts::*,
    prefs::CHARSETS,
    shortcuts::{CONVERTER, Convert, CopyResult},
    toasts::{self, Toast},
    tr, trn,
};
use gpui_kit::{
    assets::IconName,
    base::SelectableText,
    component::{
        ActiveTheme, Disableable, Icon, IndexPath, Sizable, StyledExt as _,
        button::{Button, ButtonVariants},
        checkbox::Checkbox,
        h_flex,
        input::{InputEvent, Textarea, TextareaState},
        select::{Select, SelectState},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use std::ops::Range;
use unikey_core::{Charset, ConvertOptions};

/// Bảng mã của lõi theo thứ tự trong `CHARSETS`.
/// `CHARSETS` の順序に対応するコアの文字集合。
fn charset(index: usize) -> Charset {
    match index {
        1 => Charset::Utf8Nfd,
        2 => Charset::Tcvn3Abc,
        3 => Charset::VniWindows,
        4 => Charset::Viqr,
        _ => Charset::Utf8Nfc,
    }
}

/// Kết quả do lõi trả về.
#[derive(Default)]
struct Output {
    text: SharedString,
    /// Vị trí byte của từng ký tự không biểu diễn được.
    lost: Vec<Range<usize>>,
}

/// Cửa sổ chuyển mã văn bản giữa các bảng mã.
/// 文字コード間でテキストを変換するウィンドウ。
pub struct Converter {
    focus: FocusHandle,
    source: Entity<TextareaState>,
    from: Entity<Plain>,
    to: Entity<Plain>,
    strip: bool,
    nfc: bool,
    output: Output,
    /// Lần dán gần nhất không có văn bản.
    empty_clipboard: bool,
    /// Ký tự lỗi đang được cuộn tới.
    shown: Option<usize>,
}
impl Converter {
    /// Tạo cửa sổ chuyển mã theo màn hình mở đầu.
    /// 初期画面に応じて変換ウィンドウを生成する。
    pub fn new(screen: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (text, to, strip, output) = match screen {
            "converter-loss" => {
                let start = fixtures::LOSSY_RESULT.find('?').unwrap_or_default();
                let lost = vec![start..start + 1, start + 1..start + 2];
                (
                    fixtures::LOSSY_SOURCE,
                    2,
                    false,
                    Output {
                        text: fixtures::LOSSY_RESULT.into(),
                        lost,
                    },
                )
            }
            "converter-strip" => (
                fixtures::SAMPLE,
                4,
                true,
                Output {
                    text: fixtures::SAMPLE_PLAIN.into(),
                    lost: vec![],
                },
            ),
            "" | "converter-empty" | "converter-clipboard" => ("", 4, false, Output::default()),
            _ => (
                fixtures::SAMPLE,
                4,
                false,
                Output {
                    text: fixtures::SAMPLE_VIQR.into(),
                    lost: vec![],
                },
            ),
        };
        let source = cx.new(|cx| {
            TextareaState::new(window, cx)
                .rows(8)
                .placeholder(tr("es_empty_src"))
                .default_value(text)
        });
        let list = CHARSETS.map(tr).to_vec();
        let from = cx.new(|cx| SelectState::new(list.clone(), Some(IndexPath::new(0)), window, cx));
        let to = cx.new(|cx| SelectState::new(list, Some(IndexPath::new(to)), window, cx));
        cx.subscribe(&source, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.empty_clipboard = false;
                cx.notify();
            }
        })
        .detach();
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self {
            focus,
            source,
            from,
            to,
            strip,
            nfc: true,
            output,
            empty_clipboard: screen == "converter-clipboard",
            shown: None,
        }
    }
    fn set_source(&mut self, text: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        self.source
            .update(cx, |s, cx| s.set_value(text, window, cx));
        self.output = Output::default();
        self.shown = None;
        cx.notify();
    }
    fn paste(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = cx
            .read_from_clipboard()
            .and_then(|item| item.text())
            .filter(|text| !text.is_empty());
        match text {
            Some(text) => {
                self.empty_clipboard = false;
                self.set_source(text.into(), window, cx);
            }
            None => {
                self.empty_clipboard = true;
                cx.notify();
            }
        }
    }
    /// Đổi chỗ hai bảng mã, đưa kết quả thành văn bản nguồn.
    fn swap(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (from, to) = (
            self.from.read(cx).selected_index(cx),
            self.to.read(cx).selected_index(cx),
        );
        self.from
            .update(cx, |s, cx| s.set_selected_index(to, window, cx));
        self.to
            .update(cx, |s, cx| s.set_selected_index(from, window, cx));
        let text = self.output.text.clone();
        if !text.is_empty() {
            self.set_source(text, window, cx);
        }
    }
    fn convert(&mut self, cx: &mut Context<Self>) {
        let source = self.source.read(cx).value().to_string();
        let from = self
            .from
            .read(cx)
            .selected_index(cx)
            .map_or(0, |index| index.row);
        let to = self
            .to
            .read(cx)
            .selected_index(cx)
            .map_or(0, |index| index.row);
        let result = unikey_core::convert(
            &source,
            charset(from),
            charset(to),
            ConvertOptions {
                strip_marks: self.strip,
                normalize_nfc: self.nfc,
            },
        );
        self.output = Output {
            text: result.text.into(),
            lost: result.lost,
        };
        self.shown = None;
        cx.notify();
    }
    fn copy(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.write_to_clipboard(ClipboardItem::new_string(self.output.text.to_string()));
        // Khi ghi clipboard thất bại thì dùng Toast::CopyFailed.
        toasts::show(Toast::Copied, window, cx);
    }

    fn result(&self, cx: &App) -> AnyElement {
        let mark = HighlightStyle {
            color: Some(rgb(0xFFD08A).into()),
            background_color: Some(rgba(0xFF9F0A4D).into()),
            ..Default::default()
        };
        let text = SelectableText::new("result-text", self.output.text.clone())
            .highlights(self.output.lost.iter().map(|range| (range.clone(), mark)));
        let text = match self.shown.and_then(|ix| self.output.lost.get(ix)) {
            Some(range) => text.reveal_range(range.clone()),
            None => text,
        };
        // Textarea không tô nền được từng đoạn chữ, nên ô kết quả dùng SelectableText.
        div()
            .id("result")
            .w_full()
            .flex_1()
            .min_h_0()
            .px_3()
            .py_2()
            .rounded(cx.theme().radius)
            .border_1()
            .border_color(cx.theme().input)
            .bg(cx.theme().input_background())
            .overflow_y_scroll()
            .when(!self.strip, |this| {
                this.font_family(cx.theme().mono_font_family.clone())
            })
            .child(text)
            .into_any_element()
    }
    fn status(&self, cx: &mut Context<Self>) -> AnyElement {
        if self.strip {
            return notice("strip-note", false, None, tr("cs_note"), cx).into_any_element();
        }
        if self.output.lost.is_empty() {
            return notice("loss-note", false, None, tr("cv_loss"), cx).into_any_element();
        }
        let charset = self
            .to
            .read(cx)
            .selected_value()
            .cloned()
            .unwrap_or_default();
        let title = trn(
            "es_loss_t",
            self.output.lost.len(),
            &[("charset", &charset)],
        );
        let show =
            small_button("show-lost", "es_loss_show").on_click(cx.listener(|this, _, _, cx| {
                // Mỗi lần nhấn tới ký tự lỗi kế tiếp, hết thì quay lại ký tự đầu.
                this.shown = Some(this.shown.map_or(0, |ix| (ix + 1) % this.output.lost.len()));
                cx.notify();
            }));
        notice_with(notice("loss", true, Some(title), tr("es_loss_b"), cx), show).into_any_element()
    }
}
impl Render for Converter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let source = self.source.read(cx).value();
        let empty = source.is_empty();
        let counter = |text: &str| trn("cv_count", text.chars().count(), &[]);
        let pane = |label: &str, count: SharedString, area: AnyElement, actions: Div| {
            v_flex()
                .flex_1()
                .min_w_0()
                .h_full()
                .gap_2()
                .child(
                    h_flex()
                        .justify_between()
                        .child(muted(tr(label), cx).font_semibold())
                        .child(muted(count, cx)),
                )
                .child(area)
                .child(actions)
        };
        let target = div().w(px(200.)).child(
            Select::new(&self.to)
                .small()
                .accessibility_label(tr("cv_to"))
                .disabled(self.strip),
        );
        let toolbar = v_flex()
            .p_4()
            .gap_3()
            .bg(cx.theme().title_bar)
            .border_b_1()
            .border_color(cx.theme().border)
            .child(
                h_flex()
                    .gap_2()
                    .child(muted(tr("cv_from"), cx))
                    .child(
                        div().w(px(200.)).child(
                            Select::new(&self.from)
                                .small()
                                .accessibility_label(tr("cv_from")),
                        ),
                    )
                    .child(
                        icon_button("swap", IconName::ArrowLeftRight, "cv_swap")
                            .disabled(self.strip)
                            .on_click(cx.listener(|this, _, window, cx| this.swap(window, cx))),
                    )
                    .child(muted(tr("cv_to"), cx))
                    .child(target),
            )
            .child(
                h_flex()
                    .gap_5()
                    .child(
                        Checkbox::new("strip")
                            .small()
                            .label(tr("cv_strip"))
                            .checked(self.strip)
                            .on_change(cx.listener(|this, on, _, cx| {
                                this.strip = *on;
                                cx.notify();
                            })),
                    )
                    .child(
                        Checkbox::new("nfc")
                            .small()
                            .label(tr("cv_nfc"))
                            .checked(self.nfc)
                            .on_change(cx.listener(|this, on, _, cx| {
                                this.nfc = *on;
                                cx.notify();
                            })),
                    ),
            );
        let source_actions = h_flex()
            .gap_2()
            .child(
                small_button("paste", "cv_paste")
                    .icon(IconName::Clipboard)
                    .on_click(cx.listener(|this, _, window, cx| this.paste(window, cx))),
            )
            .child(
                small_button("clear", "cv_clear")
                    .icon(IconName::X)
                    .disabled(empty)
                    .on_click(
                        cx.listener(|this, _, window, cx| this.set_source("".into(), window, cx)),
                    ),
            );
        let source_actions = v_flex()
            .gap_2()
            .child(source_actions)
            .children(self.empty_clipboard.then(|| error_line(tr("es_clip"), cx)));
        let result_actions = h_flex().child(
            small_button("copy", "cv_copy")
                .icon(IconName::Copy)
                .disabled(self.output.text.is_empty())
                .on_click(cx.listener(|this, _, window, cx| this.copy(window, cx))),
        );
        let panes = h_flex()
            .flex_1()
            .min_h_0()
            .p_4()
            .gap_4()
            .items_stretch()
            .child(pane(
                "cv_src",
                counter(&source),
                div()
                    .flex_1()
                    .min_h_0()
                    .child(Textarea::new(&self.source).h_full())
                    .into_any_element(),
                source_actions,
            ))
            .child(pane(
                "cv_out",
                counter(&self.output.text),
                self.result(cx),
                result_actions,
            ));
        let footer = h_flex()
            .px_4()
            .py_2()
            .justify_between()
            .bg(cx.theme().title_bar)
            .border_t_1()
            .border_color(cx.theme().border)
            .child(
                h_flex()
                    .gap_2()
                    .child(
                        Icon::new(IconName::Lock)
                            .small()
                            .text_color(cx.theme().muted_foreground),
                    )
                    .child(muted(tr("cv_status"), cx)),
            )
            .child(
                Button::new("convert")
                    .primary()
                    .small()
                    .label(tr("cv_run"))
                    .disabled(empty)
                    .on_click(cx.listener(|this, _, _, cx| this.convert(cx))),
            );
        let status = self.status(cx);
        let body = v_flex()
            .size_full()
            .child(toolbar)
            .child(panes)
            .child(div().px_4().pb_4().child(status))
            .child(footer);
        frame("cv_title", body, cx)
            .key_context(CONVERTER)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &Convert, _, cx| {
                if !this.source.read(cx).value().is_empty() {
                    this.convert(cx);
                }
            }))
            .on_action(cx.listener(|this, _: &CopyResult, window, cx| {
                if !this.output.text.is_empty() {
                    this.copy(window, cx);
                }
            }))
    }
}
