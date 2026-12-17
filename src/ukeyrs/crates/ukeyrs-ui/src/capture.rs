//! ドライバー機能限定のビジュアル比較用フィクスチャです。
//! Fixture so sánh thị giác chỉ bật cùng tính năng driver.

use std::path::Path;
use std::sync::Arc;

use gpui_kit::App;
use ukeyrs_platform::{
    AppMetadata, PlatformHost, PlatformOutcome, ShortcutCheck, ShortcutConflict, SourceStatus,
};

use crate::app::state_mut;
use crate::i18n;
use crate::platform::build_info;
use crate::routes::SettingsSection;
use crate::windows::{self, WindowKind};

struct CapturePlatformHost {
    source: SourceStatus,
    shortcut_check: String,
}

impl PlatformHost for CapturePlatformHost {
    fn source_status(&self) -> SourceStatus {
        self.source
    }

    fn check_shortcut(&self, _combo: &ukeyrs_config::KeyCombo) -> ShortcutCheck {
        match self.shortcut_check.as_str() {
            "conflict" => ShortcutCheck::Conflict(ShortcutConflict::OsReserved),
            "unverified" => ShortcutCheck::Unverified,
            _ => ShortcutCheck::Available,
        }
    }

    fn open_keyboard_settings(&self) -> PlatformOutcome {
        PlatformOutcome::Performed
    }

    fn reveal_config_file(&self, _path: &Path) -> PlatformOutcome {
        PlatformOutcome::Performed
    }

    fn open_url(&self, _url: &str) -> PlatformOutcome {
        PlatformOutcome::Performed
    }

    fn app_metadata(&self) -> AppMetadata {
        build_info::metadata()
    }
}

fn parse_screen(
    screen: &str,
    state: &str,
) -> Option<(WindowKind, bool, bool, bool, Option<SettingsSection>, usize)> {
    let mode_e = state.contains("mode_e");
    let source_inactive = state.contains("source_inactive");
    let lang_en = state.contains("lang_en");
    let mut onboarding_step = 0_usize;
    let section = match screen {
        "main" => None,
        "onboarding" => {
            let tokens: Vec<&str> = state.split('_').collect();
            for (index, token) in tokens.iter().enumerate() {
                let number = if *token == "step" {
                    tokens.get(index + 1).copied()
                } else {
                    token.strip_prefix("step")
                };
                if let Some(number) = number
                    && let Ok(step) = number.parse::<usize>()
                    && (1..=4).contains(&step)
                {
                    onboarding_step = step - 1;
                }
            }
            None
        }
        "settings-general" => Some(SettingsSection::General),
        "settings-typing" => Some(SettingsSection::Typing),
        "settings-shortcuts" => Some(SettingsSection::Shortcuts),
        "settings-privacy" => Some(SettingsSection::Privacy),
        "settings-about" => Some(SettingsSection::About),
        _ => return None,
    };
    let kind = if screen == "main" {
        WindowKind::Main
    } else if screen == "onboarding" {
        WindowKind::Onboarding
    } else {
        WindowKind::Settings
    };
    Some((
        kind,
        mode_e,
        source_inactive,
        lang_en,
        section,
        onboarding_step,
    ))
}

/// 環境変数に応じて比較用ウィンドウを開きます。処理した場合 `true` を返します。
/// Mở cửa sổ so sánh theo biến môi trường; trả `true` nếu đã xử lý.
pub fn apply_driver_fixture(cx: &mut App) -> bool {
    let Ok(screen) = std::env::var("UKEYRS_CAPTURE_SCREEN") else {
        return false;
    };
    let state = std::env::var("UKEYRS_CAPTURE_STATE").unwrap_or_else(|_| "default".into());
    let Some((kind, mode_e, source_inactive, lang_en, section, onboarding_step)) =
        parse_screen(&screen, &state)
    else {
        return false;
    };

    let source = if source_inactive {
        SourceStatus::Inactive
    } else {
        SourceStatus::Active
    };
    let shortcut_check =
        std::env::var("UKEYRS_CAPTURE_SHORTCUT_CHECK").unwrap_or_else(|_| "available".into());
    let app_state = state_mut(cx);
    app_state.platform = Arc::new(CapturePlatformHost {
        source,
        shortcut_check,
    });
    if mode_e {
        app_state.config.mode = ukeyrs_config::InputMode::Direct;
    }
    if lang_en {
        app_state.config.ui_language = ukeyrs_config::Language::En;
    }
    if let Some(section) = section {
        app_state.settings_section = section;
    }
    if lang_en {
        i18n::set_locale(cx, i18n::Locale::En);
    }
    windows::open_window_configured(kind, cx, move |view| {
        view.onboarding_step = onboarding_step;
    });
    true
}
