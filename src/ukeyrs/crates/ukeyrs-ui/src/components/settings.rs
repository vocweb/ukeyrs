//! Component cài đặt dùng chung: SettingPage, SettingGroup, SettingItem.
//! 共通設定コンポーネント: SettingPage、SettingGroup、SettingItem。

use gpui_kit::component::StyledExt as _;
use gpui_kit::component::label::Label;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Rgba, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    TestSupportExt as _, Window, div, px,
};

use crate::assets::design_icon;
use crate::components::{ElementBuilder, UiCheckbox, UiInput, UiRadioGroup, UiSelect, UiSwitch};
use crate::tokens;

/// Trường nhập liệu nằm bên phải hoặc dưới tiêu đề một dòng cài đặt.
/// 設定行の右側または下に置く入力フィールド。
#[derive(Clone)]
pub enum SettingField {
    /// Công tắc.
    /// スイッチ。
    Switch(UiSwitch),
    /// Checkbox.
    /// チェックボックス。
    Checkbox(UiCheckbox),
    /// Nhóm radio.
    /// ラジオグループ。
    RadioGroup(UiRadioGroup),
    /// Ô nhập.
    /// 入力欄。
    Input(Box<UiInput>),
    /// Danh sách chọn.
    /// 選択リスト。
    Select(Box<UiSelect>),
    /// Nội dung tùy biến.
    /// カスタム内容。
    Custom(ElementBuilder),
}

impl SettingField {
    fn disabled(self, disabled: bool) -> Self {
        match self {
            Self::Switch(field) => Self::Switch(field.disabled(disabled)),
            Self::Checkbox(field) => Self::Checkbox(field.disabled(disabled)),
            Self::RadioGroup(field) => Self::RadioGroup(field.disabled(disabled)),
            Self::Input(field) => Self::Input(Box::new(field.disabled(disabled))),
            Self::Select(field) => Self::Select(Box::new(field.disabled(disabled))),
            Self::Custom(field) => Self::Custom(field),
        }
    }

    fn render(self, window: &mut Window, cx: &mut App) -> AnyElement {
        match self {
            Self::Switch(field) => field.into_any_element(),
            Self::Checkbox(field) => field.into_any_element(),
            Self::RadioGroup(field) => field.into_any_element(),
            Self::Input(field) => (*field).into_any_element(),
            Self::Select(field) => div()
                .w(px(150.))
                .flex_shrink_0()
                .child(*field)
                .into_any_element(),
            Self::Custom(render) => render(window, cx),
        }
    }
}

/// Một dòng cài đặt có tiêu đề, mô tả và trường nhập.
/// タイトル、説明、入力フィールドを持つ設定行。
#[derive(Clone, IntoElement)]
pub struct SettingItem {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    field: SettingField,
    vertical: bool,
    disabled: bool,
    leading: Option<(&'static str, Rgba)>,
    style: StyleRefinement,
}

impl SettingItem {
    /// Tạo dòng cài đặt.
    /// 設定行を生成する。
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        field: SettingField,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            field,
            vertical: false,
            disabled: false,
            leading: None,
            style: StyleRefinement::default(),
        }
    }
    /// Thêm ô icon 28x28 phía trước nhãn (trang Quyền riêng tư/Phím tắt).
    /// ラベル前に 28x28 アイコンタイルを追加する。
    pub fn leading_icon(mut self, icon: &'static str, tile_bg: Rgba) -> Self {
        self.leading = Some((icon, tile_bg));
        self
    }
    /// Đặt mô tả.
    /// 説明を設定する。
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// Bố trí trường dưới mô tả thay vì bên phải.
    /// フィールドを右ではなく説明の下に置く。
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
}

impl Styled for SettingItem {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SettingItem {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let disabled = self.disabled;
        let field = self.field.disabled(disabled).render(window, cx);
        let text = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(px(2.))
            .child(
                Label::new(self.title)
                    .text_size(tokens::FONT_SIZE_BODY)
                    .line_height(px(16.))
                    .text_color(tokens::FOREGROUND),
            )
            .when_some(self.description, |this, description| {
                this.child(
                    Label::new(description)
                        .text_size(tokens::FONT_SIZE_SMALL)
                        .line_height(px(16.))
                        .text_color(tokens::MUTED),
                )
            });
        let field = div()
            .flex()
            .items_center()
            .gap(tokens::SPACE_8)
            .flex_shrink_0()
            .child(field);
        let row = if self.vertical {
            div()
                .flex()
                .flex_col()
                .gap(tokens::SPACE_8)
                .child(text)
                .child(field)
        } else {
            div()
                .w_full()
                .min_h(px(24.))
                .flex()
                .items_center()
                .justify_between()
                .gap(tokens::SPACE_12)
                .when_some(self.leading, |this, (icon, tile_bg)| {
                    this.child(
                        div()
                            .size(px(28.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(7.))
                            .bg(tile_bg)
                            .flex_shrink_0()
                            .child(
                                design_icon(icon)
                                    .unwrap_or_default()
                                    .size(px(15.))
                                    .text_color(tokens::PRIMARY_FOREGROUND),
                            ),
                    )
                })
                .child(text)
                .child(field)
        };
        row.id(self.id)
            .test_support()
            .when(disabled, |this| this.opacity(tokens::DISABLED_OPACITY))
            .refine_style(&self.style)
    }
}

/// Nhóm cài đặt trong một thẻ nền group box.
/// グループボックス背景カード内の設定グループ。
#[derive(Clone, IntoElement)]
pub struct SettingGroup {
    id: ElementId,
    title: Option<SharedString>,
    description: Option<SharedString>,
    footnote: Option<SharedString>,
    items: Vec<SettingItem>,
    style: StyleRefinement,
}

impl SettingGroup {
    /// Tạo nhóm cài đặt.
    /// 設定グループを生成する。
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            description: None,
            footnote: None,
            items: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
    /// Đặt tiêu đề nhóm.
    /// グループタイトルを設定する。
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
    /// Đặt mô tả nhóm.
    /// グループ説明を設定する。
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// Thêm ghi chú dưới thẻ (12 px, màu muted).
    /// カード下に注記を追加する（12px・muted）。
    pub fn footnote(mut self, footnote: impl Into<SharedString>) -> Self {
        self.footnote = Some(footnote.into());
        self
    }
    /// Thêm một dòng.
    /// 行を追加する。
    pub fn item(mut self, item: SettingItem) -> Self {
        self.items.push(item);
        self
    }
    /// Thêm nhiều dòng.
    /// 複数行を追加する。
    pub fn items(mut self, items: impl IntoIterator<Item = SettingItem>) -> Self {
        self.items.extend(items);
        self
    }
}

impl Styled for SettingGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SettingGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let SettingGroup {
            id,
            title,
            description,
            footnote,
            items,
            style,
        } = self;
        let card = div()
            .id(id)
            .test_support()
            .flex()
            .flex_col()
            .w_full()
            .rounded(tokens::RADIUS_GROUP)
            .bg(tokens::GROUP_BOX_BG)
            .border_1()
            .border_color(tokens::BORDER)
            .children(items.into_iter().enumerate().map(|(ix, item)| {
                div()
                    .when(ix > 0, |this| {
                        this.border_t_1().border_color(tokens::BORDER)
                    })
                    .w_full()
                    .px(px(14.))
                    .py(px(10.))
                    .child(item)
            }));
        let mut root = div().flex().flex_col().gap(tokens::SPACE_8);
        if let Some(title) = title {
            let mut header = div()
                .flex()
                .flex_row()
                .items_center()
                .gap(tokens::SPACE_8)
                .px(px(2.))
                .child(
                    Label::new(title)
                        .text_size(tokens::FONT_SIZE_BODY)
                        .line_height(px(16.))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(tokens::FOREGROUND),
                );
            if let Some(description) = description {
                header = header.child(
                    Label::new(description)
                        .text_size(tokens::FONT_SIZE_SMALL)
                        .line_height(px(16.))
                        .text_color(tokens::MUTED),
                );
            }
            root = root.child(header);
        } else if let Some(description) = description {
            root = root.child(
                div().px(px(2.)).child(
                    Label::new(description)
                        .text_size(tokens::FONT_SIZE_SMALL)
                        .line_height(px(16.))
                        .text_color(tokens::MUTED),
                ),
            );
        }
        root = root.child(card);
        if let Some(footnote) = footnote {
            root = root.child(
                div().px(px(2.)).child(
                    Label::new(footnote)
                        .text_size(tokens::FONT_SIZE_SMALL)
                        .line_height(px(16.))
                        .text_color(tokens::MUTED),
                ),
            );
        }
        root.refine_style(&style)
    }
}

/// Trang cài đặt gồm header 52 px và các nhóm cuộn được.
/// 52 px ヘッダーとスクロール可能な設定グループからなる設定ページ。
#[derive(Clone, IntoElement)]
pub struct SettingPage {
    id: ElementId,
    title: SharedString,
    description: Option<SharedString>,
    groups: Vec<SettingGroup>,
    style: StyleRefinement,
}

impl SettingPage {
    /// Tạo trang cài đặt.
    /// 設定ページを生成する。
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            description: None,
            groups: Vec::new(),
            style: StyleRefinement::default(),
        }
    }
    /// Đặt mô tả trang.
    /// ページ説明を設定する。
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
    /// Thêm nhóm cài đặt.
    /// 設定グループを追加する。
    pub fn group(mut self, group: SettingGroup) -> Self {
        self.groups.push(group);
        self
    }
    /// Thêm nhiều nhóm.
    /// 複数グループを追加する。
    pub fn groups(mut self, groups: impl IntoIterator<Item = SettingGroup>) -> Self {
        self.groups.extend(groups);
        self
    }
}

impl Styled for SettingPage {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for SettingPage {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .test_support()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .child(
                div()
                    .h(tokens::SETTINGS_HEADER_HEIGHT)
                    .flex_shrink_0()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px(tokens::SPACE_24)
                    .border_b_1()
                    .border_color(tokens::BORDER)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(2.))
                            .child(
                                Label::new(self.title)
                                    .text_size(tokens::FONT_SIZE_TITLE)
                                    .font_weight(gpui_kit::FontWeight::SEMIBOLD),
                            )
                            .when_some(self.description, |this, description| {
                                this.child(
                                    Label::new(description)
                                        .text_size(tokens::FONT_SIZE_SMALL)
                                        .text_color(tokens::MUTED),
                                )
                            }),
                    )
                    .child(
                        Label::new("")
                            .text_size(tokens::FONT_SIZE_SMALL)
                            .text_color(tokens::MUTED),
                    ),
            )
            .child(
                div()
                    .id("settings-content")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p(px(0.))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(tokens::SPACE_20)
                            .px(tokens::SPACE_24)
                            .pt(tokens::SPACE_16)
                            .pb(tokens::SPACE_24)
                            .children(self.groups),
                    ),
            )
            .refine_style(&self.style)
    }
}
