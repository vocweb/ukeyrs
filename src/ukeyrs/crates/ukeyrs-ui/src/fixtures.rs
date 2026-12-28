//! Dữ liệu mẫu cho từng màn hình, chỉ dùng khi so ảnh. Sản phẩm giữ nguyên tệp này để design-check chạy được.
use crate::prefs::{EXTENDED_APPROVED, Extended, Prefs, System};
use gpui_kit::*;

pub const MACROS: [(&str, &str); 4] = [("vn", "Việt Nam"), ("ko", "không"), ("dc", "được"), ("tks", "cảm ơn bạn")];
pub const SAMPLE: &str = "Gõ tiếng Việt nhanh và chính xác.";
pub const SAMPLE_VIQR: &str = "Go~ tie^'ng Vie^.t nhanh va` chi'nh xa'c.";
pub const SAMPLE_PLAIN: &str = "Go tieng Viet nhanh va chinh xac.";
pub const LOSSY_SOURCE: &str = "Họp tại 東京 lúc 9 giờ";
pub const LOSSY_RESULT: &str = "Häp t¹i ?? lóc 9 giê";

/// Đang ở chế độ chụp màn, tức là có đặt UKEYRS_SCREEN.
pub fn on() -> bool {
    std::env::var_os("UKEYRS_SCREEN").is_some()
}
/// Chữ mẫu khi chụp màn, giá trị thật khi chạy bình thường.
pub fn text(sample: &str, real: impl FnOnce() -> SharedString) -> SharedString {
    if on() { sample.to_string().into() } else { real() }
}

pub fn apply(screen: &str, cx: &mut App) {
    // Màn có đuôi -m2 là bản chưa có tính năng Mở rộng.
    cx.set_global(Extended(if on() { !screen.ends_with("-m2") } else { EXTENDED_APPROVED }));
    let screen = screen.trim_end_matches("-m2");
    let mut prefs = Prefs::default();
    let mut system = System {
        source_active: true,
        source_added: false,
        problem: None,
        framework: Default::default(),
    };
    match screen {
        "main-direct" | "hud-e" => prefs.vietnamese = false,
        "main-inactive" | "settings-general-inactive" => system.source_active = false,
        "settings-typing" | "settings-search" => prefs.spell = true,
        "settings-shortcuts-off" => prefs.hotkey_on = false,
        "settings-macro" | "settings-macro-empty" => prefs.macros_on = true,
        "onboarding2-added" | "onboarding3" | "onboarding4" => system.source_added = true,
        _ => {}
    }
    if ["dlg-macro", "dlg-delete", "dlg-import", "dlg-duplicates", "dlg-export"].iter().any(|s| screen.starts_with(s)) {
        prefs.macros_on = true;
    }
    if let Some(ix) = screen.strip_prefix("settings-framework-") {
        system.problem = ix.parse().ok();
    }
    cx.set_global(prefs);
    cx.set_global(system);
}
