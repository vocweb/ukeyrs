//! Bộ thành phần giao diện dùng chung của UKeyRs.
//! UKeyRs の共通 UI コンポーネント。

extern crate gpui_kit as gpui;

rust_i18n::i18n!("locales", fallback = "vi");

pub mod app;
pub mod assets;
pub mod bridge;
pub mod control_panel;
pub mod convert;
pub mod converter;
pub mod custom_method;
pub mod dialogs;
pub mod fixtures;
pub mod hud;
pub mod licenses;
pub mod onboarding;
pub mod parts;
pub mod platform;
pub mod prefs;
pub mod router;
pub mod settings;
pub mod shortcuts;
pub mod toasts;
pub mod uninstall;
pub mod windows;

/// Hệ điều hành đang chạy, dùng cho khóa chuỗi theo OS của bản mẫu.
pub const OS: &str = if cfg!(target_os = "macos") {
    "macos"
} else if cfg!(target_os = "windows") {
    "windows"
} else {
    "linux"
};

/// Tìm chuỗi theo hệ điều hành trước, không có thì dùng khóa gốc.
pub fn tr(key: &str) -> gpui_kit::SharedString {
    let own = format!("{OS}.{key}");
    let text = rust_i18n::t!(&own);
    if text != own {
        text.to_string().into()
    } else {
        rust_i18n::t!(key).to_string().into()
    }
}

/// Chuỗi có tham số, ví dụ `trv("d_del_h", &[("abbr", "vn")])`.
pub fn trv(key: &str, args: &[(&str, &str)]) -> gpui_kit::SharedString {
    let mut text = tr(key).to_string();
    for (name, value) in args {
        text = text.replace(&format!("%{{{name}}}"), value);
    }
    text.into()
}

/// Chuỗi có số đếm. Khi số là 1 thì ưu tiên khóa `<khóa>_one`.
pub fn trn(key: &str, count: usize, args: &[(&str, &str)]) -> gpui_kit::SharedString {
    let one = format!("{key}_one");
    let key = if count == 1 && tr(&one) != one {
        one.as_str()
    } else {
        key
    };
    let count = count.to_string();
    let mut all = vec![("count", count.as_str())];
    all.extend_from_slice(args);
    trv(key, &all)
}

/// Điểm nối tạm của bản mẫu; các lời gọi được thay dần khi nối cấu hình và OS thật.
pub fn wire(id: &str) {
    let _ = id;
}

/// Có yêu cầu chạy chế độ chụp màn hình của design-check không.
pub fn driver_requested() -> bool {
    std::env::var_os("UKEYRS_SCREEN").is_some()
}

/// Dựng giao diện tham chiếu theo `UKEYRS_SCREEN`/`UKEYRS_LANG` cho design-check.
#[cfg(feature = "driver")]
pub fn run_driver(cx: &mut gpui_kit::App) {
    use gpui_kit::component::{Theme, ThemeRegistry};
    use gpui_kit::*;

    gpui_kit::init(cx);
    ThemeRegistry::global_mut(cx)
        .load_themes_from_str(include_str!("../theme/ukeyrs-dark.json"))
        .expect("theme");
    let theme = ThemeRegistry::global(cx)
        .themes()
        .get("UKeyRs Dark")
        .cloned()
        .expect("UKeyRs Dark");
    Theme::update(cx, |current| {
        current.apply_config(&theme);
        current.notification.max_items = 3;
        current.notification.width = px(330.);
    });
    let screen = std::env::var("UKEYRS_SCREEN").unwrap_or_else(|_| "main".into());
    let lang = std::env::var("UKEYRS_LANG").unwrap_or_else(|_| "vi".into());
    gpui_kit::component::set_locale(&lang);
    if std::env::var("GPUI_KIT_DRIVER").is_ok() {
        cx.set_reduce_motion(true);
    }
    fixtures::apply(&screen, cx);
    router::init(cx);
    shortcuts::init(cx);
    router::open_screen(&screen, cx);
    cx.activate(true);
}


