//! Gallery xác minh token theme trên nền cửa sổ thật.
//! 実ウィンドウ上でテーマトークンを確認するギャラリー。

extern crate gpui_kit as gpui;

use gpui_kit::component::Theme;
use gpui_kit::component::label::Label;
use gpui_kit::{
    App, AppContext as _, Bounds, Context, IntoElement, ParentElement as _, Render, Styled,
    TaskExt as _, Window, WindowBounds, WindowOptions, div, px, size,
};
use ukeyrs_ui::{assets, theme, tokens};

struct ThemeGallery;

impl Render for ThemeGallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let _t = Theme::global(cx);
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(tokens::WINDOW_BG)
            .text_color(tokens::FOREGROUND)
            .child(
                div()
                    .h(tokens::TITLE_BAR_HEIGHT)
                    .flex()
                    .items_center()
                    .px(tokens::SPACE_16)
                    .bg(tokens::TITLE_BAR)
                    .border_b_1()
                    .border_color(tokens::BORDER)
                    .child(Label::new("UKeyRs · Foundations").text_color(tokens::PRIMARY)),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(
                        div()
                            .w(tokens::SIDEBAR_WIDTH)
                            .h_full()
                            .p(tokens::SPACE_16)
                            .bg(tokens::SIDEBAR_BG)
                            .border_r_1()
                            .border_color(tokens::BORDER)
                            .child(
                                Label::new("Sidebar #252528")
                                    .text_size(tokens::FONT_SIZE_BODY)
                                    .text_color(tokens::SECTION_LABEL),
                            ),
                    )
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .p(tokens::SPACE_24)
                            .flex()
                            .flex_col()
                            .gap(tokens::SPACE_12)
                            .child(
                                div()
                                    .p(tokens::SPACE_16)
                                    .rounded(tokens::RADIUS_GROUP)
                                    .bg(tokens::GROUP_BOX_BG)
                                    .border_1()
                                    .border_color(tokens::BORDER)
                                    .child(
                                        Label::new("Group box #2A2A2D")
                                            .text_size(tokens::FONT_SIZE_BODY),
                                    ),
                            )
                            .child(
                                div()
                                    .h(tokens::CONTROL_HEIGHT_MD)
                                    .px(tokens::SPACE_12)
                                    .flex()
                                    .items_center()
                                    .rounded(tokens::RADIUS_CONTROL)
                                    .bg(tokens::INPUT_BG)
                                    .border_1()
                                    .border_color(tokens::INPUT_BORDER)
                                    .child(
                                        Label::new("Input #1A1A1C / #4A4A4E")
                                            .text_size(tokens::FONT_SIZE_BODY),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .gap(tokens::SPACE_8)
                                    .child(
                                        div()
                                            .h(tokens::CONTROL_HEIGHT_MD)
                                            .px(tokens::SPACE_12)
                                            .flex()
                                            .items_center()
                                            .rounded(tokens::RADIUS_CONTROL)
                                            .bg(tokens::PRIMARY)
                                            .text_color(tokens::PRIMARY_FOREGROUND)
                                            .child(
                                                Label::new("Primary")
                                                    .text_size(tokens::FONT_SIZE_BODY),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .h(tokens::CONTROL_HEIGHT_MD)
                                            .px(tokens::SPACE_12)
                                            .flex()
                                            .items_center()
                                            .rounded(tokens::RADIUS_CONTROL)
                                            .bg(tokens::SECONDARY_BG)
                                            .border_1()
                                            .border_color(tokens::SUBTLE_BORDER)
                                            .child(
                                                Label::new("Secondary")
                                                    .text_size(tokens::FONT_SIZE_BODY),
                                            ),
                                    ),
                            )
                            .child(
                                Label::new("Muted #A1A1A6 · 12px")
                                    .text_size(tokens::FONT_SIZE_SMALL)
                                    .text_color(tokens::MUTED),
                            ),
                    ),
            )
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx: &mut App| {
            let _ = assets::INTER_FONT_SHA256;
            ukeyrs_ui::init(cx);
            let bounds = Bounds::centered(None, size(px(900.), px(600.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| ThemeGallery))
                .detach_and_log_err(cx);
            let _ = theme::THEME_NAME;
            let _ = tokens::FOCUS_RING;
        });
}
