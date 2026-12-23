//! ナビゲーション・ウィンドウ・初回オンボーディングの UI 統合テストです。
//! Kiểm thử tích hợp điều hướng cửa sổ, đơn phiên và onboarding lần đầu.

extern crate gpui_kit as gpui;

use std::path::Path;
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{TestAppContext, VisualTestContext, px, size};
use ukeyrs_config::{
    AppConfig, ConfigChannel, ConfigIpcServer, ConfigPaths, ConfigStore, InputMode, KeyCombo,
    Language,
};
use ukeyrs_platform::{
    AppMetadata, PlatformHost, PlatformOutcome, ShortcutCheck, ShortcutConflict, SourceStatus,
};
use ukeyrs_ui::app::{
    self, AppState, AppStateInit, BridgeSyncState, open_settings, state, update_config,
};
use ukeyrs_ui::i18n::{self, Locale};
use ukeyrs_ui::routes::SettingsSection;
use ukeyrs_ui::windows::{self, WindowKind};

struct MockPlatform {
    source: AtomicU8,
    conflict_combo: Option<String>,
}

impl MockPlatform {
    fn new(source: SourceStatus) -> Self {
        let platform = Self {
            source: AtomicU8::new(0),
            conflict_combo: None,
        };
        platform.set_source(source);
        platform
    }

    #[allow(dead_code)]
    fn with_conflict(mut self, combo: &str) -> Self {
        self.conflict_combo = Some(combo.to_string());
        self
    }

    fn set_source(&self, source: SourceStatus) {
        let value = match source {
            SourceStatus::Active => 0,
            SourceStatus::Inactive => 1,
            SourceStatus::Unavailable => 2,
            SourceStatus::Unverified => 3,
        };
        self.source.store(value, Ordering::SeqCst);
    }
}

impl PlatformHost for MockPlatform {
    fn source_status(&self) -> SourceStatus {
        match self.source.load(Ordering::SeqCst) {
            0 => SourceStatus::Active,
            1 => SourceStatus::Inactive,
            2 => SourceStatus::Unavailable,
            _ => SourceStatus::Unverified,
        }
    }

    fn check_shortcut(&self, combo: &KeyCombo) -> ShortcutCheck {
        if self.conflict_combo.as_deref() == Some(combo.canonical().as_str()) {
            ShortcutCheck::Conflict(ShortcutConflict::OsReserved)
        } else {
            ShortcutCheck::Available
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
        AppMetadata {
            name: "UKeyRs".into(),
            version: "0.1.0".into(),
            build: "test-build".into(),
            arch: "test-arm64".into(),
            license: "MIT".into(),
            source_url: "https://github.com/vocweb/ukeyrs".into(),
            notices_url: "https://github.com/vocweb/ukeyrs/blob/develop/NOTICE".into(),
        }
    }
}

static NAVIGATION_SERIAL: Mutex<()> = Mutex::new(());

struct Harness {
    _serial: MutexGuard<'static, ()>,
    _dir: tempfile::TempDir,
    _server: Option<ConfigIpcServer>,
    paths: ConfigPaths,
    store: ConfigStore,
    platform: Arc<MockPlatform>,
    channel: Arc<ConfigChannel>,
}

impl Harness {
    fn new(
        cx: &mut TestAppContext,
        source: SourceStatus,
        preset: Option<impl FnOnce(&mut AppConfig)>,
        ipc_timeout: Duration,
        with_bridge: bool,
    ) -> Self {
        let serial = NAVIGATION_SERIAL
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        cx.update(ukeyrs_ui::init);
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = ConfigPaths::from_dir(dir.path().join("profile"));
        let store = ConfigStore::new(paths.clone());
        let loaded = if let Some(preset) = preset {
            store
                .update(0, |config| {
                    preset(config);
                    Ok(())
                })
                .expect("preset config")
        } else {
            store.load().expect("load default").config
        };
        let channel = Arc::new(ConfigChannel::new(loaded));
        let server = with_bridge.then(|| {
            ConfigIpcServer::start(paths.ipc_endpoint(), Arc::clone(&channel)).expect("server")
        });
        let platform = Arc::new(MockPlatform::new(source));
        let platform_dyn: Arc<dyn PlatformHost> = platform.clone();
        let paths_for_install = paths.clone();
        cx.update(|cx| {
            AppState::install(
                cx,
                AppStateInit {
                    paths: paths_for_install,
                    platform: platform_dyn,
                    ipc_timeout,
                    instance_guard: None,
                },
            )
            .expect("install state");
            app::open_initial_window(cx);
        });
        cx.run_until_parked();
        Self {
            _serial: serial,
            _dir: dir,
            _server: server,
            paths,
            store,
            platform,
            channel,
        }
    }

    fn entry(&self, cx: &mut TestAppContext, kind: WindowKind) -> gpui_kit::AnyWindowHandle {
        cx.update(|cx| {
            AppState::window_entry(cx, kind)
                .expect("window open")
                .window
        })
    }

    fn visual(&self, cx: &mut TestAppContext, kind: WindowKind) -> VisualTestContext {
        VisualTestContext::from_window(self.entry(cx, kind), cx)
    }
}

fn wait_for_sync(cx: &mut TestAppContext, _expected: u64) -> BridgeSyncState {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        cx.run_until_parked();
        let sync = cx.update(|cx| state(cx).bridge_sync.clone());
        if matches!(
            sync,
            BridgeSyncState::Applied(_) | BridgeSyncState::Failed { .. }
        ) {
            return sync;
        }
        if Instant::now() >= deadline {
            return sync;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[gpui_kit::test]
fn first_run_opens_onboarding_at_design_size_and_title(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        SourceStatus::Inactive,
        None::<fn(&mut AppConfig)>,
        Duration::from_millis(500),
        true,
    );
    assert_eq!(
        cx.update(AppState::open_window_kinds),
        vec![WindowKind::Onboarding]
    );
    let mut vcx = harness.visual(cx, WindowKind::Onboarding);
    let viewport = vcx.update(|window, _| window.viewport_size());
    assert_eq!(viewport, size(px(680.), px(500.)));
    assert_eq!(
        vcx.window_title().as_deref(),
        Some(i18n::translate("onboarding.title").as_str())
    );
    assert_eq!(
        windows::design_size(WindowKind::Onboarding),
        (px(680.), px(500.))
    );
    assert_eq!(
        windows::design_size(WindowKind::Settings),
        (px(820.), px(700.))
    );
    assert_eq!(windows::design_size(WindowKind::Main), (px(460.), px(450.)));
}

#[gpui_kit::test]
fn onboarding_finish_marks_config_opens_main_and_acks_bridge(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        SourceStatus::Active,
        None::<fn(&mut AppConfig)>,
        Duration::from_millis(500),
        true,
    );
    let mut onboarding = harness.visual(cx, WindowKind::Onboarding);
    for _ in 0..3 {
        onboarding.update(|window, cx| {
            window.render_frame(cx);
            window.click("onboarding-next", cx);
        });
        cx.run_until_parked();
    }
    onboarding.update(|window, cx| {
        window.render_frame(cx);
        window.click("onboarding-finish", cx);
    });
    cx.run_until_parked();

    let sync = wait_for_sync(cx, 1);
    assert_eq!(sync, BridgeSyncState::Applied(1));
    assert_eq!(harness.channel.revision(), 1);
    assert_eq!(harness.channel.snapshot().revision, 1);
    let loaded = harness.store.load().expect("reload config").config;
    assert!(loaded.onboarding_completed);
    assert_eq!(loaded.revision, 1);

    assert_eq!(
        cx.update(AppState::open_window_kinds),
        vec![WindowKind::Main]
    );
    let mut main = harness.visual(cx, WindowKind::Main);
    assert_eq!(
        main.update(|window, _| window.viewport_size()),
        size(px(460.), px(450.))
    );
    assert_eq!(
        main.window_title().as_deref(),
        Some(i18n::translate("main.title").as_str())
    );
}

#[gpui_kit::test]
fn closing_onboarding_midway_does_not_mark_completed(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        SourceStatus::Inactive,
        None::<fn(&mut AppConfig)>,
        Duration::from_millis(500),
        true,
    );
    cx.update(|cx| windows::close_window(WindowKind::Onboarding, cx));
    cx.run_until_parked();
    assert!(cx.update(AppState::open_window_kinds).is_empty());
    let loaded = harness.store.load().expect("reload").config;
    assert!(!loaded.onboarding_completed);
    assert_eq!(loaded.revision, 0);
    assert_eq!(harness.channel.revision(), 0);
}

#[gpui_kit::test]
fn completed_onboarding_opens_main_with_saved_locale(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        SourceStatus::Active,
        Some(|config: &mut AppConfig| {
            config.onboarding_completed = true;
            config.ui_language = Language::En;
        }),
        Duration::from_millis(500),
        true,
    );
    assert_eq!(
        cx.update(AppState::open_window_kinds),
        vec![WindowKind::Main]
    );
    let mut main = harness.visual(cx, WindowKind::Main);
    assert_eq!(
        main.window_title().as_deref(),
        Some(i18n::translate_for(Locale::En, "main.title").as_str())
    );
    let locale = main.cx.update(|cx| i18n::current(cx));
    assert_eq!(locale, Locale::En);
}

#[gpui_kit::test]
fn settings_navigation_switches_section_and_reopens_when_closed(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        SourceStatus::Active,
        Some(|config: &mut AppConfig| {
            config.onboarding_completed = true;
        }),
        Duration::from_millis(500),
        true,
    );
    cx.update(|cx| open_settings(cx, SettingsSection::General));
    cx.run_until_parked();
    assert_eq!(
        cx.update(AppState::open_window_kinds),
        vec![WindowKind::Main, WindowKind::Settings]
    );
    let mut settings = harness.visual(cx, WindowKind::Settings);
    assert_eq!(
        settings.update(|window, _| window.viewport_size()),
        size(px(820.), px(700.))
    );
    assert_eq!(
        settings.window_title().as_deref(),
        Some(i18n::translate("settings.title").as_str())
    );

    settings.update(|window, cx| window.click("settings-nav-keyboard", cx));
    assert_eq!(
        cx.update(|cx| state(cx).settings_section),
        SettingsSection::Typing
    );
    settings.update(|window, cx| window.render_frame(cx));
    settings.update(|window, cx| window.click("settings-nav-shield-check", cx));
    assert_eq!(
        cx.update(|cx| state(cx).settings_section),
        SettingsSection::Privacy
    );
    settings.update(|window, cx| window.click("settings-nav-settings-2", cx));
    assert_eq!(
        cx.update(|cx| state(cx).settings_section),
        SettingsSection::General
    );
    assert_eq!(
        cx.update(AppState::open_window_kinds),
        vec![WindowKind::Main, WindowKind::Settings]
    );

    cx.update(|cx| windows::close_window(WindowKind::Settings, cx));
    cx.run_until_parked();
    assert_eq!(
        cx.update(AppState::open_window_kinds),
        vec![WindowKind::Main]
    );
    cx.update(|cx| open_settings(cx, SettingsSection::About));
    cx.run_until_parked();
    assert_eq!(
        cx.update(AppState::open_window_kinds),
        vec![WindowKind::Main, WindowKind::Settings]
    );
    assert_eq!(
        cx.update(|cx| state(cx).settings_section),
        SettingsSection::About
    );
}

#[gpui_kit::test]
fn language_change_applies_immediately_and_refreshes_titles(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        SourceStatus::Active,
        Some(|config: &mut AppConfig| {
            config.onboarding_completed = true;
        }),
        Duration::from_millis(500),
        true,
    );
    let main = harness.visual(cx, WindowKind::Main);
    cx.update(|cx| {
        update_config(cx, |config| {
            config.ui_language = Language::En;
        })
        .expect("update language");
    });
    assert_eq!(main.cx.update(|cx| i18n::current(cx)), Locale::En);
    let sync = wait_for_sync(cx, 2);
    assert_eq!(sync, BridgeSyncState::Applied(2));
    let mut main = harness.visual(cx, WindowKind::Main);
    assert_eq!(
        main.window_title().as_deref(),
        Some(i18n::translate_for(Locale::En, "main.title").as_str())
    );
    assert_eq!(harness.channel.snapshot().ui_language, Language::En);
}

#[gpui_kit::test]
fn config_change_without_bridge_ack_is_not_reported_applied(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        SourceStatus::Active,
        Some(|config: &mut AppConfig| {
            config.onboarding_completed = true;
        }),
        Duration::from_millis(25),
        false,
    );
    cx.update(|cx| {
        update_config(cx, |config| {
            config.flexible_marks = false;
        })
        .expect("update without bridge");
    });
    let pending = cx.update(|cx| state(cx).bridge_sync.clone());
    assert!(matches!(pending, BridgeSyncState::Pending(_)));
    let sync = wait_for_sync(cx, 2);
    assert!(
        matches!(sync, BridgeSyncState::Failed { .. }),
        "without bridge ack the state must not become Applied: {sync:?}"
    );
    let loaded = harness.store.load().expect("reload").config;
    assert!(!loaded.flexible_marks);
    assert_eq!(loaded.revision, 2);
}

#[gpui_kit::test]
fn config_update_reloads_external_imk_write_before_retry(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        SourceStatus::Active,
        Some(|config: &mut AppConfig| {
            config.onboarding_completed = true;
        }),
        Duration::from_millis(500),
        true,
    );
    let initial_revision = harness.store.load().expect("load").config.revision;
    let external = harness
        .store
        .update(initial_revision, |config| {
            config.mode = InputMode::Direct;
            Ok(())
        })
        .expect("external write");
    assert_eq!(external.revision, initial_revision + 1);
    assert_eq!(cx.update(|cx| state(cx).config.mode), InputMode::Vietnamese);
    cx.update(|cx| {
        let updated = update_config(cx, |config| {
            config.flexible_marks = false;
        })
        .expect("retry after external write");
        assert_eq!(updated.mode, InputMode::Direct);
        assert!(!updated.flexible_marks);
    });
    let loaded = harness.store.load().expect("load").config;
    assert_eq!(loaded.mode, InputMode::Direct);
    assert!(!loaded.flexible_marks);
    assert_eq!(loaded.revision, initial_revision + 2);
    let _ = harness.channel;
}

#[gpui_kit::test]
fn activate_main_window_focuses_existing_or_opens_when_missing(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        SourceStatus::Active,
        Some(|config: &mut AppConfig| {
            config.onboarding_completed = true;
        }),
        Duration::from_millis(500),
        true,
    );
    let first_main = harness.entry(cx, WindowKind::Main);
    cx.update(windows::activate_main_window);
    cx.run_until_parked();
    let again = harness.entry(cx, WindowKind::Main);
    assert_eq!(first_main.window_id(), again.window_id());
    assert_eq!(
        cx.update(AppState::open_window_kinds),
        vec![WindowKind::Main]
    );

    cx.update(|cx| windows::close_window(WindowKind::Main, cx));
    cx.update(|cx| open_settings(cx, SettingsSection::General));
    cx.run_until_parked();
    assert_eq!(
        cx.update(AppState::open_window_kinds),
        vec![WindowKind::Settings]
    );
    cx.update(windows::activate_main_window);
    cx.run_until_parked();
    assert_eq!(
        cx.update(AppState::open_window_kinds),
        vec![WindowKind::Main, WindowKind::Settings]
    );
    let _ = &harness.platform;
    let _ = &harness.paths;
}
