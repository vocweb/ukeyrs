//! Design tokens dùng chung cho UKeyRs.
//! UKeyRs 全体で共有するデザイントークン定義。

use gpui_kit::{Pixels, Rgba, px};

/// Chuyển mã hex RRGGBBAA sang `Rgba` trong hằng số.
/// 16進 RRGGBBAA を定数 `Rgba` に変換する。
pub const fn rgba_hex(hex: u32) -> Rgba {
    Rgba {
        r: ((hex >> 24) & 0xff) as f32 / 255.0,
        g: ((hex >> 16) & 0xff) as f32 / 255.0,
        b: ((hex >> 8) & 0xff) as f32 / 255.0,
        a: (hex & 0xff) as f32 / 255.0,
    }
}

/// Màu nền cửa sổ #1E1E20.
/// ウィンドウ背景色 #1E1E20。
pub const WINDOW_BG: Rgba = rgba_hex(0x1E1E20FF);
/// Màu thanh tiêu đề #232326.
/// タイトルバー色 #232326。
pub const TITLE_BAR: Rgba = rgba_hex(0x232326FF);
/// Màu nền sidebar #252528.
/// サイドバー背景色 #252528。
pub const SIDEBAR_BG: Rgba = rgba_hex(0x252528FF);
/// Nền sidebar đã trộn với nền cửa sổ theo rgba(37,37,40,0.86) của oracle.
/// オラクルの rgba(37,37,40,0.86) をウィンドウ背景に重ねたサイドバー色。
pub const SIDEBAR_BG_BLENDED: Rgba = rgba_hex(0x242426FF);
/// Màu group box #2A2A2D.
/// グループボックス背景色 #2A2A2D。
pub const GROUP_BOX_BG: Rgba = rgba_hex(0x2A2A2DFF);
/// Màu viền chung #38383B.
/// 共通ボーダー色 #38383B。
pub const BORDER: Rgba = rgba_hex(0x38383BFF);
/// Màu nền ô nhập #1A1A1C.
/// 入力欄背景色 #1A1A1C。
pub const INPUT_BG: Rgba = rgba_hex(0x1A1A1CFF);
/// Màu viền ô nhập #4A4A4E.
/// 入力欄ボーダー色 #4A4A4E。
pub const INPUT_BORDER: Rgba = rgba_hex(0x4A4A4EFF);
/// カード/警告背景上の文字色 #D1D1D6。
/// Màu chữ trên nền thẻ/cảnh báo #D1D1D6.
pub const SUBTLE_TEXT: Rgba = rgba_hex(0xD1D1D6FF);
/// Màu chữ chính #F2F2F7.
/// メイン文字色 #F2F2F7。
pub const FOREGROUND: Rgba = rgba_hex(0xF2F2F7FF);
/// Màu chữ phụ #A1A1A6.
/// 補助文字色 #A1A1A6。
pub const MUTED: Rgba = rgba_hex(0xA1A1A6FF);
/// Màu nhãn mục sidebar #8E8E93.
/// サイドバー見出し色 #8E8E93。
pub const SECTION_LABEL: Rgba = rgba_hex(0x8E8E93FF);
/// Màu nút phụ #3A3A3C.
/// セカンダリボタン色 #3A3A3C。
pub const SECONDARY_BG: Rgba = rgba_hex(0x3A3A3CFF);
/// Màu nút phụ khi di chuột #454548.
/// セカンダリボタンのホバー色 #454548。
pub const SECONDARY_HOVER: Rgba = rgba_hex(0x454548FF);
/// Màu nút phụ khi nhấn #2E2E30.
/// セカンダリボタンの押下色 #2E2E30。
pub const SECONDARY_ACTIVE: Rgba = rgba_hex(0x2E2E30FF);
/// Màu chính #0B6BD8.
/// プライマリ色 #0B6BD8。
pub const PRIMARY: Rgba = rgba_hex(0x0B6BD8FF);
/// Màu chính khi di chuột #1F7DE5.
/// プライマリのホバー色 #1F7DE5。
pub const PRIMARY_HOVER: Rgba = rgba_hex(0x1F7DE5FF);
/// Màu chính khi nhấn #0958B3.
/// プライマリの押下色 #0958B3。
pub const PRIMARY_ACTIVE: Rgba = rgba_hex(0x0958B3FF);
/// Màu chữ trên nền chính #FFFFFF.
/// プライマリ上の文字色 #FFFFFF。
pub const PRIMARY_FOREGROUND: Rgba = rgba_hex(0xFFFFFFFF);
/// Màu liên kết #4DA3FF.
/// リンク色 #4DA3FF。
pub const LINK: Rgba = rgba_hex(0x4DA3FFFF);
/// Màu liên kết khi di chuột #7DBBFF.
/// リンクのホバー色 #7DBBFF。
pub const LINK_HOVER: Rgba = rgba_hex(0x7DBBFFFF);
/// Màu thành công #30D158.
/// 成功色 #30D158。
pub const SUCCESS: Rgba = rgba_hex(0x30D158FF);
/// Màu chữ mức cảnh báo #FF9F0A.
/// 警告文字色 #FF9F0A。
pub const WARNING: Rgba = rgba_hex(0xFF9F0AFF);
/// 警告アイコンの色 #FFB340。
/// Màu icon cảnh báo #FFB340.
pub const WARNING_ICON: Rgba = rgba_hex(0xFFB340FF);
/// ブランドタイルの枠線 #FFFFFF29（16%）。
/// Viền ô thương hiệu #FFFFFF29 (16%).
pub const BRAND_TILE_BORDER: Rgba = rgba_hex(0xFFFFFF29);
/// Màu chữ nguy hiểm #FF7B73.
/// 危険文字色 #FF7B73。
pub const DANGER_FG: Rgba = rgba_hex(0xFF7B73FF);
/// Màu nền nguy hiểm #D70015.
/// 危険背景色 #D70015。
pub const DANGER_BG: Rgba = rgba_hex(0xD70015FF);
/// Màu nền segmented #2C2C2E.
/// セグメント背景色 #2C2C2E。
pub const TAB_BAR_BG: Rgba = rgba_hex(0x2C2C2EFF);
/// Màu mục segmented đang chọn #5A5A5E.
/// 選択中セグメント色 #5A5A5E。
pub const TAB_ACTIVE_BG: Rgba = rgba_hex(0x5A5A5EFF);
/// Màu công tắc tắt #48484A.
/// オフスイッチ色 #48484A。
pub const SWITCH_OFF: Rgba = rgba_hex(0x48484AFF);
/// Màu ngón công tắc #FFFFFF.
/// スイッチつまみ色 #FFFFFF。
pub const SWITCH_THUMB: Rgba = rgba_hex(0xFFFFFFFF);
/// Màu ring focus lấy từ oracle #005FCC.
/// オラクル由来のフォーカスリング色 #005FCC。
pub const FOCUS_RING: Rgba = rgba_hex(0x005FCCFF);
/// Viền mờ của nút và cửa sổ.
/// ボタンとウィンドウの半透明ボーダー。
pub const SUBTLE_BORDER: Rgba = rgba_hex(0xFFFFFF14);
/// Viền mạnh cho viền cửa sổ.
/// ウィンドウ外周の明確なボーダー。
pub const WINDOW_BORDER: Rgba = rgba_hex(0xFFFFFF1F);
/// Nền menu/popover theo thiết kế.
/// デザイン準拠のメニュー／ポップオーバー背景。
pub const POPOVER_BG: Rgba = rgba_hex(0x2A2A2DFF);
/// Nền cảnh báo màu cam nhạt.
/// 警告用の薄いオレンジ背景。
pub const WARNING_SOFT_BG: Rgba = rgba_hex(0xFF9F0A1A);
/// Viền cảnh báo màu cam nhạt.
/// 警告用の薄いオレンジボーダー。
pub const WARNING_SOFT_BORDER: Rgba = rgba_hex(0xFF9F0A4D);
/// Nền thông tin màu xanh nhạt.
/// 情報用の薄いブルー背景。
pub const INFO_SOFT_BG: Rgba = rgba_hex(0x0A84FF1A);
/// Viền thông tin màu xanh nhạt.
/// 情報用の薄いブルーボーダー。
pub const INFO_SOFT_BORDER: Rgba = rgba_hex(0x0A84FF4D);
/// Nền badge thành công.
/// 成功バッジの背景。
pub const SUCCESS_SOFT_BG: Rgba = rgba_hex(0x30D15829);
/// Màu chữ badge thành công.
/// 成功バッジの文字色。
pub const SUCCESS_SOFT_FG: Rgba = rgba_hex(0x5FE07FFF);
/// Nền badge thông tin/mở rộng.
/// 情報／拡張バッジの背景。
pub const INFO_BADGE_BG: Rgba = rgba_hex(0x0A84FF2E);
/// Màu chữ badge thông tin/mở rộng.
/// 情報／拡張バッジの文字色。
pub const INFO_BADGE_FG: Rgba = rgba_hex(0x7DBBFFFF);
/// Nền badge mặc định.
/// デフォルトバッジの背景。
pub const NEUTRAL_BADGE_BG: Rgba = rgba_hex(0x3A3A3CFF);
/// Màu chữ badge mặc định.
/// デフォルトバッジの文字色。
pub const NEUTRAL_BADGE_FG: Rgba = rgba_hex(0xD1D1D6FF);
/// Nền badge cảnh báo.
/// 警告バッジの背景。
pub const WARNING_BADGE_BG: Rgba = rgba_hex(0xFF9F0A29);
/// Màu chữ badge cảnh báo.
/// 警告バッジの文字色。
pub const WARNING_BADGE_FG: Rgba = rgba_hex(0xFFB86BFF);
/// Màu nền vùng chọn văn bản.
/// テキスト選択背景色。
pub const SELECTION_BG: Rgba = rgba_hex(0x0B6BD84D);
/// Màu nền overlay hộp thoại.
/// ダイアログのオーバーレイ色。
pub const OVERLAY: Rgba = rgba_hex(0x00000080);
/// Viền hộp thoại theo oracle (`rgba(255,255,255,0.14)`).
/// オラクル準拠のダイアログ枠線（`rgba(255,255,255,0.14)`）。
pub const DIALOG_BORDER: Rgba = rgba_hex(0xFFFFFF24);

/// Màu nền bề mặt hội thoại trong suốt nhẹ cho AlertDialog.
/// AlertDialog 用の半透明ダイアログ面背景。
pub const DIALOG_SURFACE: Rgba = rgba_hex(0x2A2A2DCC);
/// Màu面板 dialog đục tương đương sau khi trộn nền trang oracle (dùng khi không có blur).
/// ブラーなしでオラクル背景と合成したダイアログ面板の不透明色。
pub const DIALOG_SURFACE_SOLID: Rgba = rgba_hex(0x2A2B2FFF);

/// Bán kính control 6 px.
/// コントロールの角丸 6 px。
pub const RADIUS_CONTROL: Pixels = px(6.);
/// Bán kính control nhỏ 5 px.
/// 小型コントロールの角丸 5 px。
pub const RADIUS_SMALL_CONTROL: Pixels = px(5.);
/// Bán kính group box 10 px.
/// グループボックスの角丸 10 px。
pub const RADIUS_GROUP: Pixels = px(10.);
/// Bán kính cửa sổ/menu 12 px.
/// ウィンドウ／メニューの角丸 12 px。
pub const RADIUS_WINDOW: Pixels = px(12.);
/// Bán kính menu/popover 10 px.
/// メニュー／ポップオーバーの角丸 10 px。
pub const RADIUS_MENU: Pixels = px(10.);
/// Bán kính badge dạng viên 9 px.
/// ピル型バッジの角丸 9 px。
pub const RADIUS_PILL: Pixels = px(9.);

/// Khoảng cách 4 px.
/// 間隔 4 px。
pub const SPACE_4: Pixels = px(4.);
/// Khoảng cách 8 px.
/// 間隔 8 px。
pub const SPACE_8: Pixels = px(8.);
/// Khoảng cách 12 px.
/// 間隔 12 px。
pub const SPACE_12: Pixels = px(12.);
/// Khoảng cách 16 px.
/// 間隔 16 px。
pub const SPACE_16: Pixels = px(16.);
/// Khoảng cách 20 px.
/// 間隔 20 px。
pub const SPACE_20: Pixels = px(20.);
/// Khoảng cách 24 px.
/// 間隔 24 px。
pub const SPACE_24: Pixels = px(24.);

/// Chiều cao nút nhỏ 20 px.
/// 小型ボタン高さ 20 px。
pub const CONTROL_HEIGHT_XS: Pixels = px(20.);
/// Chiều cao nút/control nhỏ 24 px.
/// 小型コントロール高さ 24 px。
pub const CONTROL_HEIGHT_SM: Pixels = px(24.);
/// Chiều cao control chuẩn 26 px.
/// 標準コントロール高さ 26 px。
pub const CONTROL_HEIGHT_MD: Pixels = px(26.);
/// Chiều cao control lớn 28 px.
/// 大型コントロール高さ 28 px。
pub const CONTROL_HEIGHT_LG: Pixels = px(28.);
/// Chiều cao nút chế độ chính 30 px.
/// メイン切替ボタン高さ 30 px。
pub const CONTROL_HEIGHT_XL: Pixels = px(30.);

/// Chiều rộng công tắc 34 px.
/// スイッチ幅 34 px。
pub const SWITCH_WIDTH: Pixels = px(34.);
/// Chiều cao công tắc 20 px.
/// スイッチ高さ 20 px。
pub const SWITCH_HEIGHT: Pixels = px(20.);
/// Kích thước ngón công tắc 16 px.
/// スイッチつまみ 16 px。
pub const SWITCH_THUMB_SIZE: Pixels = px(16.);
/// Kích thước tối thiểu phím tắt 22 px.
/// ショートカット表示の最小 22 px。
pub const KBD_MIN_SIZE: Pixels = px(22.);
/// Chiều cao thanh tiêu đề 40 px.
/// タイトルバー高さ 40 px。
pub const TITLE_BAR_HEIGHT: Pixels = px(40.);
/// Chiều cao thanh trạng thái 44 px.
/// ステータスバー高さ 44 px。
pub const STATUS_BAR_HEIGHT: Pixels = px(44.);
/// Chiều cao header trang cài đặt 52 px.
/// 設定ページヘッダー高さ 52 px。
pub const SETTINGS_HEADER_HEIGHT: Pixels = px(52.);
/// Chiều rộng sidebar cài đặt 220 px.
/// 設定サイドバー幅 220 px。
pub const SIDEBAR_WIDTH: Pixels = px(220.);
/// Chiều rộng sidebar onboarding 210 px.
/// オンボーディングサイドバー幅 210 px。
pub const ONBOARDING_SIDEBAR_WIDTH: Pixels = px(210.);
/// Chiều cao hàng điều hướng sidebar 28 px.
/// サイドバー項目高さ 28 px。
pub const SIDEBAR_ITEM_HEIGHT: Pixels = px(28.);
/// Chiều cao hàng cài đặt 24 px tối thiểu.
/// 設定行の最小高さ 24 px。
pub const SETTING_ROW_HEIGHT: Pixels = px(24.);
/// Chiều cao chip badge 18 px.
/// バッジ高さ 18 px。
pub const BADGE_HEIGHT: Pixels = px(18.);

/// Cỡ chữ mô tả/nhãn sidebar 11 px.
/// 説明／サイドバー見出し 11 px。
pub const FONT_SIZE_CAPTION: Pixels = px(11.);
/// Cỡ chữ phụ/nhãn mô tả 12 px.
/// 補助文字／説明 12 px。
pub const FONT_SIZE_SMALL: Pixels = px(12.);
/// Cỡ chữ nội dung gốc 13 px.
/// 本文の基準サイズ 13 px。
pub const FONT_SIZE_BODY: Pixels = px(13.);
/// Cỡ chữ tiêu đề trang 15 px.
/// ページ見出し 15 px。
pub const FONT_SIZE_TITLE: Pixels = px(15.);
/// Cỡ chữ tiêu đề mục 20 px.
/// セクション見出し 20 px。
pub const FONT_SIZE_HEADING: Pixels = px(20.);
/// Cỡ chữ tiêu đề lớn 22 px.
/// 大見出し 22 px。
pub const FONT_SIZE_DISPLAY: Pixels = px(22.);
/// Cỡ chữ chữ Ư thương hiệu 28 px.
/// ブランド文字 Ư の 28 px。
pub const FONT_SIZE_BRAND_GLYPH: Pixels = px(28.);
/// Cỡ chữ tiêu đề hero 32 px.
/// ヒーロー見出し 32 px。
pub const FONT_SIZE_HERO: Pixels = px(32.);

/// Độ mờ trạng thái disabled lấy từ oracle.
/// オラクル由来の無効状態の不透明度。
pub const DISABLED_OPACITY: f32 = 0.45;
/// Kích thước icon trong control 14 px.
/// コントロール内アイコン 14 px。
pub const ICON_SIZE_CONTROL: Pixels = px(14.);
/// Kích thước icon trong danh sách 20 px.
/// リスト内アイコン 20 px。
pub const ICON_SIZE_LIST: Pixels = px(20.);
/// Kích thước icon nhỏ 13 px.
/// 小型アイコン 13 px。
pub const ICON_SIZE_SMALL: Pixels = px(13.);
/// Kích thước icon 16 px.
/// アイコン 16 px。
pub const ICON_SIZE_MEDIUM: Pixels = px(16.);

/// Font hệ thống trên macOS; GPUI ánh xạ sang SF Pro.
/// macOS のシステムフォント。GPUI が SF Pro に解決する。
pub const FONT_FAMILY_MACOS: &str = ".SystemUIFont";
/// Font fallback đã bundle cho Windows/Linux.
/// Windows/Linux 用に同梱するフォールバックフォント。
pub const FONT_FAMILY_INTER: &str = "Inter";

/// Font UI theo nền tảng: macOS dùng SF Pro, còn lại dùng Inter.
/// プラットフォーム別 UI フォント。macOS は SF Pro、それ以外は Inter。
pub fn ui_font_family() -> &'static str {
    if cfg!(target_os = "macos") {
        FONT_FAMILY_MACOS
    } else {
        FONT_FAMILY_INTER
    }
}

/// Font mono theo nền tảng như thiết kế.
/// デザインに合わせたプラットフォーム別等幅フォント。
pub fn mono_font_family() -> &'static str {
    if cfg!(target_os = "macos") {
        "Menlo"
    } else if cfg!(target_os = "windows") {
        "Consolas"
    } else {
        "DejaVu Sans Mono"
    }
}

/// Kích thước cửa sổ từ oracle cho từng màn hình chính.
/// オラクル由来の主要画面ウィンドウサイズ。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WindowPreset {
    /// Main 460x450.
    Main,
    /// Settings 820x700.
    Settings,
    /// Onboarding 680x500.
    Onboarding,
    /// Converter 720x488.
    Converter,
}

impl WindowPreset {
    /// Trả về (rộng, cao) theo pixel logic từ oracle.
    /// オラクルの論理ピクセル幅・高さを返す。
    pub const fn size(self) -> (Pixels, Pixels) {
        match self {
            Self::Main => (px(460.), px(450.)),
            Self::Settings => (px(820.), px(700.)),
            Self::Onboarding => (px(680.), px(500.)),
            Self::Converter => (px(720.), px(488.)),
        }
    }
}

/// サイドバー「一般」のアイコン背景色 #636366。
/// Màu nền ô icon sidebar mục Chung #636366.
pub const SIDEBAR_ICON_GENERAL: Rgba = rgba_hex(0x636366FF);
/// サイドバー「入力方式」のアイコン背景色 #0A6CDB。
/// Màu nền ô icon sidebar mục Kiểu gõ #0A6CDB.
pub const SIDEBAR_ICON_TYPING: Rgba = rgba_hex(0x0A6CDBFF);
/// サイドバー「ショートカット」のアイコン背景色 #5E5CE6。
/// Màu nền ô icon sidebar mục Phím tắt #5E5CE6.
pub const SIDEBAR_ICON_SHORTCUTS: Rgba = rgba_hex(0x5E5CE6FF);
/// サイドバー「プライバシー」のアイコン背景色 #248A3D。
/// Màu nền ô icon sidebar mục Quyền riêng tư #248A3D.
pub const SIDEBAR_ICON_PRIVACY: Rgba = rgba_hex(0x248A3DFF);
/// サイドバー「このアプリについて」のアイコン背景色 #6E6E73。
/// Màu nền ô icon sidebar mục Giới thiệu #6E6E73.
pub const SIDEBAR_ICON_ABOUT: Rgba = rgba_hex(0x6E6E73FF);

/// イベントアイコンの緑タイル背景 #248A3D。
/// Màu nền ô icon sự kiện/sidebar xanh lá #248A3D.
pub const ONBOARDING_FACT_BG: Rgba = rgba_hex(0x248A3DFF);

/// 6% の細い境界色 #FFFFFF0F。
/// Màu viền mảnh 6% #FFFFFF0F.
pub const HAIRLINE: Rgba = rgba_hex(0xFFFFFF0F);
