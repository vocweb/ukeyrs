//! Phím tắt dạng Kbd 22x22 đúng Foundations.
//! Foundations 準拠の 22x22 Kbd キー表示。

use gpui_kit::component::StyledExt as _;
use gpui_kit::component::kbd::Kbd;
use gpui_kit::{
    App, FontWeight, IntoElement, Keystroke, RenderOnce, SharedString, StyleRefinement, Styled,
    Window,
};

use crate::tokens;

/// Wrapper phím tắt có chiều cao tối thiểu 22 px.
/// 最小高さ 22 px のキー表示ラッパー。
#[derive(Clone, IntoElement)]
pub struct UiKbd {
    label: SharedString,
    stroke: Option<Keystroke>,
    style: StyleRefinement,
}

impl UiKbd {
    /// Tạo phím tắt từ nhãn văn bản hiển thị nguyên văn.
    /// 表示文字列をそのまま使うキー表示を生成する。
    pub fn label(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            stroke: None,
            style: StyleRefinement::default(),
        }
    }

    /// Tạo phím tắt từ `Keystroke` của nền tảng.
    /// プラットフォームの `Keystroke` からキー表示を生成する。
    pub fn stroke(stroke: Keystroke) -> Self {
        Self {
            label: SharedString::default(),
            stroke: Some(stroke),
            style: StyleRefinement::default(),
        }
    }
}

impl Styled for UiKbd {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiKbd {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let kbd = match self.stroke {
            Some(stroke) => Kbd::new(stroke),
            None => Kbd::label(self.label),
        };
        kbd.min_w(tokens::KBD_MIN_SIZE)
            .h(tokens::KBD_MIN_SIZE)
            .px(gpui_kit::px(6.))
            .rounded(tokens::RADIUS_SMALL_CONTROL)
            .bg(tokens::SECONDARY_BG)
            .border_1()
            .border_b_2()
            .border_color(tokens::INPUT_BORDER)
            .text_size(tokens::FONT_SIZE_SMALL)
            .text_color(tokens::FOREGROUND)
            .font_weight(FontWeight::from(500.0))
            .refine_style(&self.style)
    }
}
