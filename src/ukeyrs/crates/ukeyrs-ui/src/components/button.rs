//! Nút bấm wrapper quanh GPUI Kit Button với preset kích thước và màu.
//! GPUI Kit Button をサイズ・色プリセットで包むラッパー。

use std::rc::Rc;

use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::label::Label;
use gpui_kit::component::{Disableable as _, Selectable, Sizable as _, StyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ClickEvent, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, div, px,
};

use crate::components::{ClickHandler, UiSize};
use crate::tokens;

/// Loại màu của nút trong design system.
/// デザインシステムのボタン色種別。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonKind {
    /// Nút phụ nền xám.
    /// グレー背景のセカンダリボタン。
    #[default]
    Secondary,
    /// Nút chính màu xanh.
    /// 青のプライマリボタン。
    Primary,
    /// Nút hành động nguy hiểm.
    /// 危険操作用ボタン。
    Danger,
    /// Nút nền trong suốt.
    /// 背景透過のゴーストボタン。
    Ghost,
    /// Nút dạng liên kết.
    /// リンク形式のボタン。
    Link,
}

/// Wrapper mỏng quanh `gpui_component::button::Button`.
/// `gpui_component::button::Button` の薄いラッパー。
#[derive(Clone, IntoElement)]
pub struct UiButton {
    id: ElementId,
    kind: ButtonKind,
    size: UiSize,
    label: Option<SharedString>,
    icon: Option<gpui_kit::component::Icon>,
    accessibility_label: Option<SharedString>,
    disabled: bool,
    selected: bool,
    tooltip: Option<SharedString>,
    on_click: Option<ClickHandler>,
    style: StyleRefinement,
}

impl UiButton {
    /// Tạo nút với id ổn định.
    /// 安定 ID 付きのボタンを生成する。
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            kind: ButtonKind::Secondary,
            size: UiSize::Medium,
            label: None,
            icon: None,
            accessibility_label: None,
            disabled: false,
            selected: false,
            tooltip: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    /// Tạo nút chính màu xanh.
    /// 青のプライマリボタンを生成する。
    pub fn primary(id: impl Into<ElementId>) -> Self {
        Self::new(id).kind(ButtonKind::Primary)
    }
    /// Tạo nút nguy hiểm.
    /// 危険ボタンを生成する。
    pub fn danger(id: impl Into<ElementId>) -> Self {
        Self::new(id).kind(ButtonKind::Danger)
    }
    /// Tạo nút phụ.
    /// セカンダリボタンを生成する。
    pub fn secondary(id: impl Into<ElementId>) -> Self {
        Self::new(id).kind(ButtonKind::Secondary)
    }
    /// Tạo nút ghost.
    /// ゴーストボタンを生成する。
    pub fn ghost(id: impl Into<ElementId>) -> Self {
        Self::new(id).kind(ButtonKind::Ghost)
    }
    /// Tạo nút link.
    /// リンクボタンを生成する。
    pub fn link(id: impl Into<ElementId>) -> Self {
        Self::new(id).kind(ButtonKind::Link)
    }

    /// Chọn loại màu nút.
    /// ボタンの色種別を設定する。
    pub fn kind(mut self, kind: ButtonKind) -> Self {
        self.kind = kind;
        self
    }
    /// Đặt nhãn hiển thị.
    /// 表示ラベルを設定する。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// Đặt icon.
    /// アイコンを設定する。
    pub fn icon(mut self, icon: impl Into<gpui_kit::component::Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    /// Đặt tên trợ năng cho nút chỉ có icon.
    /// アイコンのみボタンのアクセシブル名を設定する。
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
    /// Đặt kích thước.
    /// サイズを設定する。
    pub fn size(mut self, size: UiSize) -> Self {
        self.size = size;
        self
    }
    /// Bật/tắt trạng thái disabled.
    /// 無効状態を設定する。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Bật/tắt trạng thái đang chọn.
    /// 選択状態を設定する。
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
    /// Đặt tooltip.
    /// ツールチップを設定する。
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
    /// Đăng ký callback khi nhấn.
    /// クリック時のコールバックを登録する。
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for UiButton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl Selectable for UiButton {
    fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    fn is_selected(&self) -> bool {
        self.selected
    }
}

impl RenderOnce for UiButton {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let height = self.size.height();
        let is_icon_only = self.label.is_none() && self.icon.is_some();
        let mut button = Button::new(self.id).with_size(UiSize::Small.gpui());
        let (px_value, text_color) = match self.kind {
            ButtonKind::Ghost => (px(5.5), tokens::LINK),
            ButtonKind::Link => (px(12.), tokens::LINK),
            ButtonKind::Secondary => (px(12.), tokens::FOREGROUND),
            ButtonKind::Primary | ButtonKind::Danger => (px(13.5), tokens::PRIMARY_FOREGROUND),
        };
        button = match self.kind {
            ButtonKind::Secondary => button.secondary(),
            ButtonKind::Primary => button.primary(),
            ButtonKind::Danger => button.danger(),
            ButtonKind::Ghost => button.ghost(),
            ButtonKind::Link => button.link(),
        };
        if let Some(background) = match self.kind {
            ButtonKind::Primary => Some(tokens::PRIMARY),
            ButtonKind::Danger => Some(tokens::DANGER_BG),
            ButtonKind::Secondary => Some(tokens::SECONDARY_BG),
            ButtonKind::Ghost | ButtonKind::Link => None,
        } {
            button = button.bg(background);
        }
        if self.kind == ButtonKind::Secondary {
            button = button.border_1().border_color(tokens::SUBTLE_BORDER);
        }
        if self.selected {
            button = button.selected(true);
        }
        if self.disabled {
            button = button.disabled(true);
            button = button.opacity(0.45);
        }
        if let Some(tooltip) = self.tooltip {
            button = button.tooltip(tooltip);
        }
        if let Some(on_click) = self.on_click {
            button = button.on_click(move |event, window, cx| on_click(event, window, cx));
        }
        let mut inline_icon = None;
        if let Some(icon) = self.icon {
            if is_icon_only {
                button = button.icon(icon);
            } else {
                inline_icon = Some(icon);
            }
        }
        if let Some(label) = self.label {
            if self.accessibility_label.is_none() {
                button = button.accessibility_label(label.clone());
            }
            // Dùng child để ép typography 13px thay vì ladder 14px của GPUI Kit.
            // GPUI Kit の 14px ラダーではなく 13px のタイポグラフィを強制する。
            // Icon 14 px + gap 6 px đặt trong cùng một child để khớp nút oracle.
            // オラクルボタンに合わせ 14px アイコン + 6px 間隔を同じ子要素に置く。
            let content = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.))
                .when_some(inline_icon, |this, icon| {
                    this.child(icon.size(px(14.)).text_color(text_color))
                })
                .child(
                    Label::new(label)
                        .text_size(tokens::FONT_SIZE_BODY)
                        .font_weight(gpui_kit::FontWeight::MEDIUM)
                        .text_color(text_color),
                );
            button = button.child(content);
        }
        if let Some(label) = self.accessibility_label {
            button = button.accessibility_label(label);
        }
        if is_icon_only {
            button = button.w(height).px(px(0.));
        } else {
            button = button.px(px_value);
        }
        button
            .h(height)
            .gap(px(6.))
            .text_size(tokens::FONT_SIZE_BODY)
            .text_color(text_color)
            .rounded(tokens::RADIUS_CONTROL)
            .refine_style(&self.style)
    }
}
