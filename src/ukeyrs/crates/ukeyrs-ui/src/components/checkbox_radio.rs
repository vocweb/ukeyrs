//! Wrapper Checkbox, Radio và nhóm Radio cho trạng thái/focus/disabled.
//! 状態・フォーカス・無効状態を持つ Checkbox、Radio、Radio グループのラッパー。

use std::rc::Rc;

use gpui_kit::component::checkbox::Checkbox;
use gpui_kit::component::radio::Radio;
use gpui_kit::component::text::Text;
use gpui_kit::component::{Disableable as _, Sizable as _, StyledExt as _};
use gpui_kit::{
    App, ElementId, IntoElement, ParentElement as _, RenderOnce, SharedString, StyleRefinement,
    Styled, Window, div,
};

use crate::components::{BoolHandler, IndexHandler, UiSize};
use crate::tokens;

/// Checkbox 16 px có nhãn và callback.
/// ラベルとコールバック付きの 16 px Checkbox。
#[derive(Clone, IntoElement)]
pub struct UiCheckbox {
    id: ElementId,
    label: Option<SharedString>,
    checked: bool,
    indeterminate: bool,
    disabled: bool,
    on_change: Option<BoolHandler>,
    style: StyleRefinement,
}

impl UiCheckbox {
    /// Tạo checkbox.
    /// Checkbox を生成する。
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            checked: false,
            indeterminate: false,
            disabled: false,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }
    /// Đặt nhãn hiển thị.
    /// 表示ラベルを設定する。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// Đặt trạng thái chọn.
    /// 選択状態を設定する。
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
    /// Đặt trạng thái chọn một phần.
    /// 部分選択状態を設定する。
    pub fn indeterminate(mut self, indeterminate: bool) -> Self {
        self.indeterminate = indeterminate;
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

impl Styled for UiCheckbox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiCheckbox {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut checkbox = Checkbox::new(self.id)
            .with_size(UiSize::Medium.gpui())
            .checked(self.checked)
            .indeterminate(self.indeterminate)
            .disabled(self.disabled);
        if let Some(label) = self.label {
            checkbox = checkbox.label(Text::from(label));
        }
        if let Some(on_change) = self.on_change {
            checkbox = checkbox.on_change(move |next, window, cx| on_change(next, window, cx));
        }
        checkbox
            .text_size(tokens::FONT_SIZE_BODY)
            .refine_style(&self.style)
    }
}

/// Radio 16 px có nhãn.
/// ラベル付きの 16 px Radio。
#[derive(Clone, IntoElement)]
pub struct UiRadio {
    id: ElementId,
    label: Option<SharedString>,
    checked: bool,
    disabled: bool,
    on_change: Option<BoolHandler>,
    style: StyleRefinement,
}

impl UiRadio {
    /// Tạo radio.
    /// Radio を生成する。
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            label: None,
            checked: false,
            disabled: false,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }
    /// Đặt nhãn hiển thị.
    /// 表示ラベルを設定する。
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    /// Đặt trạng thái chọn.
    /// 選択状態を設定する。
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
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

impl Styled for UiRadio {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiRadio {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut radio = Radio::new(self.id)
            .with_size(UiSize::Medium.gpui())
            .checked(self.checked)
            .disabled(self.disabled);
        if let Some(label) = self.label {
            radio = radio.label(Text::from(label));
        }
        if let Some(on_change) = self.on_change {
            radio = radio.on_change(move |next, window, cx| on_change(next, window, cx));
        }
        radio
            .text_size(tokens::FONT_SIZE_BODY)
            .refine_style(&self.style)
    }
}

/// Một lựa chọn cho nhóm radio.
/// ラジオグループの選択肢。
#[derive(Clone, Debug)]
pub struct RadioOption {
    /// Id ổn định riêng của từng radio.
    /// 各ラジオの安定 ID。
    pub id: ElementId,
    /// Nhãn hiển thị.
    /// 表示ラベル。
    pub label: SharedString,
}

impl RadioOption {
    /// Tạo lựa chọn từ id và nhãn.
    /// ID とラベルから選択肢を生成する。
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// Nhóm radio một-chọn với callback index.
/// インデックスコールバック付きの単一選択ラジオグループ。
#[derive(Clone, IntoElement)]
pub struct UiRadioGroup {
    options: Vec<RadioOption>,
    selected: Option<usize>,
    disabled: bool,
    on_change: Option<IndexHandler>,
    style: StyleRefinement,
}

impl UiRadioGroup {
    /// Tạo nhóm radio từ danh sách lựa chọn.
    /// 選択肢リストからラジオグループを生成する。
    pub fn new(options: impl IntoIterator<Item = RadioOption>) -> Self {
        Self {
            options: options.into_iter().collect(),
            selected: None,
            disabled: false,
            on_change: None,
            style: StyleRefinement::default(),
        }
    }
    /// Đặt index đang chọn.
    /// 選択中インデックスを設定する。
    pub fn selected(mut self, selected: Option<usize>) -> Self {
        self.selected = selected;
        self
    }
    /// Bật/tắt disabled cho cả nhóm.
    /// グループ全体の無効状態を設定する。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Callback nhận index được chọn.
    /// 選択されたインデックスを受け取るコールバック。
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
}

impl Styled for UiRadioGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiRadioGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let selected = self.selected;
        let disabled = self.disabled;
        let on_change = self.on_change;
        let options = self.options;
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_8)
            .refine_style(&self.style)
            .children(options.into_iter().enumerate().map(move |(ix, option)| {
                let on_change = on_change.clone();
                let mut radio = Radio::new(option.id)
                    .with_size(UiSize::Medium.gpui())
                    .label(Text::from(option.label))
                    .checked(selected == Some(ix))
                    .disabled(disabled)
                    .text_size(tokens::FONT_SIZE_BODY);
                if let Some(on_change) = on_change {
                    radio = radio.on_change(move |next, window, cx| {
                        if *next {
                            on_change(ix, window, cx);
                        }
                    });
                }
                radio
            }))
    }
}
