//! Mở cửa sổ ứng dụng theo kích thước oracle với TitleBar trong suốt.
//! オラクル寸法と透明タイトルバーでアプリウィンドウを開く。

use gpui_kit::component::TitleBar;
use gpui_kit::{
    AnyWindowHandle, App, Bounds, Entity, Pixels, Render, Task, Window, WindowBounds, point, px,
    size,
};

use crate::tokens::WindowPreset;

/// Tùy chọn mở cửa sổ ứng dụng.
/// アプリウィンドウを開くためのオプション。
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppWindowOptions {
    /// Preset kích thước từ oracle.
    /// オラクル由来のサイズプリセット。
    pub preset: WindowPreset,
    /// Tiêu đề cửa sổ native.
    /// ネイティブウィンドウタイトル。
    pub title: String,
}

impl AppWindowOptions {
    /// Tạo tùy chọn với preset và tiêu đề.
    /// プリセットとタイトルでオプションを生成する。
    pub fn new(preset: WindowPreset, title: impl Into<String>) -> Self {
        Self {
            preset,
            title: title.into(),
        }
    }
}

/// Mở cửa sổ với kích thước oracle và titlebar native trong suốt.
/// オラクル寸法・透明ネイティブタイトルバーでウィンドウを開く。
pub fn open_app_window<V: Render>(
    options: AppWindowOptions,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) -> Task<gpui_kit::Result<(AnyWindowHandle, Entity<V>)>> {
    let (width, height) = options.preset.size();
    open_sized_window(width, height, &options.title, cx, build)
}

/// Mở cửa sổ với kích thước pixel tùy ý và titlebar trong suốt.
/// 任意ピクセル寸法・透明タイトルバーでウィンドウを開く。
pub fn open_sized_window<V: Render>(
    width: Pixels,
    height: Pixels,
    title: &str,
    cx: &mut App,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) -> Task<gpui_kit::Result<(AnyWindowHandle, Entity<V>)>> {
    let bounds = Bounds::centered(None, size(width, height), cx);
    let mut window_options = TitleBar::window_options();
    window_options.window_bounds = Some(WindowBounds::Windowed(bounds));
    window_options.window_min_size = Some(size(width, height));
    window_options.titlebar = Some(gpui_kit::TitlebarOptions {
        title: Some(title.to_string().into()),
        appears_transparent: !cfg!(windows),
        traffic_light_position: cfg!(target_os = "macos").then(|| point(px(14.), px(13.))),
    });
    gpui_kit::open_window(window_options, cx, build)
}
