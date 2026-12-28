//! Trạng thái giao diện dùng chung cho mọi cửa sổ. Sản phẩm giữ nguyên kiểu này và đồng bộ với cấu hình thật.
use crate::{OS, tr};
use gpui_kit::*;

#[derive(Clone, PartialEq)]
pub struct Prefs {
    /// true là chế độ V, false là chế độ E.
    pub vietnamese: bool,
    pub method: usize,
    pub charset: usize,
    /// 0 là kiểu mới (hoà, thuý), 1 là kiểu cũ (hòa, thúy).
    pub tone: usize,
    pub flex: bool,
    pub repeat: bool,
    pub spell: bool,
    pub restore: bool,
    pub hotkey_on: bool,
    pub hotkey: Vec<SharedString>,
    pub hud: bool,
    pub macros_on: bool,
}
impl Default for Prefs {
    /// Giá trị mặc định của sản phẩm. Nút khôi phục đưa trang về đúng các giá trị này.
    fn default() -> Self {
        let hotkey: &[&'static str] = if OS == "macos" { &["⌃", "⌥", "V"] } else { &["Ctrl", "Alt", "Z"] };
        Self {
            vietnamese: true,
            method: 0,
            charset: 0,
            tone: 0,
            flex: true,
            repeat: true,
            spell: false,
            restore: false,
            hotkey_on: true,
            hotkey: hotkey.iter().map(|k| SharedString::from(*k)).collect(),
            hud: true,
            macros_on: false,
        }
    }
}
impl Global for Prefs {}

/// Thông tin framework nhập liệu Linux lấy từ hệ thống thật.
/// 実システムから取得した Linux 入力フレームワーク情報です。
#[derive(Clone, PartialEq, Default)]
pub struct FrameworkInfo {
    pub name: String,
    pub version: String,
    pub session: String,
    pub running: bool,
    pub component_loaded: bool,
    pub xwayland: bool,
    pub preedit: bool,
    pub diagnostics: String,
}

/// Trạng thái do hệ điều hành báo, người dùng không sửa trực tiếp được.
#[derive(Clone, PartialEq)]
pub struct System {
    /// UKeyRs có đang là nguồn nhập được chọn không.
    pub source_active: bool,
    /// UKeyRs đã có trong danh sách nguồn nhập chưa.
    pub source_added: bool,
    /// Lỗi framework đang có, chỉ dùng trên Linux.
    pub problem: Option<usize>,
    /// Trạng thái framework nhập liệu Linux.
    pub framework: FrameworkInfo,
}
impl Global for System {}

/// Tính năng có nhãn Mở rộng (mốc M4) đã được duyệt để phát hành chưa. Đây là công tắc duy nhất của chúng.
pub const EXTENDED_APPROVED: bool = false;
/// Có hiện tính năng Mở rộng không. Khi chụp màn thì theo tên màn hình.
pub fn extended(cx: &App) -> bool {
    cx.global::<Extended>().0
}
pub struct Extended(pub bool);
impl Global for Extended {}

/// Thứ tự trùng với chỉ số `method` và `charset`. Các mục sau `BASIC` thuộc nhóm Mở rộng.
pub const METHODS: [&str; 5] = ["telex", "vni", "t_simple", "t_viqr", "t_custom_s"];
pub const METHODS_BASIC: usize = 2;
pub const CHARSETS: [&str; 5] = ["unicode_nfc", "c_nfd", "c_tcvn3", "c_vniwin", "c_viqr"];
pub const CHARSETS_BASIC: usize = 1;
pub const TONES: [&str; 2] = ["tone_new", "tone_old"];

pub fn get(cx: &App) -> &Prefs {
    cx.global::<Prefs>()
}
/// Sửa cấu hình rồi vẽ lại mọi cửa sổ đang mở, để các cửa sổ luôn khớp nhau.
pub fn update(cx: &mut App, change: impl FnOnce(&mut Prefs)) {
    cx.update_global::<Prefs, _>(|prefs, _| change(prefs));
    if crate::bridge::save_prefs(cx).is_err() {
        crate::bridge::report_save_failed(cx);
    }
    cx.refresh_windows();
}
pub fn hotkey_text(prefs: &Prefs) -> String {
    prefs.hotkey.join(if OS == "macos" { "" } else { "+" })
}
pub fn method_name(prefs: &Prefs) -> SharedString {
    tr(METHODS[prefs.method])
}
