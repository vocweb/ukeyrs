//! Linux の最小 OS 操作（設定画面・ファイル表示・URL）です。
//! Thao tác OS tối thiểu trên Linux (cài đặt, hiển thị tệp, URL).

use std::path::Path;

use ukeyrs_config::KeyCombo;
use ukeyrs_platform::{
    ActivationOutcome, ActivationReason, AppMetadata, PlatformHost, PlatformOutcome, ShortcutCheck,
    SourceStatus,
};

use super::build_info;
use super::{run_command, validate_config_path, validate_https_url};

/// Linux 向け `PlatformHost` 実装です。
/// Cài đặt `PlatformHost` cho Linux.
pub struct LinuxPlatformHost;

impl PlatformHost for LinuxPlatformHost {
    fn source_status(&self) -> SourceStatus {
        // Fcitx5 ブリッジは M3 で作るため、まだ確認済み状態はありません。
        // Cầu nối Fcitx5 được làm ở M3 nên chưa có trạng thái đã xác minh.
        SourceStatus::Unavailable
    }

    fn activate_input_source(&self, _reason: ActivationReason) -> ActivationOutcome {
        ActivationOutcome::Unsupported
    }

    fn check_shortcut(&self, _combo: &KeyCombo) -> ShortcutCheck {
        ShortcutCheck::Unverified
    }

    fn open_keyboard_settings(&self) -> PlatformOutcome {
        PlatformOutcome::Unavailable
    }

    fn reveal_config_file(&self, path: &Path) -> PlatformOutcome {
        if let Err(reason) = validate_config_path(path) {
            return PlatformOutcome::Failed(reason);
        }
        let Some(parent) = path.parent() else {
            return PlatformOutcome::Failed("config path has no parent".into());
        };
        let parent_text = parent.to_string_lossy();
        run_command("xdg-open", &[parent_text.as_ref()])
    }

    fn open_url(&self, url: &str) -> PlatformOutcome {
        if let Err(reason) = validate_https_url(url) {
            return PlatformOutcome::Failed(reason);
        }
        run_command("xdg-open", &[url])
    }

    fn open_installed_apps(&self) -> PlatformOutcome {
        PlatformOutcome::Unavailable
    }

    fn open_notification_settings(&self) -> PlatformOutcome {
        PlatformOutcome::Unavailable
    }

    fn app_metadata(&self) -> AppMetadata {
        build_info::metadata()
    }
}
