//! Khung đối chiếu thị giác với các crop thiết kế nội bộ (chỉ bật cùng driver).
//! 内部デザインのクロップと視覚比較するためのフレーム（driver 機能時のみ有効）。

use std::rc::Rc;

use gpui_kit::component::input::InputState;
use gpui_kit::component::label::Label;
use gpui_kit::{
    App, Context, Entity, IntoElement, ParentElement as _, Render, SharedString, Styled, Window,
    div, px,
};

use crate::assets::design_icon;
use crate::components::{
    ButtonKind, DialogConfig, SettingField, SettingGroup, SettingItem, TagTone, UiButton, UiInput,
    UiSelect, UiStepper, UiSwitch, UiTag, open_dialog,
};
use crate::tokens;

/// Các vùng gallery có baseline ảnh từ oracle.
/// オラクル画像のベースラインを持つギャラリー領域。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParitySection {
    /// Hàng thẻ màu token.
    /// トークンカラーカードの行。
    Colors,
    /// Cột mẫu chữ và phân cấp font.
    /// 文字見本とフォント階層の列。
    Typography,
    /// Thẻ nút.
    /// ボタンカード。
    Buttons,
    /// Thẻ công tắc.
    /// スイッチカード。
    Switches,
    /// Thẻ ô nhập.
    /// 入力欄カード。
    Inputs,
    /// Nhóm cài đặt.
    /// 設定グループ。
    SettingsRows,
    /// Dialog sửa gõ tắt.
    /// マクロ編集ダイアログ。
    Dialog,
    /// Danh sách các bước onboarding.
    /// オンボーディング手順リスト。
    Stepper,
}

impl ParitySection {
    /// Ánh xạ tên section từ biến môi trường.
    /// 環境変数のセクション名を対応付ける。
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "colors" => Some(Self::Colors),
            "typography" => Some(Self::Typography),
            "buttons" => Some(Self::Buttons),
            "switches" => Some(Self::Switches),
            "inputs" => Some(Self::Inputs),
            "settings_rows" => Some(Self::SettingsRows),
            "dialog" => Some(Self::Dialog),
            "stepper" => Some(Self::Stepper),
            _ => None,
        }
    }

    /// Kích thước logic của khung đối chiếu.
    /// 比較フレームの論理寸法。
    pub const fn size(self) -> (f32, f32) {
        match self {
            Self::Colors => (1312., 132.),
            Self::Typography => (640., 344.),
            Self::Buttons | Self::Switches | Self::Inputs => (428., 92.),
            Self::SettingsRows => (560., 148.),
            Self::Dialog => (372., 300.),
            Self::Stepper => (182., 150.),
        }
    }
}

/// View tĩnh tái tạo từng crop oracle bằng component UKeyRs thật.
/// 実際の UKeyRs コンポーネントでオラクルクロップを再現する静的ビュー。
pub struct ParityView {
    section: ParitySection,
    input_state: Entity<InputState>,
    second_input_state: Entity<InputState>,
    select_state: Entity<crate::components::UiSelectState>,
    dialog_opened: bool,
}

impl ParityView {
    /// Khởi tạo view đối chiếu cho một section.
    /// 1 セクション用の比較ビューを初期化する。
    pub fn new(window: &mut Window, cx: &mut App, section: ParitySection) -> Self {
        let placeholder = match section {
            ParitySection::Inputs => "Tìm kiếm",
            _ => "",
        };
        let input_state = crate::components::new_input_state(window, cx, placeholder);
        let second_input_state = crate::components::new_input_state(window, cx, "");
        if section == ParitySection::Dialog {
            input_state.update(cx, |state, cx| state.set_value("vn", window, cx));
            second_input_state.update(cx, |state, cx| {
                state.set_value("Việt Nam", window, cx);
            });
        }
        let select_state = crate::components::new_select_state(
            vec![SharedString::from("Tiếng Việt")],
            Some(0),
            window,
            cx,
        );
        Self {
            section,
            input_state,
            second_input_state,
            select_state,
            dialog_opened: false,
        }
    }
}

impl Render for ParityView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.section == ParitySection::Dialog && !self.dialog_opened {
            self.dialog_opened = true;
            let config =
                dialog_parity_config(self.input_state.clone(), self.second_input_state.clone());
            window.defer(cx, move |window, cx| {
                open_dialog(window, cx, config);
            });
        }
        let background = match self.section {
            ParitySection::Dialog => tokens::rgba_hex(0x2B2C30FF),
            _ => tokens::WINDOW_BG,
        };
        let root = div()
            .size_full()
            .overflow_hidden()
            .bg(background)
            .text_color(tokens::FOREGROUND);
        match self.section {
            ParitySection::Colors => root.child(colors_parity()),
            ParitySection::Typography => root.child(typography_parity()),
            ParitySection::Buttons => root.child(buttons_parity()),
            ParitySection::Switches => root.child(switches_parity()),
            ParitySection::Inputs => root.child(inputs_parity(self.input_state.clone())),
            ParitySection::SettingsRows => root.child(settings_parity(self.select_state.clone())),
            ParitySection::Dialog => root,
            ParitySection::Stepper => root.child(stepper_parity()),
        }
    }
}

fn mono_label(text: impl Into<SharedString>, size: f32) -> Label {
    Label::new(text)
        .text_size(px(size))
        .line_height(gpui_kit::relative(1.2))
        .font_family(SharedString::from(tokens::mono_font_family()))
}

fn line(x: f32, y: f32, w: f32) -> impl IntoElement {
    div()
        .absolute()
        .left(px(x))
        .top(px(y))
        .w(px(w))
        .h(px(1.))
        .bg(tokens::BORDER)
}

fn colors_parity() -> impl IntoElement {
    let cols = [
        (
            "Desktop (chỉ để trình bày)",
            "#2B2C30\n—",
            tokens::rgba_hex(0x2B2C30FF),
        ),
        ("Nền cửa sổ", "#1E1E20\nbackground", tokens::WINDOW_BG),
        (
            "Thanh tiêu đề",
            "#232326\ntitle_bar.background",
            tokens::TITLE_BAR,
        ),
        (
            "Sidebar (glass)",
            "#252528\nsidebar.background",
            tokens::SIDEBAR_BG,
        ),
        (
            "Group box",
            "#2A2A2D\ngroup_box.background",
            tokens::GROUP_BOX_BG,
        ),
        ("Viền", "#38383B\nborder", tokens::BORDER),
        ("Ô nhập", "#1A1A1C\ninput.background", tokens::INPUT_BG),
    ];
    let step = (1312. - 6. * 16.) / 7. + 16.;
    let col_w = (1312. - 6. * 16.) / 7.;
    div()
        .relative()
        .size_full()
        .children(
            cols.into_iter()
                .enumerate()
                .map(|(ix, (label, hex, color))| {
                    let x = ix as f32 * step;
                    div()
                        .absolute()
                        .left(px(x))
                        .top(px(0.))
                        .w(px(col_w))
                        .h(px(132.))
                        .child(
                            div()
                                .absolute()
                                .left_0()
                                .top(px(12.))
                                .w(px(col_w))
                                .h(px(52.))
                                .rounded(px(8.))
                                .border_1()
                                .border_color(tokens::WINDOW_BORDER)
                                .bg(color),
                        )
                        .child(
                            div().absolute().left_0().top(px(70.)).w(px(col_w)).child(
                                Label::new(SharedString::from(label))
                                    .text_size(px(13.))
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD),
                            ),
                        )
                        .child(div().absolute().left_0().top(px(91.5)).w(px(col_w)).child(
                            mono_label(SharedString::from(hex), 12.).text_color(tokens::MUTED),
                        ))
                }),
        )
}

fn typography_parity() -> impl IntoElement {
    let left = [
        (73., "Tiêu đề trang · 15px / 600", false),
        (118., "Tiêu đề lớn (About, Onboarding) · 22px /\n700", true),
        (169.5, "Nội dung · 13px / 400", false),
        (207., "Nhấn mạnh / nhãn nhóm · 13px / 600", false),
        (242.5, "Mô tả, chú thích · 12px / 400", false),
        (278.8, "Nhãn mục sidebar · 11px / 600", false),
    ];
    let mut root = div().relative().size_full();
    root = root
        .child(
            div().absolute().left(px(0.)).top(px(3.5)).child(
                Label::new("Chữ")
                    .text_size(px(20.))
                    .font_weight(gpui_kit::FontWeight::BOLD),
            ),
        )
        .child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(27.5))
                .w(px(632.))
                .child(
                    Label::new(
                        "SF Pro (hệ thống macOS) · fallback Inter. Cỡ chữ gốc 13px như AppKit.",
                    )
                    .text_size(px(13.))
                    .text_color(tokens::MUTED),
                ),
        );
    for y in [59., 98., 158., 195., 232., 268.] {
        root = root.child(line(0., y, 632.));
    }
    for (y, text, tighten) in left {
        let label = Label::new(SharedString::from(text))
            .text_size(px(12.))
            .text_color(tokens::MUTED);
        let label = if tighten {
            label.line_height(gpui_kit::relative(1.15))
        } else {
            label
        };
        root = root.child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(y))
                .w(px(240.))
                .child(label),
        );
    }
    let samples: [(f32, f32, &str, gpui_kit::FontWeight); 6] = [
        (71.8, 15., "Kiểu gõ", gpui_kit::FontWeight::SEMIBOLD),
        (113.8, 22., "UKeyRs", gpui_kit::FontWeight::BOLD),
        (169.5, 13., "Gõ dấu linh hoạt", gpui_kit::FontWeight::NORMAL),
        (206., 13., "Đặt dấu", gpui_kit::FontWeight::SEMIBOLD),
        (
            242.5,
            12.,
            "Ví dụ: vietej → việt",
            gpui_kit::FontWeight::NORMAL,
        ),
        (279.5, 11., "BỘ GÕ", gpui_kit::FontWeight::SEMIBOLD),
    ];
    for (y, size, text, weight) in samples {
        root = root.child(
            div().absolute().left(px(256.)).top(px(y)).child(
                Label::new(SharedString::from(text))
                    .text_size(px(size))
                    .font_weight(weight),
            ),
        );
    }
    root
}

fn card_shell(title: &str, tech: &str) -> gpui_kit::Div {
    div()
        .w(px(427.))
        .h(px(92.))
        .flex()
        .flex_col()
        .gap(px(12.))
        .p(px(14.))
        .rounded(tokens::RADIUS_GROUP)
        .bg(tokens::GROUP_BOX_BG)
        .border_1()
        .border_color(tokens::BORDER)
        .child(
            div()
                .flex()
                .justify_between()
                .items_start()
                .gap(px(8.))
                .h(px(16.))
                .child(
                    Label::new(SharedString::from(title.to_owned()))
                        .text_size(px(13.))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD),
                )
                .child(
                    mono_label(SharedString::from(tech.to_owned()), 12.).text_color(tokens::LINK),
                ),
        )
}

fn buttons_parity() -> impl IntoElement {
    card_shell("Nút", "Button").child(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(10.))
            .min_h(px(34.))
            .child(UiButton::primary("parity-button-primary").label("Cài đặt…"))
            .child(
                UiButton::new("parity-button-secondary")
                    .kind(ButtonKind::Secondary)
                    .label("Ghi lại"),
            )
            .child(
                UiButton::new("parity-button-ghost")
                    .kind(ButtonKind::Ghost)
                    .label("Mở…"),
            )
            .child(
                UiButton::new("parity-button-danger")
                    .kind(ButtonKind::Danger)
                    .label("Khôi phục"),
            ),
    )
}

fn switches_parity() -> impl IntoElement {
    card_shell("Công tắc", "Switch").child(
        div()
            .flex()
            .items_center()
            .gap(px(10.))
            .min_h(px(34.))
            .child(UiSwitch::new("parity-switch-on").checked(true))
            .child(UiSwitch::new("parity-switch-off").checked(false)),
    )
}

fn inputs_parity(input_state: Entity<InputState>) -> impl IntoElement {
    let icon = design_icon("search")
        .map(|icon| icon.size(px(14.)).text_color(tokens::MUTED))
        .unwrap_or_default();
    card_shell("Ô nhập", "Input · Input Group").child(
        div().flex().items_center().min_h(px(34.)).child(
            UiInput::new("parity-input", input_state)
                .prefix(icon)
                .w(px(220.)),
        ),
    )
}

fn settings_parity(select_state: Entity<crate::components::UiSelectState>) -> impl IntoElement {
    let tag = Rc::new(|_: &mut Window, _: &mut App| {
        UiTag::new("Tối", TagTone::Neutral).into_any_element()
    });
    div().relative().size_full().child(
        div()
            .absolute()
            .left(px(5.))
            .top(px(10.))
            .w(px(550.))
            .child(
                SettingGroup::new("parity-settings-group")
                    .title("Giao diện")
                    .item(
                        SettingItem::new(
                            "parity-setting-language",
                            "Ngôn ngữ giao diện",
                            SettingField::Select(Box::new(
                                UiSelect::new("parity-setting-select", select_state).w(px(150.)),
                            )),
                        )
                        .description("Áp dụng ngay cho cửa sổ, menu và thông báo của UKeyRs."),
                    )
                    .item(
                        SettingItem::new(
                            "parity-setting-theme",
                            "Chủ đề",
                            SettingField::Custom(tag),
                        )
                        .description("UKeyRs chỉ dùng giao diện tối."),
                    ),
            ),
    )
}

fn dialog_parity_config(
    first_input: Entity<InputState>,
    second_input: Entity<InputState>,
) -> DialogConfig {
    DialogConfig::new("Sửa gõ tắt", move |content, _window, _cx| {
        let error_icon = design_icon("triangle-alert")
            .map(|icon| icon.size(px(12.)).text_color(tokens::DANGER_FG))
            .unwrap_or_default();
        let body =
            div()
                .relative()
                .w_full()
                .h(px(173.))
                .child(
                    div().absolute().left_0().top_0().child(
                        Label::new("Viết tắt")
                            .text_size(px(12.))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(tokens::MUTED),
                    ),
                )
                .child(
                    div().absolute().left_0().top(px(21.)).w_full().child(
                        UiInput::new("parity-dialog-shortcut", first_input.clone())
                            .w_full()
                            .focus_bordered(false)
                            .border_color(tokens::rgba_hex(0xFF6961FF)),
                    ),
                )
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(53.))
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .child(error_icon)
                        .child(
                            Label::new("“vn” đã có trong danh sách.")
                                .text_size(px(12.))
                                .text_color(tokens::DANGER_FG),
                        ),
                )
                .child(
                    div().absolute().left_0().top(px(82.)).child(
                        Label::new("Nội dung thay thế")
                            .text_size(px(12.))
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                            .text_color(tokens::MUTED),
                    ),
                )
                .child(div().absolute().left_0().top(px(103.)).w_full().child(
                    UiInput::new("parity-dialog-replacement", second_input.clone()).w_full(),
                ))
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top(px(147.))
                        .w_full()
                        .flex()
                        .justify_end()
                        .items_center()
                        .gap(px(8.))
                        .child(
                            UiButton::new("parity-dialog-cancel")
                                .kind(ButtonKind::Secondary)
                                .label("Hủy"),
                        )
                        .child(
                            UiButton::primary("parity-dialog-save")
                                .label("Lưu")
                                .disabled(true),
                        ),
                );
        content.child(div().pt(px(8.)).w_full().child(body))
    })
    .width(px(340.))
    .close_button(false)
    .overlay(false)
    .margin_top(px(28.))
}

fn stepper_parity() -> impl IntoElement {
    div().relative().size_full().child(
        div().absolute().left_0().top_0().w(px(181.)).child(
            UiStepper::new(
                "parity-stepper",
                vec![
                    SharedString::from("Giới thiệu"),
                    SharedString::from("Thêm nguồn nhập"),
                    SharedString::from("Chuyển chế độ"),
                    SharedString::from("Bảo mật"),
                ],
            )
            .selected(0)
            .vertical(true),
        ),
    )
}
