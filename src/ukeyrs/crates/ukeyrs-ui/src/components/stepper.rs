//! Stepper dọc/ngang theo Foundations: vòng tròn viền mảnh, không tô nền.
//! Foundations 準拠の縦／横ステッパー。細い枠線の円で背景を塗りつぶさない。

use std::rc::Rc;

use gpui_kit::TestSupportExt as _;
use gpui_kit::base::A11yDisabledExt as _;
use gpui_kit::component::label::Label;
use gpui_kit::component::{StyledExt as _, ThemeStyled as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ClickEvent, ElementId, InteractiveElement as _, IntoElement, ParentElement as _, Pixels,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    Window, div, px,
};

use crate::components::IndexHandler;
use crate::tokens;

/// Kích thước vòng tròn bước theo Foundations.
/// Foundations 準拠のステップ円寸法。
pub const STEP_CIRCLE_SIZE: Pixels = px(24.);

/// Wrapper Stepper với nhãn bước và callback chọn bước.
/// ステップラベルと選択コールバック付きの Stepper ラッパー。
#[derive(Clone, IntoElement)]
pub struct UiStepper {
    id: ElementId,
    steps: Vec<SharedString>,
    selected: usize,
    vertical: bool,
    disabled: bool,
    on_change: Option<IndexHandler>,
    style: StyleRefinement,
}

impl UiStepper {
    /// Tạo stepper từ danh sách nhãn bước.
    /// ステップラベル一覧から stepper を生成する。
    pub fn new(id: impl Into<ElementId>, steps: impl IntoIterator<Item = SharedString>) -> Self {
        Self {
            id: id.into(),
            steps: steps.into_iter().collect(),
            selected: 0,
            vertical: false,
            disabled: false,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }
    /// Đặt bước hiện tại.
    /// 現在ステップを設定する。
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// Bố trí dọc.
    /// 縦方向に配置する。
    pub fn vertical(mut self, vertical: bool) -> Self {
        self.vertical = vertical;
        self
    }
    /// Bật/tắt disabled.
    /// 無効状態を設定する。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Callback khi chọn bước.
    /// ステップ選択時のコールバック。
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for UiStepper {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiStepper {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let key_prefix = format!("{id:?}");
        let vertical = self.vertical;
        let selected = self.selected;
        let disabled = self.disabled;
        let on_change = self.on_change;
        let total = self.steps.len();
        let items = self.steps.into_iter().enumerate().map(|(ix, label)| {
            let focus_handle = window
                .use_keyed_state(format!("{key_prefix}-focus-{ix}"), cx, |_, cx| {
                    cx.focus_handle()
                })
                .read(cx)
                .clone();
            let focus_visible = focus_handle.is_focused(window) && window.last_input_was_keyboard();
            let current = ix == selected;
            let passed = ix < selected;
            let ring_color = if current || passed {
                tokens::LINK
            } else {
                tokens::INPUT_BORDER
            };
            let number_color = if current {
                tokens::LINK
            } else if passed {
                tokens::SUCCESS
            } else {
                tokens::MUTED
            };
            let mut row = div()
                .id(format!("{key_prefix}-step-{ix}"))
                .role(Role::Button)
                .aria_position_in_set(ix + 1)
                .when(total > 0, |this| this.aria_size_of_set(total))
                .tab_stop(!disabled)
                .track_focus(&focus_handle)
                .h(px(36.))
                .flex()
                .items_center()
                .gap(px(10.))
                .pl(px(8.))
                .when(vertical, |this| this.w_full())
                .when(!vertical, |this| this.flex_1())
                .when(!disabled, |this| {
                    let on_change = on_change.clone();
                    this.cursor_pointer()
                        .on_click(move |_: &ClickEvent, window, cx| {
                            if let Some(on_change) = &on_change {
                                on_change(ix, window, cx);
                            }
                        })
                })
                .when(disabled, |this| this.opacity(tokens::DISABLED_OPACITY));
            if focus_visible {
                row = row.focus_ring_style(window, cx);
            }
            row.child(
                div()
                    .size(STEP_CIRCLE_SIZE)
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .border_2()
                    .border_color(ring_color)
                    .when(passed, |this| {
                        this.child(
                            Label::new(SharedString::from("✓"))
                                .text_size(px(12.))
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(number_color),
                        )
                    })
                    .when(!passed, |this| {
                        this.child(
                            Label::new(format!("{}", ix + 1))
                                .text_size(px(12.))
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .text_color(number_color),
                        )
                    }),
            )
            .child(
                Label::new(label)
                    .text_size(px(13.))
                    .font_weight(if current {
                        gpui_kit::FontWeight::SEMIBOLD
                    } else {
                        gpui_kit::FontWeight::NORMAL
                    })
                    .text_color(tokens::FOREGROUND),
            )
            .a11y_disabled(disabled)
        });
        div()
            .id(id)
            .test_support()
            .role(Role::List)
            .flex()
            .when(vertical, |this| this.flex_col().gap(px(2.)))
            .when(!vertical, |this| this.flex_row().gap(px(12.)))
            .refine_style(&self.style)
            .children(items)
    }
}
