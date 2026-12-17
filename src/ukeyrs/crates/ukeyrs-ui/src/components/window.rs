//! Khung cửa sổ dùng chung: TitleBar + Sidebar + content + StatusBar.
//! TitleBar、Sidebar、内容、StatusBar をまとめる共通ウィンドウ枠。

use gpui_kit::component::StyledExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, App, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    RenderOnce, SharedString, StyleRefinement, Styled, Window,
};

use crate::components::AppTitleBar;
use crate::tokens;

/// Khung ứng dụng với các slot trực tiếp; dựng lại mỗi frame.
/// 各フレームで再構築する直接スロット方式のアプリ枠。
#[derive(IntoElement)]
pub struct AppShell {
    id: ElementId,
    title: Option<SharedString>,
    show_window_controls: bool,
    sidebar: Option<AnyElement>,
    content: Option<AnyElement>,
    status_bar: Option<AnyElement>,
    style: StyleRefinement,
}

impl AppShell {
    /// Tạo khung rỗng với id ổn định.
    /// 安定 ID 付きの空の枠を生成する。
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            show_window_controls: true,
            sidebar: None,
            content: None,
            status_bar: None,
            style: StyleRefinement::default(),
        }
    }
    /// Đặt tiêu đề cửa sổ và hiện TitleBar 40 px.
    /// ウィンドウタイトルを設定し 40 px TitleBar を表示する。
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }
    /// Đặt hiển thị control cửa sổ không phải macOS.
    /// macOS 以外のウィンドウ操作表示を設定する。
    pub fn window_controls(mut self, show: bool) -> Self {
        self.show_window_controls = show;
        self
    }
    /// Đặt sidebar.
    /// サイドバーを設定する。
    pub fn sidebar(mut self, sidebar: impl IntoElement) -> Self {
        self.sidebar = Some(sidebar.into_any_element());
        self
    }
    /// Đặt nội dung chính.
    /// メイン内容を設定する。
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
    /// Đặt thanh trạng thái dưới cùng.
    /// 最下部ステータスバーを設定する。
    pub fn status_bar(mut self, status_bar: impl IntoElement) -> Self {
        self.status_bar = Some(status_bar.into_any_element());
        self
    }
}

impl Styled for AppShell {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AppShell {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut root = gpui_kit::div()
            .id(self.id)
            .tab_group()
            .size_full()
            .flex()
            .flex_col()
            .min_h_0()
            .overflow_hidden()
            .rounded(tokens::RADIUS_WINDOW)
            .border_1()
            .border_color(tokens::BORDER)
            .bg(tokens::WINDOW_BG)
            .text_color(tokens::FOREGROUND);
        if let Some(title) = self.title {
            root = root.child(AppTitleBar::new(title).window_controls(self.show_window_controls));
        }
        let body = if let Some(sidebar) = self.sidebar {
            let mut body = gpui_kit::div()
                .flex()
                .flex_1()
                .min_h_0()
                .w_full()
                .child(sidebar);
            if let Some(content) = self.content {
                body = body.child(
                    gpui_kit::div()
                        .flex_1()
                        .min_w_0()
                        .min_h_0()
                        .flex()
                        .flex_col()
                        .child(content),
                );
            }
            body
        } else {
            gpui_kit::div()
                .flex()
                .flex_1()
                .min_h_0()
                .w_full()
                .flex_col()
                .when_some(self.content, |this, content| this.child(content))
        };
        root = root.child(body);
        if let Some(status) = self.status_bar {
            root = root.child(status);
        }
        root.refine_style(&self.style)
    }
}

/// Tiện ích tạo shell một vùng nội dung.
/// 単一内容領域の枠を作るユーティリティ。
pub fn shell_with_content(title: Option<SharedString>, content: impl IntoElement) -> AppShell {
    let mut shell = AppShell::new("app-shell").content(content);
    if let Some(title) = title {
        shell = shell.title(title);
    }
    shell
}
