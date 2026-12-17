//! Windows の最小 OS 操作（設定画面・ファイル表示・URL）です。
//! Thao tác OS tối thiểu trên Windows (cài đặt, hiển thị tệp, URL).

use std::path::Path;

use ukeyrs_config::KeyCombo;
use ukeyrs_platform::{AppMetadata, PlatformHost, PlatformOutcome, ShortcutCheck, SourceStatus};

use super::build_info;
use super::{run_command, validate_config_path, validate_https_url};

/// Windows 向け `PlatformHost` 実装です。
/// Cài đặt `PlatformHost` cho Windows.
pub struct WindowsPlatformHost;

impl PlatformHost for WindowsPlatformHost {
    fn source_status(&self) -> SourceStatus {
        // TSF ブリッジは M3 で作るため、まだ確認済み状態はありません。
        // Cầu nối TSF được làm ở M3 nên chưa có trạng thái đã xác minh.
        SourceStatus::Unavailable
    }

    fn check_shortcut(&self, _combo: &KeyCombo) -> ShortcutCheck {
        ShortcutCheck::Unverified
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

    fn app_metadata(&self) -> AppMetadata {
        build_info::metadata()
    }
}
