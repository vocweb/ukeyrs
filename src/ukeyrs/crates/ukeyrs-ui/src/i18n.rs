//! Trạng thái ngôn ngữ giao diện và chuyển đổi trực tiếp vi/en.
//! UI 言語状態と vi/en の即時切り替え。

use std::{rc::Rc, sync::Once};

use gpui_kit::component as gpui_component;
use gpui_kit::{App, Global};

/// Ngôn ngữ giao diện được thiết kế hỗ trợ.
/// デザインで対応する UI 言語。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Locale {
    /// Tiếng Việt (mặc định).
    /// ベトナム語（既定）。
    #[default]
    Vi,
    /// Tiếng Anh.
    /// 英語。
    En,
}

impl Locale {
    /// Danh sách locale theo thứ tự ưu tiên hiển thị.
    /// 表示優先順のロケール一覧。
    pub const ALL: [Self; 2] = [Self::Vi, Self::En];
    /// Mã locale dùng cho `rust-i18n`.
    /// `rust-i18n` 用のロケールコード。
    pub const fn code(self) -> &'static str {
        match self {
            Self::Vi => "vi",
            Self::En => "en",
        }
    }

    /// Chuyển mã locale đã lưu thành kiểu `Locale`.
    /// 保存されたロケールコードを `Locale` に変換する。
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "vi" => Some(Self::Vi),
            "en" => Some(Self::En),
            _ => None,
        }
    }
}

struct LocaleGlobal {
    locale: Locale,
    on_change: Option<Rc<dyn Fn(Locale)>>,
}

impl Global for LocaleGlobal {}

static EXTENSION_INSTALLED: Once = Once::new();

/// Đăng ký locale mặc định và mở rộng bản dịch GPUI Kit trước `gpui_kit::init`.
/// 既定ロケールを登録し、`gpui_kit::init` の前に GPUI Kit 翻訳を拡張する。
pub fn init(cx: &mut App) {
    rust_i18n::set_locale(Locale::Vi.code());
    EXTENSION_INSTALLED.call_once(|| {
        rust_i18n::extend!(gpui_component);
    });
    cx.set_global(LocaleGlobal {
        locale: Locale::Vi,
        on_change: None,
    });
}

/// Trả về locale đang hiển thị.
/// 現在表示中のロケールを返す。
pub fn current(cx: &App) -> Locale {
    cx.try_global::<LocaleGlobal>()
        .map(|state| state.locale)
        .unwrap_or_else(|| Locale::from_code(&rust_i18n::locale()).unwrap_or_default())
}

/// Đổi locale ngay lập tức và vẽ lại mọi cửa sổ.
/// ロケールを即時変更し、すべてのウィンドウを再描画する。
pub fn set_locale(cx: &mut App, locale: Locale) {
    let previous = current(cx);
    rust_i18n::set_locale(locale.code());
    let callback = if cx.has_global::<LocaleGlobal>() {
        let state = cx.global_mut::<LocaleGlobal>();
        state.locale = locale;
        state.on_change.clone()
    } else {
        cx.set_global(LocaleGlobal {
            locale,
            on_change: None,
        });
        None
    };
    if previous != locale
        && let Some(callback) = callback
    {
        callback(locale);
    }
    cx.refresh_windows();
}

/// Đăng ký callback ghi nhớ lựa chọn ngôn ngữ vào config.
/// 言語選択を設定へ保存するコールバックを登録する。
pub fn on_locale_change(cx: &mut App, callback: impl Fn(Locale) + 'static) {
    let current_locale = current(cx);
    if cx.has_global::<LocaleGlobal>() {
        cx.global_mut::<LocaleGlobal>().on_change = Some(Rc::new(callback));
    } else {
        cx.set_global(LocaleGlobal {
            locale: current_locale,
            on_change: Some(Rc::new(callback)),
        });
    }
}

/// Đổi qua lại giữa hai locale hỗ trợ.
/// 対応する 2 ロケールを切り替える。
pub fn toggle(cx: &mut App) {
    let next = if current(cx) == Locale::Vi {
        Locale::En
    } else {
        Locale::Vi
    };
    set_locale(cx, next);
}

/// Dịch khóa theo locale hiện tại cho các crate bên ngoài backend.
/// バックエンド外の呼び出し元向けに現在ロケールでキーを翻訳する。
pub fn translate(key: &str) -> String {
    let locale = rust_i18n::locale();
    crate::_rust_i18n_translate(&locale, platform_key(key)).into_owned()
}

fn platform_key(key: &str) -> &str {
    #[cfg(windows)]
    let key = match key {
        "dialogs.record_shortcut.body" => "windows.record",
        "main.inactive.description" => "windows.inactive",
        "settings.shortcuts.conflict.body" => "windows.tray_hint",
        "settings.privacy.stored_data" => "windows.stored_data",
        "dialogs.shortcut_conflict.body" => "windows.conflict",
        "onboarding.other.add_source.step_1" => "windows.step_1",
        "onboarding.other.add_source.step_2" => "windows.step_2",
        "onboarding.other.add_source.step_3" => "windows.step_3",
        "onboarding.other.add_source.step_4" => "windows.step_4",
        "onboarding.other.switch_modes.source_switch.description" => "windows.switch",
        "settings.about.uninstall.description" => "windows.uninstall",
        "settings.privacy.no_permissions.description" => "windows.permissions",
        "settings.privacy.reveal_data" => "windows.reveal",
        "settings.privacy.terminal_warning.body" => "windows.terminal",
        "settings.privacy.secure_input.title" => "windows.sensitive_title",
        "settings.privacy.secure_input.description" => "windows.sensitive_body",
        _ => key,
    };
    key
}

/// Dịch khóa theo locale chỉ định.
/// 指定ロケールでキーを翻訳する。
pub fn translate_for(locale: Locale, key: &str) -> String {
    crate::_rust_i18n_translate(locale.code(), platform_key(key)).into_owned()
}

/// Dịch nhãn component GPUI Kit qua phần mở rộng `extend!` của ứng dụng.
/// アプリの `extend!` 拡張を通じて GPUI Kit コンポーネントのラベルを翻訳する。
pub fn component_translate(locale: Locale, key: &str) -> String {
    gpui_kit::component::_rust_i18n_translate(locale.code(), key).into_owned()
}
