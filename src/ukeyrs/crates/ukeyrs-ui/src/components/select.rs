//! Danh sách chọn dùng Select/SearchableVec của GPUI Kit với kích thước design.
//! デザイン寸法で GPUI Kit の Select／SearchableVec を使う選択リスト。

use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::{Select, SelectState};
use gpui_kit::component::{IndexPath, Sizable as _, StyledExt as _};
use gpui_kit::{
    App, AppContext as _, ElementId, Entity, IntoElement, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, px,
};

use crate::assets::design_icon;
use crate::components::UiSize;
use crate::tokens;

/// Kiểu state chọn một giá trị văn bản.
/// 単一テキスト値選択の state 型。
pub type UiSelectState = SelectState<SearchableVec<SharedString>>;

/// Tạo state chọn từ danh sách và index đang chọn.
/// 一覧と選択中インデックスから選択 state を生成する。
pub fn new_select_state(
    items: impl IntoIterator<Item = SharedString>,
    selected: Option<usize>,
    window: &mut Window,
    cx: &mut App,
) -> Entity<UiSelectState> {
    let items: Vec<SharedString> = items.into_iter().collect();
    cx.new(|cx| {
        SelectState::new(
            SearchableVec::new(items),
            selected.map(|ix| IndexPath::default().row(ix)),
            window,
            cx,
        )
    })
}

/// Wrapper Select/Dropdown có chiều cao 24 px và nền phụ.
/// 高さ 24 px・セカンダリ背景の Select／ドロップダウンラッパー。
#[derive(Clone, IntoElement)]
pub struct UiSelect {
    id: ElementId,
    state: Entity<UiSelectState>,
    placeholder: Option<SharedString>,
    accessibility_label: Option<SharedString>,
    disabled: bool,
    cleanable: bool,
    size: UiSize,
    style: StyleRefinement,
}

impl UiSelect {
    /// Tạo wrapper quanh state chọn.
    /// 選択 state を包むラッパーを生成する。
    pub fn new(id: impl Into<ElementId>, state: Entity<UiSelectState>) -> Self {
        Self {
            id: id.into(),
            state,
            placeholder: None,
            accessibility_label: None,
            disabled: false,
            cleanable: false,
            size: UiSize::Small,
            style: StyleRefinement::default(),
        }
    }
    /// Đặt placeholder khi chưa chọn.
    /// 未選択時のプレースホルダーを設定する。
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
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
    /// Cho phép xóa nhanh lựa chọn.
    /// 選択のクイッククリアを許可する。
    pub fn cleanable(mut self, cleanable: bool) -> Self {
        self.cleanable = cleanable;
        self
    }
    /// Đặt kích thước.
    /// サイズを設定する。
    pub fn size(mut self, size: UiSize) -> Self {
        self.size = size;
        self
    }
}

impl Styled for UiSelect {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiSelect {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut select = Select::new(&self.state)
            .id(self.id)
            .with_size(UiSize::Small.gpui())
            .disabled(self.disabled)
            .cleanable(self.cleanable)
            .appearance(true)
            .h(self.size.height())
            .px(px(10.))
            .rounded(tokens::RADIUS_CONTROL)
            .bg(tokens::SECONDARY_BG)
            .border_1()
            .border_color(tokens::SUBTLE_BORDER)
            .text_size(tokens::FONT_SIZE_BODY)
            .text_color(tokens::FOREGROUND)
            .icon(design_icon("chevrons-up-down").unwrap_or_default());
        if let Some(placeholder) = self.placeholder {
            select = select.placeholder(placeholder);
        }
        if let Some(label) = self.accessibility_label {
            select = select.accessibility_label(label);
        }
        select.refine_style(&self.style)
    }
}
