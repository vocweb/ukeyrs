//! Ô nhập và Input group dùng token nền/viền Foundations.
//! Foundations の背景／枠トークンを使う入力欄と Input グループ。

use std::rc::Rc;

use gpui_kit::component::input::{
    Input, InputGroup, InputGroupAddon, InputGroupAddonAlignment, InputGroupText, InputState,
};
use gpui_kit::component::{Icon, Sizable as _, StyledExt as _};
use gpui_kit::{
    App, AppContext as _, ElementId, Entity, IntoElement, ParentElement as _, RenderOnce,
    SharedString, StyleRefinement, Styled, Window, px,
};

use crate::components::UiSize;
use crate::tokens;

/// Tạo `InputState` mới với placeholder đã đặt.
/// プレースホルダー設定済みの新しい `InputState` を生成する。
pub fn new_input_state(
    window: &mut Window,
    cx: &mut App,
    placeholder: impl Into<SharedString>,
) -> Entity<InputState> {
    let placeholder = placeholder.into();
    cx.new(|cx| InputState::new(window, cx).placeholder(placeholder))
}

/// Ô nhập một dòng 26/28 px.
/// 26／28 px の単一行入力欄。
#[derive(Clone, IntoElement)]
pub struct UiInput {
    id: ElementId,
    state: Entity<InputState>,
    size: UiSize,
    disabled: bool,
    cleanable: bool,
    focus_bordered: bool,
    aria_label: Option<SharedString>,
    prefix: Option<Icon>,
    suffix: Option<Icon>,
    style: StyleRefinement,
}

impl UiInput {
    /// Tạo wrapper quanh state của GPUI Kit.
    /// GPUI Kit の state を包むラッパーを生成する。
    pub fn new(id: impl Into<ElementId>, state: Entity<InputState>) -> Self {
        Self {
            id: id.into(),
            state,
            size: UiSize::Medium,
            disabled: false,
            cleanable: false,
            focus_bordered: true,
            aria_label: None,
            prefix: None,
            suffix: None,
            style: StyleRefinement::default(),
        }
    }
    /// Đặt kích thước.
    /// サイズを設定する。
    pub fn size(mut self, size: UiSize) -> Self {
        self.size = size;
        self
    }
    /// Bật/tắt disabled.
    /// 無効状態を設定する。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Bật/tắt viền focus của ô nhập.
    /// 入力欄のフォーカス枠を設定する。
    pub fn focus_bordered(mut self, focus_bordered: bool) -> Self {
        self.focus_bordered = focus_bordered;
        self
    }
    /// Hiện nút xóa nội dung.
    /// クリアボタンを表示する。
    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.cleanable = cleanable;
        self
    }
    /// Đặt tên trợ năng.
    /// アクセシブル名を設定する。
    pub fn aria_label(mut self, label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(label.into());
        self
    }
    /// Thêm icon trước nội dung (như ô tìm kiếm).
    /// 内容の前にアイコンを追加する（検索欄など）。
    pub fn prefix(mut self, icon: Icon) -> Self {
        self.prefix = Some(icon);
        self
    }
    /// Thêm icon sau nội dung.
    /// 内容の後にアイコンを追加する。
    pub fn suffix(mut self, icon: Icon) -> Self {
        self.suffix = Some(icon);
        self
    }
}

impl Styled for UiInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiInput {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let input = Input::new(&self.state)
            .id(self.id)
            .with_size(UiSize::Small.gpui())
            .disabled(self.disabled)
            .cleanable(self.cleanable)
            .bordered(true)
            .focus_bordered(self.focus_bordered)
            .px(px(8.))
            .rounded(tokens::RADIUS_CONTROL)
            .bg(tokens::INPUT_BG)
            .border_1()
            .border_color(tokens::INPUT_BORDER)
            .text_size(tokens::FONT_SIZE_BODY)
            .text_color(tokens::FOREGROUND);
        let mut input = gpui_kit::Styled::h(input, self.size.height());
        if let Some(label) = self.aria_label {
            input = input.aria_label(label);
        }
        if let Some(prefix) = self.prefix {
            input = input.prefix(prefix);
        }
        if let Some(suffix) = self.suffix {
            input = input.suffix(suffix);
        }
        input.refine_style(&self.style)
    }
}

/// Input group với một addon văn bản ở cuối (hoặc đầu).
/// 末尾（または先頭）にテキストアドオンを持つ Input グループ。
#[derive(Clone, IntoElement)]
pub struct UiInputGroup {
    id: ElementId,
    state: Entity<InputState>,
    addon: Option<SharedString>,
    addon_leading: bool,
    disabled: bool,
    invalid: bool,
    style: StyleRefinement,
}

impl UiInputGroup {
    /// Tạo group quanh state.
    /// State を包むグループを生成する。
    pub fn new(id: impl Into<ElementId>, state: Entity<InputState>) -> Self {
        Self {
            id: id.into(),
            state,
            addon: None,
            addon_leading: false,
            disabled: false,
            invalid: false,
            style: StyleRefinement::default(),
        }
    }
    /// Thêm addon văn bản ở cuối.
    /// 末尾にテキストアドオンを追加する。
    pub fn addon(mut self, addon: impl Into<SharedString>) -> Self {
        self.addon = Some(addon.into());
        self
    }
    /// Thêm addon văn bản ở đầu.
    /// 先頭にテキストアドオンを追加する。
    pub fn leading_addon(mut self, addon: impl Into<SharedString>) -> Self {
        self.addon = Some(addon.into());
        self.addon_leading = true;
        self
    }
    /// Bật/tắt disabled.
    /// 無効状態を設定する。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Hiển thị trạng thái không hợp lệ.
    /// 無効入力状態を表示する。
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl Styled for UiInputGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiInputGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let input = Input::new(&self.state)
            .with_size(UiSize::Small.gpui())
            .disabled(self.disabled)
            .bordered(false)
            .appearance(false)
            .px(px(8.))
            .text_size(tokens::FONT_SIZE_BODY)
            .text_color(tokens::FOREGROUND);
        let input = gpui_kit::Styled::h(input, tokens::CONTROL_HEIGHT_MD);
        let mut group = InputGroup::new(self.id)
            .input(input)
            .disabled(self.disabled)
            .invalid(self.invalid)
            .h(tokens::CONTROL_HEIGHT_MD)
            .rounded(tokens::RADIUS_CONTROL)
            .bg(tokens::INPUT_BG)
            .border_1()
            .border_color(if self.invalid {
                tokens::DANGER_FG
            } else {
                tokens::INPUT_BORDER
            });
        if let Some(addon) = self.addon {
            let alignment = if self.addon_leading {
                InputGroupAddonAlignment::InlineStart
            } else {
                InputGroupAddonAlignment::InlineEnd
            };
            group = group.addon(
                InputGroupAddon::new(("addon", 0usize))
                    .align(alignment)
                    .child(InputGroupText::new().child(addon)),
            );
        }
        group.refine_style(&self.style)
    }
}

// Callback type alias giữ chỗ cho API mở rộng của Input group.
// Input グループ拡張 API 用のコールバック型別名。
#[allow(dead_code)]
type InputHandler = Rc<dyn Fn(&mut Window, &mut App)>;
