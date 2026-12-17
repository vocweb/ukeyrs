//! Công tắc 34x20 đúng Foundations trên nền primitive GPUI Kit.
//! Foundations 準拠の 34x20 スイッチを GPUI Kit プリミティブ上に実装する。

use std::rc::Rc;

use gpui_kit::base::{Switch as BaseSwitch, SwitchThumb, SwitchTrack, spring};
use gpui_kit::component::{ActiveTheme as _, StyledExt as _, ThemeStyled as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ElementId, IntoElement, ParentElement as _, Pixels, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, px,
};

use crate::components::BoolHandler;
use crate::tokens;

/// Wrapper công tắc có kích thước cố định 34x20.
/// 34x20 固定寸法のスイッチラッパー。
#[derive(Clone, IntoElement)]
pub struct UiSwitch {
    id: ElementId,
    checked: bool,
    disabled: bool,
    label: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    on_change: Option<BoolHandler>,
    style: StyleRefinement,
}

impl UiSwitch {
    /// Tạo công tắc với id ổn định.
    /// 安定 ID 付きのスイッチを生成する。
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            checked: false,
            disabled: false,
            label: None,
            accessibility_label: None,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }

    /// Đặt trạng thái bật/tắt do controller nắm giữ.
    /// 制御側が保持するオン／オフ状態を設定する。
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
    /// Đặt nhãn hiển thị bên phải.
    /// 右側の表示ラベルを設定する。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// Đặt tên trợ năng.
    /// アクセシブル名を設定する。
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
    /// Bật/tắt disabled.
    /// 無効状態を設定する。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Callback nhận trạng thái mới.
    /// 新しい状態を受け取るコールバック。
    pub fn on_change(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for UiSwitch {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiSwitch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let checked = self.checked;
        let disabled = self.disabled;
        let focus_handle = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        let focus_visible = focus_handle.is_focused(window) && window.last_input_was_keyboard();
        let current_bg: gpui_kit::Hsla = if checked {
            tokens::PRIMARY.into()
        } else {
            tokens::SWITCH_OFF.into()
        };
        let track_bg = if disabled {
            current_bg.opacity(0.5)
        } else {
            current_bg
        };
        let thumb_x: Pixels = spring(
            (self.id.clone(), "thumb"),
            if checked {
                tokens::SWITCH_WIDTH - tokens::SWITCH_THUMB_SIZE - px(4.)
            } else {
                px(0.)
            },
            cx.theme()
                .motion_tokens()
                .spring_move
                .with_travel(!disabled),
            window,
            cx,
        );
        let accessibility_label = self.accessibility_label.or_else(|| self.label.clone());
        let on_change = self.on_change;
        let label = self.label;

        BaseSwitch::new(self.id.clone())
            .checked(checked)
            .disabled(disabled)
            .when_some(accessibility_label, |this, label| {
                this.accessibility_label(label)
            })
            .when_some(on_change, |this, on_change| {
                this.on_change(move |next, _, window, cx| on_change(&next, window, cx))
            })
            .track_focus(&focus_handle)
            .tab_stop(!disabled)
            .h_flex()
            .items_center()
            .gap(tokens::SPACE_8)
            .child(
                SwitchTrack::new((self.id.clone(), "track"))
                    .checked(checked)
                    .disabled(disabled)
                    .flex()
                    .flex_row()
                    .items_center()
                    .p(px(2.))
                    .w(tokens::SWITCH_WIDTH)
                    .h(tokens::SWITCH_HEIGHT)
                    .rounded(tokens::SWITCH_HEIGHT / 2.)
                    .bg(track_bg)
                    .when(focus_visible, |this| this.focus_ring_style(window, cx))
                    .child(
                        SwitchThumb::new(checked)
                            .size(tokens::SWITCH_THUMB_SIZE)
                            .rounded(tokens::SWITCH_THUMB_SIZE / 2.)
                            .bg(tokens::SWITCH_THUMB)
                            .ml(thumb_x),
                    ),
            )
            .when_some(label, |this, label| {
                this.child(
                    gpui_kit::component::label::Label::new(label)
                        .text_size(tokens::FONT_SIZE_BODY)
                        .text_color(if disabled {
                            tokens::MUTED
                        } else {
                            tokens::FOREGROUND
                        }),
                )
            })
            .refine_style(&self.style)
    }
}
