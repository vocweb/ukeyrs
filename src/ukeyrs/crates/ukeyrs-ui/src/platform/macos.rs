//! macOS の公開 TIS API による入力ソース状態と OS 操作です。
//! Trạng thái nguồn nhập qua API TIS công khai và thao tác OS trên macOS.

use std::path::Path;

use ukeyrs_config::KeyCombo;
use ukeyrs_platform::{
    AppMetadata, PlatformHost, PlatformOutcome, ShortcutCheck, ShortcutConflict, SourceStatus,
};

use super::build_info;
use super::{run_command, validate_config_path, validate_https_url};

/// UKeyRs 入力ソースの識別子です（M2 の IMK バンドルと一致させます）。
/// Mã nhận diện nguồn nhập UKeyRs (khớp với gói IMK ở M2).
pub const UKEYRS_INPUT_SOURCE_ID: &str = "com.vocweb.inputmethod.ukeyrs";

/// UKeyRs 入力モードの TIS 識別子です（単一モードの input method 用）。
/// Mã TIS của chế độ nhập UKeyRs (dùng cho input method một mode).
pub const UKEYRS_INPUT_MODE_ID: &str = "com.vocweb.inputmethod.ukeyrs.vietnamese";

/// 現在の入力ソースが UKeyRs 本体またはその入力モードか判定します。
/// Kiểm tra nguồn nhập hiện tại có phải UKeyRs hoặc mode nhập của nó hay không.
#[must_use]
pub fn is_ukeyrs_input_source_id(id: &str) -> bool {
    id == UKEYRS_INPUT_SOURCE_ID
        || id == UKEYRS_INPUT_MODE_ID
        || id.starts_with("com.vocweb.inputmethod.ukeyrs.")
}

/// macOS の既定ショートカットとして OS が予約する組み合わせです。
/// Các tổ hợp macOS mặc định do hệ điều hành giữ.
const MACOS_RESERVED_COMBOS: &[&str] = &[
    "ctrl+space",
    "ctrl+alt+space",
    "meta+space",
    "meta+tab",
    "shift+meta+3",
    "shift+meta+4",
    "shift+meta+5",
    "meta+q",
    "ctrl+meta+q",
    "alt+meta+escape",
];

/// macOS 向け `PlatformHost` 実装です。
/// Cài đặt `PlatformHost` cho macOS.
pub struct MacPlatformHost;

impl PlatformHost for MacPlatformHost {
    fn source_status(&self) -> SourceStatus {
        match query_current_input_source_id() {
            Some(id) if is_ukeyrs_input_source_id(&id) => SourceStatus::Active,
            Some(_) => SourceStatus::Inactive,
            None => SourceStatus::Unverified,
        }
    }

    fn check_shortcut(&self, combo: &KeyCombo) -> ShortcutCheck {
        if MACOS_RESERVED_COMBOS.iter().any(|reserved| {
            KeyCombo::parse(reserved)
                .map(|parsed| parsed == *combo)
                .unwrap_or(false)
        }) {
            ShortcutCheck::Conflict(ShortcutConflict::OsReserved)
        } else {
            ShortcutCheck::Available
        }
    }

    fn open_keyboard_settings(&self) -> PlatformOutcome {
        run_command(
            "/usr/bin/open",
            &["x-apple.systempreferences:com.apple.Keyboard-Settings.extension"],
        )
    }

    fn reveal_config_file(&self, path: &Path) -> PlatformOutcome {
        if let Err(reason) = validate_config_path(path) {
            return PlatformOutcome::Failed(reason);
        }
        let path_text = path.to_string_lossy();
        run_command("/usr/bin/open", &["-R", path_text.as_ref()])
    }

    fn open_url(&self, url: &str) -> PlatformOutcome {
        if let Err(reason) = validate_https_url(url) {
            return PlatformOutcome::Failed(reason);
        }
        run_command("/usr/bin/open", &[url])
    }

    fn open_installed_apps(&self) -> PlatformOutcome {
        let Ok(exe) = std::env::current_exe() else {
            return PlatformOutcome::Unavailable;
        };
        let mut package = exe.clone();
        for ancestor in exe.ancestors() {
            if ancestor.extension().is_some_and(|ext| ext == "app") {
                package = ancestor.to_path_buf();
                break;
            }
        }
        self.reveal_config_file(&package)
    }

    fn open_notification_settings(&self) -> PlatformOutcome {
        run_command(
            "/usr/bin/open",
            &["x-apple.systempreferences:com.apple.Notifications-Settings.extension"],
        )
    }

    fn app_metadata(&self) -> AppMetadata {
        build_info::metadata()
    }
}

fn query_current_input_source_id() -> Option<String> {
    carbon::current_input_source_id()
}

mod carbon {
    use std::ffi::c_void;

    type CfTypeRef = *const c_void;

    const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

    #[link(name = "Carbon", kind = "framework")]
    unsafe extern "C" {
        fn TISCopyCurrentKeyboardInputSource() -> CfTypeRef;
        fn TISGetInputSourceProperty(source: CfTypeRef, property_key: CfTypeRef) -> CfTypeRef;
        static kTISPropertyInputSourceID: CfTypeRef;
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFStringGetCString(
            string: CfTypeRef,
            buffer: *mut u8,
            buffer_size: isize,
            encoding: u32,
        ) -> u8;
        fn CFRelease(value: CfTypeRef);
    }

    pub(super) fn current_input_source_id() -> Option<String> {
        // 安全性: TIS API は公開 C API で、返る CFTypeRef は呼び出し後に所有権を持ちます。
        // An toàn: TIS API là C API công khai, CFTypeRef trả về thuộc quyền sở hữu của nơi gọi.
        let source = unsafe { TISCopyCurrentKeyboardInputSource() };
        if source.is_null() {
            return None;
        }
        // 安全性: キー定数は Carbon が公開する有効な CFStringRef です。
        // An toàn: Hằng khóa là CFStringRef công khai hợp lệ của Carbon.
        let property_key = unsafe { kTISPropertyInputSourceID };
        // 安全性: source が生きている間だけプロパティ参照を取得します。
        // An toàn: Chỉ lấy tham chiếu thuộc tính khi source còn sống.
        let property = unsafe { TISGetInputSourceProperty(source, property_key) };
        let mut result = None;
        if !property.is_null() {
            let mut buffer = [0_u8; 256];
            // 安全性: 出力バッファはローカルで、サイズを正しく渡します。
            // An toàn: Bộ đệm đầu ra cục bộ và kích thước được truyền đúng.
            let ok = unsafe {
                CFStringGetCString(
                    property,
                    buffer.as_mut_ptr(),
                    buffer.len() as isize,
                    K_CF_STRING_ENCODING_UTF8,
                )
            };
            if ok != 0
                && let Some(end) = buffer.iter().position(|byte| *byte == 0)
            {
                result = std::str::from_utf8(&buffer[..end]).ok().map(str::to_string);
            }
        }
        // 安全性: TISCopyCurrentKeyboardInputSource が返した所有参照を一度だけ解放します。
        // An toàn: Giải phóng đúng một lần tham chiếu sở hữu do TISCopyCurrentKeyboardInputSource trả về.
        unsafe {
            CFRelease(source);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_id_matches_parent_or_mode_prefix_only() {
        assert!(is_ukeyrs_input_source_id(UKEYRS_INPUT_SOURCE_ID));
        assert!(is_ukeyrs_input_source_id(UKEYRS_INPUT_MODE_ID));
        assert!(is_ukeyrs_input_source_id(
            "com.vocweb.inputmethod.ukeyrs.other"
        ));
        assert!(!is_ukeyrs_input_source_id("com.vocweb.inputmethod.ukeyrs2"));
        assert!(!is_ukeyrs_input_source_id("com.apple.keylayout.US"));
    }
}
