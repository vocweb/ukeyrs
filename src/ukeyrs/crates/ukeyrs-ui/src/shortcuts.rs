//! Phím tắt trong cửa sổ UKeyRs. `secondary!` thành ⌘ trên macOS và Ctrl trên hệ khác.
//! Phím V/E toàn hệ thống không nằm ở đây, cầu nối hệ điều hành xử lý.
use crate::router::{self, Kind};
use gpui_kit::*;

gpui_kit::actions!(
    ukeyrs,
    [OpenSettings, CloseWindow, FindSetting, AddMacro, EditMacro, DuplicateMacro, RemoveMacro, Convert, CopyResult]
);

/// Tên ngữ cảnh gắn vào khung của từng màn hình.
pub const SETTINGS: &str = "SettingsWindow";
pub const MACROS: &str = "SettingsWindow && page == macro && !Input && !Dialog";
pub const CONVERTER: &str = "ConverterWindow";

macro_rules! secondary {
    ($key:literal) => {
        if cfg!(target_os = "macos") { concat!("cmd-", $key) } else { concat!("ctrl-", $key) }
    };
}
pub fn init(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(secondary!(","), OpenSettings, None),
        KeyBinding::new(secondary!("w"), CloseWindow, None),
        KeyBinding::new(secondary!("f"), FindSetting, Some(SETTINGS)),
        KeyBinding::new(secondary!("n"), AddMacro, Some(MACROS)),
        KeyBinding::new("enter", EditMacro, Some(MACROS)),
        KeyBinding::new(secondary!("d"), DuplicateMacro, Some(MACROS)),
        KeyBinding::new("backspace", RemoveMacro, Some(MACROS)),
        KeyBinding::new("delete", RemoveMacro, Some(MACROS)),
        KeyBinding::new(secondary!("enter"), Convert, Some(CONVERTER)),
        KeyBinding::new(secondary!("shift-c"), CopyResult, Some(CONVERTER)),
    ]);
    cx.on_action(|_: &OpenSettings, cx| router::open(Kind::Settings, cx));
    // Cửa sổ kiểu gõ tự định nghĩa bắt CloseWindow trước để hỏi khi còn thay đổi.
    cx.on_action(|_: &CloseWindow, cx| {
        if let Some(window) = cx.active_window() {
            cx.defer(move |cx| {
                let _ = window.update(cx, |_, window, _| window.remove_window());
            });
        }
    });
}
