//! Real config/store bridge checks.

extern crate gpui_kit as gpui;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::TestAppContext;
use ukeyrs_config::{ConfigPaths, KeyCombo, MacroConfig};
use ukeyrs_platform::{
    ActivationOutcome, ActivationReason, AppMetadata, PlatformHost, PlatformOutcome, ShortcutCheck,
    SourceStatus,
};

use ukeyrs_ui::app::{self, AppState, AppStateInit};
use ukeyrs_ui::bridge;
use ukeyrs_ui::prefs;

static ACTIVATIONS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

struct MockPlatform(SourceStatus);
impl PlatformHost for MockPlatform {
    fn source_status(&self) -> SourceStatus {
        self.0
    }
    fn activate_input_source(&self, _: ActivationReason) -> ActivationOutcome {
        ACTIVATIONS.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        ActivationOutcome::Pending
    }
    fn check_shortcut(&self, _: &KeyCombo) -> ShortcutCheck {
        ShortcutCheck::Available
    }
    fn open_keyboard_settings(&self) -> PlatformOutcome {
        PlatformOutcome::Performed
    }
    fn reveal_config_file(&self, _: &Path) -> PlatformOutcome {
        PlatformOutcome::Performed
    }
    fn open_url(&self, _: &str) -> PlatformOutcome {
        PlatformOutcome::Performed
    }
    fn open_installed_apps(&self) -> PlatformOutcome {
        PlatformOutcome::Performed
    }
    fn open_notification_settings(&self) -> PlatformOutcome {
        PlatformOutcome::Performed
    }
    fn app_metadata(&self) -> AppMetadata {
        AppMetadata::default()
    }
}

fn install_with_paths(cx: &mut gpui::App, paths: ConfigPaths, source: SourceStatus) {
    AppState::install(
        cx,
        AppStateInit {
            paths,
            platform: Arc::new(MockPlatform(source)),
            ipc_timeout: Duration::from_millis(1),
            instance_guard: None,
        },
    )
    .expect("install config state");
    bridge::install(cx);
}

fn install(cx: &mut gpui::App, source: SourceStatus) {
    let dir = tempfile::tempdir().expect("tempdir");
    install_with_paths(cx, ConfigPaths::from_dir(dir.keep()), source);
}

fn block_config_file(paths: &ConfigPaths) {
    std::fs::create_dir_all(paths.config_file()).expect("block config path");
}

fn unblock_config_file(paths: &ConfigPaths) {
    std::fs::remove_dir(paths.config_file()).expect("unblock config path");
}

/// Ngôn ngữ giao diện là biến chung của tiến trình, nên các kiểm thử đổi nó phải chạy lần lượt.
/// 表示言語はプロセス全体で共有されるため、それを変えるテストは順番に実行する。
fn lock_locale() -> std::sync::MutexGuard<'static, ()> {
    static LOCALE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCALE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[gpui_kit::test]
fn prefs_update_persists_config_and_shortcut(cx: &mut TestAppContext) {
    let _locale = lock_locale();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(cx, SourceStatus::Inactive);

        prefs::update(cx, |p| {
            p.vietnamese = false;
            p.method = 1;
            p.charset = 2;
            p.tone = 1;
            p.flex = false;
            p.repeat = false;
            p.spell = false;
            p.restore = true;
            p.hotkey_on = false;
            p.hotkey = ["⌃", "⌥", "V"].iter().map(|v| (*v).into()).collect();
        });

        let config = &app::state(cx).config;
        assert!(!config.mode.is_vietnamese());
        assert_eq!(config.typing_method, ukeyrs_config::TypingMethod::Vni);
        assert_eq!(config.charset, ukeyrs_config::Charset::Tcvn3Abc);
        assert_eq!(config.tone_style, ukeyrs_config::ToneStyle::Classic);
        assert!(!config.flexible_marks);
        assert!(!config.repeat_key_removes_mark);
        assert!(!config.spell_check);
        assert!(config.auto_restore);
        assert!(!config.shortcut.enabled);
        assert_eq!(config.shortcut.combo.canonical(), "ctrl+alt+v");
    });
}

#[gpui_kit::test]
fn language_and_onboarding_persist_to_store(cx: &mut TestAppContext) {
    let _locale = lock_locale();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(cx, SourceStatus::Active);
        assert!(cx.global::<prefs::System>().source_active);
        assert!(cx.global::<prefs::System>().source_added);

        bridge::save_language(cx, "en").expect("save language");
        assert_eq!(
            app::state(cx).config.ui_language,
            ukeyrs_config::Language::En
        );

        bridge::complete_onboarding(cx).expect("complete onboarding");
        assert!(app::state(cx).config.onboarding_completed);

        let stored = app::state(cx).store.load().expect("reload").config;
        assert_eq!(stored.ui_language, ukeyrs_config::Language::En);
        assert!(stored.onboarding_completed);
        assert_eq!(stored.macros, MacroConfig::default());
    });
}

#[gpui_kit::test]
fn prefs_save_failure_keeps_value_and_retry_persists(cx: &mut TestAppContext) {
    let _locale = lock_locale();
    cx.update(|cx| {
        gpui_kit::init(cx);
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = ConfigPaths::from_dir(dir.keep());
        install_with_paths(cx, paths.clone(), SourceStatus::Inactive);
        block_config_file(&paths);

        prefs::update(cx, |p| p.flex = false);
        assert!(
            !prefs::get(cx).flex,
            "failed save must keep the new RAM value"
        );

        unblock_config_file(&paths);
        bridge::retry_save(cx).expect("retry prefs save");
        assert!(!app::state(cx).config.flexible_marks);
        assert!(
            !app::state(cx)
                .store
                .load()
                .expect("reload")
                .config
                .flexible_marks
        );
    });
}

#[gpui_kit::test]
fn pending_prefs_and_language_retry_together(cx: &mut TestAppContext) {
    let _locale = lock_locale();
    cx.update(|cx| {
        gpui_kit::init(cx);
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = ConfigPaths::from_dir(dir.keep());
        install_with_paths(cx, paths.clone(), SourceStatus::Inactive);
        block_config_file(&paths);

        prefs::update(cx, |p| p.flex = false);
        ukeyrs_ui::settings::set_language("en", cx);
        assert!(
            !prefs::get(cx).flex,
            "failed prefs save must keep the new RAM value"
        );
        assert_eq!(
            &*rust_i18n::locale(),
            "en",
            "failed language save must keep the new locale"
        );

        unblock_config_file(&paths);
        bridge::retry_save(cx).expect("retry pending saves");
        let config = app::state(cx).config.clone();
        assert!(!config.flexible_marks);
        assert_eq!(config.ui_language, ukeyrs_config::Language::En);
        let stored = app::state(cx).store.load().expect("reload").config;
        assert!(!stored.flexible_marks);
        assert_eq!(stored.ui_language, ukeyrs_config::Language::En);
        gpui_kit::component::set_locale("vi");
    });
}

#[gpui_kit::test]
fn later_save_flushes_pending_language(cx: &mut TestAppContext) {
    let _locale = lock_locale();
    cx.update(|cx| {
        gpui_kit::init(cx);
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = ConfigPaths::from_dir(dir.keep());
        install_with_paths(cx, paths.clone(), SourceStatus::Inactive);
        block_config_file(&paths);

        ukeyrs_ui::settings::set_language("en", cx);
        assert_eq!(
            &*rust_i18n::locale(),
            "en",
            "failed language save must keep the new locale"
        );
        unblock_config_file(&paths);

        prefs::update(cx, |p| p.flex = false);
        let config = app::state(cx).config.clone();
        assert!(!config.flexible_marks);
        assert_eq!(config.ui_language, ukeyrs_config::Language::En);
        let stored = app::state(cx).store.load().expect("reload").config;
        assert!(!stored.flexible_marks);
        assert_eq!(stored.ui_language, ukeyrs_config::Language::En);
        gpui_kit::component::set_locale("vi");
    });
}

#[gpui_kit::test]
fn automatic_activation_calls_the_os_once_and_repair_may_follow(cx: &mut TestAppContext) {
    let _locale = lock_locale();
    let calls = || ACTIVATIONS.load(std::sync::atomic::Ordering::SeqCst);
    let fresh = ActivationReason::FreshInstall;
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(cx, SourceStatus::Inactive);
        assert!(bridge::activate_source(cx, fresh));
        assert!(!bridge::activate_source(cx, fresh));
        assert_eq!(
            calls(),
            0,
            "the OS must not be called while App is borrowed"
        );
    });
    cx.run_until_parked();
    cx.update(|cx| {
        assert_eq!(calls(), 1);
        assert_eq!(
            bridge::activation_outcome(cx),
            Some(&ActivationOutcome::Pending)
        );
        assert!(!cx.global::<prefs::System>().source_active);
        assert!(!bridge::activate_source(cx, fresh));
        assert!(bridge::activate_source(cx, ActivationReason::UserRepair));
    });
    cx.run_until_parked();
    assert_eq!(calls(), 2);
}

#[gpui_kit::test]
fn turning_macros_off_keeps_the_list_for_later(cx: &mut TestAppContext) {
    let _locale = lock_locale();
    cx.update(|cx| {
        gpui_kit::init(cx);
        install(cx, SourceStatus::Inactive);
        let items = vec![("vn".to_string(), "Viet Nam".to_string())];
        prefs::update(cx, |p| p.macros_on = true);
        bridge::save_macros(cx, &items).expect("save macros");
        prefs::update(cx, |p| p.macros_on = false);
        app::reload_config_from_store(cx);
        assert!(!app::state(cx).config.macros.enabled);
        assert_eq!(bridge::load_macros(cx), items);
    });
}
