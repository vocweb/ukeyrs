//! Thanh trạng thái dùng StatusBar của GPUI Kit với chiều cao oracle.
//! オラクル高さの GPUI Kit StatusBar を使うステータスバー。

use gpui_kit::component::StyledExt as _;
use gpui_kit::component::status_bar::StatusBar;
use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, SharedString, StyleRefinement, Styled, Window,
};

use crate::tokens;

/// Wrapper thanh trạng thái có trái/phải/giữa.
/// 左・右・中央を持つステータスバーラッパー。
#[derive(Clone, IntoElement)]
pub struct UiStatusBar {
    left: Option<SharedString>,
    right: Option<SharedString>,
    center: Option<SharedString>,
    style: StyleRefinement,
}

impl UiStatusBar {
    /// Tạo thanh trạng thái rỗng.
    /// 空のステータスバーを生成する。
    pub fn new() -> Self {
        Self {
            left: None,
            right: None,
            center: None,
            style: StyleRefinement::default(),
        }
    }
    /// Đặt nội dung bên trái.
    /// 左側内容を設定する。
    pub fn left(mut self, text: impl Into<SharedString>) -> Self {
        self.left = Some(text.into());
        self
    }
    /// Đặt nội dung bên phải.
    /// 右側内容を設定する。
    pub fn right(mut self, text: impl Into<SharedString>) -> Self {
        self.right = Some(text.into());
        self
    }
    /// Đặt nội dung giữa.
    /// 中央内容を設定する。
    pub fn center(mut self, text: impl Into<SharedString>) -> Self {
        self.center = Some(text.into());
        self
    }
}

impl Default for UiStatusBar {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for UiStatusBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiStatusBar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut bar = StatusBar::new()
            .h(tokens::STATUS_BAR_HEIGHT)
            .px(tokens::SPACE_16)
            .bg(tokens::TITLE_BAR)
            .border_color(tokens::BORDER)
            .text_size(tokens::FONT_SIZE_SMALL)
            .text_color(tokens::MUTED);
        if let Some(left) = self.left {
            bar = bar.left(left);
        }
        if let Some(right) = self.right {
            bar = bar.right(right);
        }
        if let Some(center) = self.center {
            bar = bar.child(center);
        }
        bar.refine_style(&self.style)
    }
}
