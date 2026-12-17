//! Wrapper Popover mỏng quanh GPUI Kit với theme token nền popover.
//! ポップオーバー背景トークンを使う GPUI Kit Popover の薄いラッパー。

use gpui_kit::component::popover::{Popover, PopoverState};
use gpui_kit::component::{Selectable, StyledExt as _};
use gpui_kit::{
    AnyElement, App, Context, ElementId, IntoElement, RenderOnce, SharedString, StyleRefinement,
    Styled, Window,
};

/// Wrapper khai báo cho popover có trigger và content.
/// トリガーと内容を持つ宣言型ポップオーバーラッパー。
#[derive(IntoElement)]
pub struct UiPopover {
    inner: Popover,
    style: StyleRefinement,
}

impl UiPopover {
    /// Tạo popover với trigger selectable và builder nội dung.
    /// 選択可能トリガーと内容ビルダーでポップオーバーを作る。
    pub fn new<T>(
        id: impl Into<ElementId>,
        trigger: T,
        content: impl Fn(&mut PopoverState, &mut Window, &mut Context<PopoverState>) -> AnyElement
        + 'static,
    ) -> Self
    where
        T: Selectable + IntoElement + 'static,
    {
        Self {
            inner: Popover::new(id).trigger(trigger).content(content),
            style: StyleRefinement::default(),
        }
    }

    /// Mở popover theo trạng thái điều khiển.
    /// 制御状態でポップオーバーを開く。
    pub fn open(mut self, open: bool) -> Self {
        self.inner = self.inner.open(open);
        self
    }

    /// Mở ngay lần đầu hiển thị.
    /// 初回表示時に開く。
    pub fn default_open(mut self, open: bool) -> Self {
        self.inner = self.inner.default_open(open);
        self
    }

    /// Đặt tên trợ năng cho nội dung? Giữ API builder mở rộng.
    /// 拡張用に外観を切り替える。
    pub fn appearance(mut self, appearance: bool) -> Self {
        self.inner = self.inner.appearance(appearance);
        self
    }

    /// Cho phép đóng khi nhấn ra ngoài.
    /// 外側クリックで閉じられるか設定する。
    pub fn overlay_closable(mut self, closable: bool) -> Self {
        self.inner = self.inner.overlay_closable(closable);
        self
    }

    /// Đặt callback khi mở/đóng thay đổi.
    /// 開閉変更時のコールバックを設定する。
    pub fn on_open_change(
        mut self,
        callback: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.inner = self.inner.on_open_change(callback);
        self
    }
}

impl Styled for UiPopover {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiPopover {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.inner.refine_style(&self.style)
    }
}

/// Tiện ích chuyển nhãn sang `SharedString` cho content popover.
/// ポップオーバー内容用にラベルを `SharedString` へ変換する。
pub fn popover_label(label: impl Into<SharedString>) -> SharedString {
    label.into()
}
