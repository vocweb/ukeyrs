//! Gallery component tương tác cho kiểm chứng thủ công và ảnh parity.
//! 手動検証と画像パリティ用の対話型コンポーネントギャラリー。

extern crate gpui_kit as gpui;

use gpui_kit::{App, AppContext as _, Bounds, TaskExt as _, WindowBounds, WindowOptions, px, size};
use ukeyrs_ui::assets::AppAssets;
use ukeyrs_ui::gallery::GalleryView;

fn main() {
    gpui_kit::application()
        .with_assets(AppAssets)
        .run(|cx: &mut App| {
            ukeyrs_ui::init(cx);
            #[cfg(feature = "driver")]
            cx.set_reduce_motion(true);
            #[cfg(feature = "driver")]
            if let Some(section) = std::env::var("UKEYRS_GALLERY_SECTION")
                .ok()
                .and_then(|name| ukeyrs_ui::parity::ParitySection::from_name(&name))
            {
                let (width, height) = section.size();
                let options = WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(width), px(height)),
                        cx,
                    ))),
                    ..Default::default()
                };
                gpui_kit::open_window(options, cx, move |window, cx| {
                    cx.new(|cx| ukeyrs_ui::parity::ParityView::new(window, cx, section))
                })
                .detach_and_log_err(cx);
                return;
            }
            let bounds = Bounds::centered(None, size(px(1280.), px(860.)), cx);
            let options = WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            };
            gpui_kit::open_window(options, cx, |window, cx| {
                cx.new(|cx| GalleryView::new(window, cx))
            })
            .detach_and_log_err(cx);
        });
}
