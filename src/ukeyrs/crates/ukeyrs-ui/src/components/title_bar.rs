//! Thanh tiêu đề 40 px trên TitleBar GPUI Kit, không gradient.
//! グラデーションなしの 40 px タイトルバー。GPUI Kit TitleBar を使用。

use gpui_kit::component::StyledExt as _;
use gpui_kit::component::TitleBar;
use gpui_kit::component::label::Label;
use gpui_kit::{
    App, ClickEvent, IntoElement, ParentElement as _, RenderOnce, SharedString, StyleRefinement,
    Styled, Window, px,
};

use crate::components::ClickHandler;
use crate::tokens;

/// Thanh tiêu đề ứng dụng dùng native traffic lights trên macOS.
/// macOS ではネイティブ信号機を使うアプリタイトルバー。
#[derive(Clone, IntoElement)]
pub struct AppTitleBar {
    title: SharedString,
    window_controls: bool,
    on_close_window: Option<ClickHandler>,
    style: StyleRefinement,
}

impl AppTitleBar {
    /// Tạo thanh tiêu đề.
    /// タイトルバーを生成する。
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            window_controls: true,
            on_close_window: None,
            style: StyleRefinement::default(),
        }
    }
    /// Hiện/ẩn control cửa sổ trên Windows/Linux; macOS do hệ thống vẽ.
    /// Windows/Linux のウィンドウ操作を表示／非表示にする。macOS は OS が描画する。
    pub fn window_controls(mut self, show: bool) -> Self {
        self.window_controls = show;
        self
    }
    /// Callback khi bấm nút đóng trên Linux.
    /// Linux の閉じるボタン押下時コールバック。
    pub fn on_close_window(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close_window = Some(std::rc::Rc::new(handler));
        self
    }
}

impl Styled for AppTitleBar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for AppTitleBar {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let mut bar = TitleBar::new()
            .window_controls(self.window_controls)
            .child(
                div_center().child(
                    Label::new(self.title)
                        .text_size(tokens::FONT_SIZE_BODY)
                        .line_height(px(16.))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD),
                ),
            )
            .h(px(40.))
            .border_b_0()
            .bg(tokens::TITLE_BAR)
            .text_color(tokens::FOREGROUND);
        if cfg!(target_os = "macos") {
            // オラクルではタイトルをウィンドウ全幅で中央揃えにする。
            // Oracle căn giữa tiêu đề theo toàn bộ chiều rộng cửa sổ.
            bar = bar.pl(px(0.));
        }
        if let Some(on_close) = self.on_close_window {
            bar = bar.on_close_window(move |event, window, cx| on_close(event, window, cx));
        }
        // TitleBar の内側ボーダーは高さに含まれるため、外側で 40px + 1px の区切りを作る。
        // Border trong TitleBar bị tính vào chiều cao nên tạo đường phân cách 40px + 1px ở ngoài.
        gpui_kit::div()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .w_full()
            .h(px(41.))
            .border_b_1()
            .border_color(tokens::BORDER)
            .child(bar.refine_style(&self.style))
    }
}

fn div_center() -> gpui_kit::Div {
    gpui_kit::div()
        .flex()
        .flex_1()
        .w_full()
        .justify_center()
        .items_center()
}
