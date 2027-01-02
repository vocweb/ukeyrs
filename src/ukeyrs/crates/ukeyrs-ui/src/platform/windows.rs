//! Windows の最小 OS 操作（設定画面・ファイル表示・URL）です。
//! Thao tác OS tối thiểu trên Windows (cài đặt, hiển thị tệp, URL).

use std::path::Path;

use ukeyrs_config::KeyCombo;
use ukeyrs_platform::{
    ActivationOutcome, ActivationReason, AppMetadata, PlatformHost, PlatformOutcome, ShortcutCheck,
    SourceStatus,
};

use super::build_info;
use super::{run_command, validate_config_path, validate_https_url};
use ukeyrs_platform::ShortcutConflict;

unsafe extern "C" {
    fn ukeyrs_active_profile() -> i32;
}

/// Windows 向け `PlatformHost` 実装です。
/// Cài đặt `PlatformHost` cho Windows.
pub struct WindowsPlatformHost;

impl PlatformHost for WindowsPlatformHost {
    fn source_status(&self) -> SourceStatus {
        // 言語だけでは、同じ言語の別のキーボードと区別できない。
        // Chỉ dựa vào ngôn ngữ sẽ không phân biệt được bàn phím khác cùng ngôn ngữ.
        match unsafe { ukeyrs_active_profile() } {
            1 => SourceStatus::Active,
            0 => SourceStatus::Inactive,
            _ => SourceStatus::Unverified,
        }
    }

    fn activate_input_source(&self, _reason: ActivationReason) -> ActivationOutcome {
        ActivationOutcome::Unsupported
    }

    fn check_shortcut(&self, combo: &KeyCombo) -> ShortcutCheck {
        if combo.reserved_on_windows() {
            ShortcutCheck::Conflict(ShortcutConflict::OsReserved)
        } else {
            ShortcutCheck::Available
        }
    }

    fn open_keyboard_settings(&self) -> PlatformOutcome {
        run_command("cmd", &["/C", "start", "", "ms-settings:regionlanguage"])
    }

    fn reveal_config_file(&self, path: &Path) -> PlatformOutcome {
        if let Err(reason) = validate_config_path(path) {
            return PlatformOutcome::Failed(reason);
        }
        let path_text = path.to_string_lossy();
        run_command(
            "explorer",
            &[format!("/select,{}", path_text.as_ref()).as_str()],
        )
    }

    fn open_url(&self, url: &str) -> PlatformOutcome {
        if let Err(reason) = validate_https_url(url) {
            return PlatformOutcome::Failed(reason);
        }
        run_command("cmd", &["/C", "start", "", url])
    }

    fn open_installed_apps(&self) -> PlatformOutcome {
        run_command("cmd", &["/C", "start", "", "ms-settings:appsfeatures"])
    }

    fn open_notification_settings(&self) -> PlatformOutcome {
        run_command("cmd", &["/C", "start", "", "ms-settings:notifications"])
    }

    fn app_metadata(&self) -> AppMetadata {
        build_info::metadata()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_switching_and_paste_are_not_mode_shortcuts() {
        for chord in ["meta+space", "ctrl+v", "alt+f4", "alt+tab"] {
            let combo = KeyCombo::parse(chord).unwrap();
            assert!(!WindowsPlatformHost.check_shortcut(&combo).is_available());
        }
        let combo = KeyCombo::parse("ctrl+alt+v").unwrap();
        assert!(WindowsPlatformHost.check_shortcut(&combo).is_available());
    }
}
