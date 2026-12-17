//! 設定画面のセクション定義とルートです。
//! Định nghĩa các mục và tuyến của cửa sổ Cài đặt.

use gpui_kit::Rgba;
use ukeyrs_platform::menu::{MenuPlatform, ShortcutDisplay};

use crate::i18n;

/// Các mục Cài đặt cốt lõi được triển khai trong plan này.
/// Các mục Cài đặt cốt lõi được triển khai trong kế hoạch này.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SettingsSection {
    /// 一般ページ。
    /// Trang Chung.
    #[default]
    General,
    /// 入力方式ページ。
    /// Trang Kiểu gõ.
    Typing,
    /// ショートカットページ。
    /// Trang Phím tắt.
    Shortcuts,
    /// プライバシーページ。
    /// Trang Quyền riêng tư.
    Privacy,
    /// このアプリについてページ。
    /// Trang Giới thiệu.
    About,
}

impl SettingsSection {
    /// サイドバー表示順の項目一覧。
    /// Danh sách mục theo thứ tự sidebar.
    pub const ALL: [Self; 5] = [
        Self::General,
        Self::Typing,
        Self::Shortcuts,
        Self::Privacy,
        Self::About,
    ];

    /// 項目ラベルの i18n キー。
    /// Khóa i18n của nhãn mục.
    #[must_use]
    pub const fn label_key(self) -> &'static str {
        match self {
            Self::General => "settings.nav.general",
            Self::Typing => "settings.nav.typing",
            Self::Shortcuts => "settings.nav.shortcuts",
            Self::Privacy => "settings.nav.privacy",
            Self::About => "settings.nav.about",
        }
    }

    /// サイドバーで使う Lucide アイコン名。
    /// Tên icon Lucide trong sidebar.
    #[must_use]
    pub const fn icon_name(self) -> &'static str {
        match self {
            Self::General => "settings-2",
            Self::Typing => "keyboard",
            Self::Shortcuts => "command",
            Self::Privacy => "shield-check",
            Self::About => "info",
        }
    }

    /// デザイン指定の 20x20 アイコン背景色。
    /// Màu nền ô icon 20x20 theo thiết kế.
    #[must_use]
    pub const fn icon_tile_color(self) -> Rgba {
        match self {
            Self::General => crate::tokens::SIDEBAR_ICON_GENERAL,
            Self::Typing => crate::tokens::SIDEBAR_ICON_TYPING,
            Self::Shortcuts => crate::tokens::SIDEBAR_ICON_SHORTCUTS,
            Self::Privacy => crate::tokens::SIDEBAR_ICON_PRIVACY,
            Self::About => crate::tokens::SIDEBAR_ICON_ABOUT,
        }
    }

    /// Nhãn mục đã dịch theo locale hiện tại.
    /// Nhãn mục đã dịch theo ngôn ngữ hiện tại.
    #[must_use]
    pub fn title(self) -> String {
        i18n::translate(self.label_key())
    }
}

/// 実行中のプラットフォーム形式でキー組み合わせを表示する。
/// Hiển thị tổ hợp phím theo kiểu của nền tảng đang chạy.
#[must_use]
pub fn current_menu_platform() -> MenuPlatform {
    #[cfg(target_os = "macos")]
    {
        MenuPlatform::MacOs
    }
    #[cfg(target_os = "windows")]
    {
        MenuPlatform::Windows
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        MenuPlatform::Linux
    }
}

/// キー組み合わせから表示用トークン列を生成する。
/// Tạo danh sách token hiển thị cho một tổ hợp phím.
#[must_use]
pub fn shortcut_tokens(combo: &ukeyrs_config::KeyCombo) -> Vec<String> {
    ShortcutDisplay::from_combo(combo, current_menu_platform()).tokens
}

/// 基本入力方式の選択肢ラベル（M4 で拡張）。
/// Nhãn các tuỳ chọn kiểu gõ cốt lõi (M4 mở rộng thêm).
#[must_use]
pub fn method_items() -> Vec<String> {
    vec![
        i18n::translate("input_method.telex"),
        i18n::translate("input_method.vni"),
    ]
}

/// 設定に対応する入力方式の選択肢インデックス。
/// Chỉ số tuỳ chọn kiểu gõ theo cấu hình.
#[must_use]
pub fn method_index(method: ukeyrs_config::TypingMethod) -> usize {
    match method {
        ukeyrs_config::TypingMethod::Vni => 1,
        _ => 0,
    }
}

/// 基本文字コード表の選択肢ラベル（M4 で拡張）。
/// Nhãn các tuỳ chọn bảng mã cốt lõi (M4 mở rộng thêm).
#[must_use]
pub fn charset_items() -> Vec<String> {
    vec![i18n::translate("encoding.unicode_precomposed")]
}

/// 声調記号位置の選択肢ラベル。
/// Nhãn các tuỳ chọn vị trí dấu thanh.
#[must_use]
pub fn tone_items() -> Vec<String> {
    vec![
        i18n::translate("tone_placement.modern"),
        i18n::translate("tone_placement.classic"),
    ]
}

/// 設定に対応する声調記号位置の選択肢インデックス。
/// Chỉ số tuỳ chọn vị trí dấu thanh theo cấu hình.
#[must_use]
pub fn tone_index(style: ukeyrs_config::ToneStyle) -> usize {
    match style {
        ukeyrs_config::ToneStyle::Modern => 0,
        ukeyrs_config::ToneStyle::Classic => 1,
    }
}

/// インターフェース言語の選択肢ラベル。
/// Nhãn các tuỳ chọn ngôn ngữ giao diện.
#[must_use]
pub fn language_items() -> Vec<String> {
    vec![
        i18n::translate("language.vietnamese"),
        i18n::translate("language.english"),
    ]
}

/// 設定に対応する言語選択肢のインデックス。
/// Chỉ số tuỳ chọn ngôn ngữ theo cấu hình.
#[must_use]
pub fn language_index(language: ukeyrs_config::Language) -> usize {
    match language {
        ukeyrs_config::Language::Vi => 0,
        ukeyrs_config::Language::En => 1,
    }
}
