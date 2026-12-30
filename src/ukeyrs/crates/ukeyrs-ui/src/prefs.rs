//! Trạng thái giao diện dùng chung cho mọi cửa sổ. Sản phẩm giữ nguyên kiểu này và đồng bộ với cấu hình thật.
use crate::{OS, tr};
use gpui_kit::*;

/// Cấu hình người dùng đang sống trong RAM và được ghi xuống cấu hình thật.
/// RAM に保持し実設定へ書き込むユーザー設定。
#[derive(Clone, PartialEq)]
pub struct Prefs {
    /// true là chế độ V, false là chế độ E.
    pub vietnamese: bool,
    /// Chỉ số kiểu gõ trong `METHODS`.
    /// `METHODS` 内の入力方式インデックス。
    pub method: usize,
    /// Chỉ số bảng mã trong `CHARSETS`.
    /// `CHARSETS` 内の文字コードインデックス。
    pub charset: usize,
    /// 0 là kiểu mới (hoà, thuý), 1 là kiểu cũ (hòa, thúy).
    pub tone: usize,
    /// Gõ dấu linh hoạt: dấu gõ sau vẫn sửa được dấu trước.
    /// フレキシブル声調: 後から打った声調で前の声調を修正できる。
    pub flex: bool,
    /// Giữ phím lặp lại thì bỏ dấu.
    /// キー長押しの繰り返しで声調を外す。
    pub repeat: bool,
    /// Kiểm tra chính tả, chặn tổ hợp không hợp lệ.
    /// スペルチェックで不正な組み合わせを抑止する。
    pub spell: bool,
    /// Tự khôi phục trạng thái gõ sau khi khởi động lại.
    /// 再起動後にキー入力状態を復元する。
    pub restore: bool,
    /// Bật phím tắt chuyển V/E.
    /// V/E 切り替えショートカットを有効にする。
    pub hotkey_on: bool,
    /// Các nhãn phím của phím tắt V/E.
    /// V/E ショートカットのキーラベル。
    pub hotkey: Vec<SharedString>,
    /// Hiện HUD khi đổi V/E.
    /// V/E 切り替え時に HUD を表示する。
    pub hud: bool,
    /// Bật tính năng gõ tắt.
    /// 省略入力機能を有効にする。
    pub macros_on: bool,
}
impl Default for Prefs {
    /// Giá trị mặc định của sản phẩm. Nút khôi phục đưa trang về đúng các giá trị này.
    fn default() -> Self {
        let hotkey: &[&'static str] = if OS == "macos" {
            &["⌃", "⌥", "V"]
        } else {
            &["Ctrl", "Alt", "Z"]
        };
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
    /// Tên framework, ví dụ Fcitx5 hoặc IBus.
    /// フレームワーク名（例: Fcitx5、IBus）。
    pub name: String,
    /// Phiên bản framework.
    /// フレームワークのバージョン。
    pub version: String,
    /// Phiên đồ họa đang chạy, Wayland hoặc X11.
    /// 実行中の表示セッション（Wayland または X11）。
    pub session: String,
    /// Framework có đang chạy không.
    /// フレームワークが実行中かどうか。
    pub running: bool,
    /// Thành phần UKeyRs đã được nạp chưa.
    /// UKeyRs コンポーネントが読み込まれているか。
    pub component_loaded: bool,
    /// Có đang chạy qua XWayland không.
    /// XWayland 経由で動作しているか。
    pub xwayland: bool,
    /// Framework có hỗ trợ preedit trước khi chốt chữ không.
    /// 確定前にプリエディットを表示できるか。
    pub preedit: bool,
    /// Chẩn đoán lỗi để hiển thị khi framework chưa sẵn sàng.
    /// 未準備時の診断メッセージ。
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
/// Cờ hiển thị tính năng Mở rộng, chỉ đổi khi chụp màn để kiểm tra.
/// 拡張機能の表示フラグ。画面検証時のみ変更する。
pub struct Extended(pub bool);
impl Global for Extended {}

/// Thứ tự trùng với chỉ số `method` và `charset`. Các mục sau `BASIC` thuộc nhóm Mở rộng.
pub const METHODS: [&str; 5] = ["telex", "vni", "t_simple", "t_viqr", "t_custom_s"];
/// Số kiểu gõ cơ bản ở đầu `METHODS`.
/// `METHODS` 先頭の基本入力方式数。
pub const METHODS_BASIC: usize = 2;
/// Thứ tự bảng mã; các mục sau `CHARSETS_BASIC` thuộc nhóm Mở rộng.
/// 文字コード順。`CHARSETS_BASIC` 以降は拡張グループ。
pub const CHARSETS: [&str; 5] = ["unicode_nfc", "c_nfd", "c_tcvn3", "c_vniwin", "c_viqr"];
/// Số bảng mã cơ bản ở đầu `CHARSETS`.
/// `CHARSETS` 先頭の基本文字コード数。
pub const CHARSETS_BASIC: usize = 1;
/// Nhãn kiểu bỏ dấu mới rồi kiểu cũ.
/// 新しい声調処理と旧処理のラベル順。
pub const TONES: [&str; 2] = ["tone_new", "tone_old"];

/// Đọc cấu hình RAM hiện tại.
/// 現在の RAM 設定を取得する。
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
/// Ghép các nhãn phím tắt thành chuỗi hiển thị.
/// ショートカットのキーラベルを表示文字列に連結する。
pub fn hotkey_text(prefs: &Prefs) -> String {
    prefs.hotkey.join(if OS == "macos" { "" } else { "+" })
}
/// Nhãn kiểu gõ đang chọn.
/// 選択中の入力方式ラベル。
pub fn method_name(prefs: &Prefs) -> SharedString {
    tr(METHODS[prefs.method])
}
