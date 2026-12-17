//! Sidebar theo token Foundations cho Settings và Onboarding.
//! Settings と Onboarding 用の Foundations トークン準拠サイドバー。

use std::rc::Rc;

use gpui_kit::component::StyledExt as _;
use gpui_kit::component::input::InputState;
use gpui_kit::component::label::Label;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ClickEvent, ElementId, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, Role, SharedString, StatefulInteractiveElement as _, StyleRefinement, Styled,
    TestSupportExt as _, Window, div, px,
};

use crate::assets;
use crate::components::{ClickHandler, ElementBuilder};
use crate::components::{UiInput, UiSize};
use crate::tokens;

/// Một mục điều hướng trong sidebar.
/// サイドバーのナビゲーション項目。
#[derive(Clone)]
pub struct SidebarNavItem {
    id: ElementId,
    label: SharedString,
    icon: Option<gpui_kit::component::Icon>,
    icon_tile: Option<gpui_kit::Rgba>,
    active: bool,
    on_click: Option<ClickHandler>,
}

impl SidebarNavItem {
    /// Tạo mục điều hướng.
    /// ナビゲーション項目を生成する。
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            icon_tile: None,
            active: false,
            on_click: None,
        }
    }
    /// Đặt icon cho mục.
    /// 項目アイコンを設定する。
    pub fn icon(mut self, icon: impl Into<gpui_kit::component::Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }
    /// Đánh dấu mục đang hoạt động.
    /// 項目をアクティブにする。
    /// Gắn màu nền ô icon 20x20 cho mục sidebar.
    /// サイドバー項目に 20x20 アイコンタイルの背景色を付ける。
    pub fn icon_tile(mut self, color: gpui_kit::Rgba) -> Self {
        self.icon_tile = Some(color);
        self
    }
    /// Đánh dấu mục đang hoạt động.
    /// 項目をアクティブにする。
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }
    /// Đăng ký callback khi bấm.
    /// クリック時のコールバックを登録する。
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

/// Nhóm mục điều hướng có nhãn 11 px.
/// 11 px ラベル付きのナビゲーショングループ。
#[derive(Clone)]
pub struct SidebarSection {
    label: SharedString,
    items: Vec<SidebarNavItem>,
}

impl SidebarSection {
    /// Tạo nhóm mục.
    /// 項目グループを生成する。
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            items: Vec::new(),
        }
    }
    /// Thêm một mục.
    /// 項目を追加する。
    pub fn item(mut self, item: SidebarNavItem) -> Self {
        self.items.push(item);
        self
    }
    /// Thêm nhiều mục.
    /// 複数項目を追加する。
    pub fn items(mut self, items: impl IntoIterator<Item = SidebarNavItem>) -> Self {
        self.items.extend(items);
        self
    }
}

/// Sidebar ứng dụng có header thương hiệu, tìm kiếm và các nhóm.
/// ブランドヘッダー、検索、グループを持つアプリサイドバー。
#[derive(Clone, IntoElement)]
pub struct AppSidebar {
    id: ElementId,
    width: gpui_kit::Pixels,
    brand: Option<SharedString>,
    search: Option<Entity<InputState>>,
    sections: Vec<SidebarSection>,
    footer: Option<ElementBuilder>,
    style: StyleRefinement,
}

impl AppSidebar {
    /// Tạo sidebar với chiều rộng mong muốn.
    /// 指定幅のサイドバーを生成する。
    pub fn new(id: impl Into<ElementId>, width: impl Into<gpui_kit::Pixels>) -> Self {
        Self {
            id: id.into(),
            width: width.into(),
            brand: None,
            search: None,
            sections: Vec::new(),
            footer: None,
            style: StyleRefinement::default(),
        }
    }
    /// Đặt tên thương hiệu ở đầu sidebar.
    /// サイドバー先頭のブランド名を設定する。
    pub fn brand(mut self, brand: impl Into<SharedString>) -> Self {
        self.brand = Some(brand.into());
        self
    }
    /// Đặt state ô tìm kiếm.
    /// 検索入力の state を設定する。
    pub fn search(mut self, state: Entity<InputState>) -> Self {
        self.search = Some(state);
        self
    }
    /// Thêm nhóm điều hướng.
    /// ナビゲーショングループを追加する。
    pub fn section(mut self, section: SidebarSection) -> Self {
        self.sections.push(section);
        self
    }
    /// Đặt footer tùy biến.
    /// カスタムフッターを設定する。
    pub fn footer(
        mut self,
        footer: impl Fn(&mut Window, &mut App) -> gpui_kit::AnyElement + 'static,
    ) -> Self {
        self.footer = Some(Rc::new(footer));
        self
    }
}

impl Styled for AppSidebar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AppSidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut root = div()
            .id(self.id)
            .test_support()
            .role(Role::Navigation)
            .w(self.width)
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .bg(tokens::SIDEBAR_BG_BLENDED)
            .border_r_1()
            .border_color(tokens::HAIRLINE)
            .px(px(10.));
        let has_brand = self.brand.is_some();
        if let Some(brand) = self.brand {
            root = root.child(
                div()
                    .h(px(52.))
                    .flex()
                    .items_center()
                    .gap(tokens::SPACE_8)
                    .pl(px(6.))
                    .child(
                        assets::design_icon("settings-2")
                            .unwrap_or_default()
                            .size(px(18.))
                            .text_color(tokens::PRIMARY_FOREGROUND),
                    )
                    .child(
                        Label::new(brand)
                            .text_size(tokens::FONT_SIZE_BODY)
                            .font_weight(gpui_kit::FontWeight::SEMIBOLD),
                    ),
            );
        }
        if !has_brand {
            // Chừa chỗ cho đèn giao thông native của cửa sổ.
            // ウィンドウのネイティブ信号機用の余白。
            root = root.child(div().h(px(52.)).w_full().flex_shrink_0());
        }
        if let Some(search) = self.search {
            root = root.child(
                UiInput::new("sidebar-search", search)
                    .size(UiSize::Large)
                    .w_full()
                    .prefix(
                        gpui_kit::component::Icon::default()
                            .path(assets::icon_asset_path("search"))
                            .size(px(14.))
                            .text_color(tokens::MUTED),
                    ),
            );
        }
        root = root.child(
            div()
                .id("sidebar-scroll")
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .pt(px(6.))
                .children(self.sections.into_iter().map(|section| {
                    div()
                        .flex()
                        .flex_col()
                        .pb(px(2.))
                        .when(!section.label.is_empty(), |this| {
                            this.child(
                                div().px(px(8.)).pt(px(14.)).pb(px(4.)).child(
                                    Label::new(section.label)
                                        .text_size(tokens::FONT_SIZE_CAPTION)
                                        .line_height(px(14.))
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                        .text_color(tokens::SECTION_LABEL),
                                ),
                            )
                        })
                        .children(section.items.into_iter().map(|item| {
                            let active = item.active;
                            let on_click = item.on_click;
                            let icon_tile = item.icon_tile;
                            let icon = item.icon;
                            let mut row = div()
                                .id(item.id)
                                .test_support()
                                .role(Role::Button)
                                .aria_label(item.label.clone())
                                .h(tokens::SIDEBAR_ITEM_HEIGHT)
                                .px(px(8.))
                                .flex()
                                .items_center()
                                .gap(tokens::SPACE_8)
                                .rounded(tokens::RADIUS_CONTROL)
                                .text_size(tokens::FONT_SIZE_BODY)
                                .text_color(if active {
                                    tokens::PRIMARY_FOREGROUND
                                } else {
                                    tokens::FOREGROUND
                                })
                                .when(active, |this| this.bg(tokens::PRIMARY))
                                .when_some(icon, |this, icon| {
                                    if let Some(tile) = icon_tile {
                                        this.child(
                                            div()
                                                .size(px(20.))
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .rounded(px(5.))
                                                .bg(tile)
                                                .flex_shrink_0()
                                                .child(
                                                    icon.size(px(13.))
                                                        .text_color(tokens::PRIMARY_FOREGROUND),
                                                ),
                                        )
                                    } else {
                                        this.child(icon)
                                    }
                                });
                            row = row.child(
                                Label::new(item.label)
                                    .text_size(tokens::FONT_SIZE_BODY)
                                    .line_height(px(16.)),
                            );
                            if let Some(on_click) = on_click {
                                row = row.on_click(move |event, window, cx| {
                                    on_click(event, window, cx);
                                });
                            }
                            row
                        }))
                })),
        );
        if let Some(footer) = self.footer {
            root = root.child(
                div()
                    .flex_shrink_0()
                    .py(px(12.))
                    .px(px(8.))
                    .child(footer(window, cx)),
            );
        }
        root.refine_style(&self.style)
    }
}
