//! Phím tắt trong cửa sổ UKeyRs. `secondary!` thành ⌘ trên macOS và Ctrl trên hệ khác.
//! Phím V/E toàn hệ thống không nằm ở đây, cầu nối hệ điều hành xử lý.
use crate::router::{self, Kind};
use gpui_kit::*;

gpui_kit::actions!(
    ukeyrs,
    [
        /// Mở cửa sổ Cài đặt.
        /// 設定ウィンドウを開く。
        OpenSettings,
        /// Đóng cửa sổ hiện tại.
        /// 現在のウィンドウを閉じる。
        CloseWindow,
        /// Đặt focus vào ô tìm kiếm trong Cài đặt.
        /// 設定の検索欄へフォーカスする。
        FindSetting,
        /// Thêm một dòng gõ tắt mới.
        /// 省略入力行を新規に追加する。
        AddMacro,
        /// Sửa dòng gõ tắt đang chọn.
        /// 選択中の省略入力行を編集する。
        EditMacro,
        /// Nhân bản dòng gõ tắt đang chọn.
        /// 選択中の省略入力行を複製する。
        DuplicateMacro,
        /// Xóa dòng gõ tắt đang chọn.
        /// 選択中の省略入力行を削除する。
        RemoveMacro,
        /// Chạy chuyển mã văn bản.
        /// 文字コード変換を実行する。
        Convert,
        /// Sao chép kết quả chuyển mã.
        /// 変換結果をコピーする。
        CopyResult
    ]
);

/// Tên ngữ cảnh gắn vào khung của từng màn hình.
pub const SETTINGS: &str = "SettingsWindow";
/// Ngữ cảnh phím của trang Gõ tắt khi danh sách đang bật.
/// 省略入力一覧が有効な場合のキーコンテキスト。
pub const MACROS: &str = "SettingsWindow && page == macro && !Input && !Dialog";
/// Ngữ cảnh phím của cửa sổ chuyển mã.
/// 変換ウィンドウのキーコンテキスト。
pub const CONVERTER: &str = "ConverterWindow";

macro_rules! secondary {
    ($key:literal) => {
        if cfg!(target_os = "macos") {
            concat!("cmd-", $key)
        } else {
            concat!("ctrl-", $key)
        }
    };
}
/// Đăng ký toàn bộ phím tắt và hành động mở cửa sổ của ứng dụng.
/// アプリの全ショートカットとウィンドウを開く処理を登録する。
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
