//! Thông báo trong trang dùng Alert của GPUI Kit với màu token Foundations.
//! Foundations トークン色で GPUI Kit Alert を使うページ内通知。

use std::rc::Rc;

use gpui_kit::component::StyledExt as _;
use gpui_kit::component::alert::{Alert, AlertVariant};
use gpui_kit::{
    App, ClickEvent, ElementId, IntoElement, RenderOnce, SharedString, StyleRefinement, Styled,
    Window,
};

use crate::components::ClickHandler;
use crate::tokens;

/// Kiểu thông báo.
/// 通知の種別。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AlertKind {
    /// Thông tin.
    /// 情報。
    #[default]
    Info,
    /// Thành công.
    /// 成功。
    Success,
    /// Cảnh báo.
    /// 警告。
    Warning,
    /// Lỗi/nguy hiểm.
    /// エラー／危険。
    Error,
}

/// Thông báo trong trang có tiêu đề tùy chọn.
/// 任意タイトル付きのページ内通知。
#[derive(Clone, IntoElement)]
pub struct UiAlert {
    id: ElementId,
    kind: AlertKind,
    title: Option<SharedString>,
    message: SharedString,
    on_close: Option<ClickHandler>,
    style: StyleRefinement,
}

impl UiAlert {
    /// Tạo thông báo.
    /// 通知を生成する。
    pub fn new(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            kind: AlertKind::Info,
            title: None,
            message: message.into(),
            on_close: None,
            style: StyleRefinement::default(),
        }
    }
    /// Đặt kiểu thông báo.
    /// 通知種別を設定する。
    pub fn kind(mut self, kind: AlertKind) -> Self {
        self.kind = kind;
        self
    }
    /// Đặt tiêu đề.
    /// タイトルを設定する。
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
    /// Cho phép đóng thông báo.
    /// 通知を閉じられるようにする。
    pub fn on_close(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close = Some(Rc::new(handler));
        self
    }
}

impl Styled for UiAlert {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiAlert {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let variant = match self.kind {
            AlertKind::Info => AlertVariant::Info,
            AlertKind::Success => AlertVariant::Success,
            AlertKind::Warning => AlertVariant::Warning,
            AlertKind::Error => AlertVariant::Error,
        };
        let (bg, border) = match self.kind {
            AlertKind::Info => (tokens::INFO_SOFT_BG, tokens::INFO_SOFT_BORDER),
            AlertKind::Success => (tokens::SUCCESS_SOFT_BG, tokens::SUCCESS_SOFT_BG),
            AlertKind::Warning => (tokens::WARNING_SOFT_BG, tokens::WARNING_SOFT_BORDER),
            AlertKind::Error => (tokens::DANGER_BG, tokens::DANGER_BG),
        };
        let mut alert = Alert::new(self.id, self.message).with_variant(variant);
        if let Some(title) = self.title {
            alert = alert.title(title);
        }
        if let Some(on_close) = self.on_close {
            alert = alert.on_close(move |event, window, cx| on_close(event, window, cx));
        }
        alert
            .bg(bg)
            .border_color(border)
            .rounded(tokens::RADIUS_GROUP)
            .text_size(tokens::FONT_SIZE_BODY)
            .refine_style(&self.style)
    }
}
