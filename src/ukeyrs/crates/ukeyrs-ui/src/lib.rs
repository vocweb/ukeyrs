//! Bộ thành phần giao diện dùng chung của UKeyRs.
//! UKeyRs の共通 UI コンポーネント。

extern crate gpui_kit as gpui;

rust_i18n::i18n!("locales", fallback = "vi");

pub mod app;
pub mod assets;
#[cfg(feature = "driver")]
pub mod capture;
pub mod components;
pub mod gallery;
pub mod i18n;
#[cfg(feature = "driver")]
pub mod parity;
pub mod platform;
pub mod routes;
pub mod theme;
pub mod tokens;
pub mod views;
pub mod window;
pub mod windows;

/// Khởi tạo locale, font, GPUI Kit và theme UKeyRs đúng thứ tự.
/// ロケール、フォント、GPUI Kit、UKeyRs テーマを正しい順で初期化する。
pub fn init(cx: &mut gpui_kit::App) {
    i18n::init(cx);
    gpui_kit::init(cx);
    theme::install(cx);
}
