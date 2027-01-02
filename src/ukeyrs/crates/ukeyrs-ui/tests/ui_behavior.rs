//! Kiểm chứng hành vi UI bằng cửa sổ headless.
//! ヘッドレスウィンドウによる UI 動作の検証。

extern crate gpui_kit as gpui;

use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::component::WindowExt as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Context, IntoElement, Render, Role, TestAppContext,
    VisualTestContext, Window, div,
};
use ukeyrs_config::{ConfigPaths, KeyCombo};
use ukeyrs_platform::{
    ActivationOutcome, ActivationReason, AppMetadata, PlatformHost, PlatformOutcome, ShortcutCheck,
    SourceStatus,
};
use ukeyrs_ui::app::{AppState, AppStateInit};
use ukeyrs_ui::licenses::Licenses;
use ukeyrs_ui::router::{self, Kind};
use ukeyrs_ui::{bridge, prefs};

struct MockPlatform;
impl PlatformHost for MockPlatform {
    fn source_status(&self) -> SourceStatus {
        SourceStatus::Inactive
    }
    fn activate_input_source(&self, _: ActivationReason) -> ActivationOutcome {
        ActivationOutcome::Unsupported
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

struct Empty;
impl Render for Empty {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

#[gpui_kit::test]
fn save_failure_opens_dialog_from_window_event(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().expect("tempdir");
    let paths = ConfigPaths::from_dir(dir.keep());
    cx.update(|cx| {
        gpui_kit::init(cx);
        AppState::install(
            cx,
            AppStateInit {
                paths: paths.clone(),
                platform: Arc::new(MockPlatform),
                ipc_timeout: Duration::from_millis(1),
                instance_guard: None,
            },
        )
        .expect("install config state");
        bridge::install(cx);
        std::fs::create_dir_all(paths.config_file()).expect("block config path");
    });
    let window: AnyWindowHandle = cx
        .add_window(|window, cx| {
            let view = cx.new(|_| Empty);
            gpui_kit::base::Root::new(view, window, cx)
        })
        .into();
    cx.update_window(window, |_, window, _| window.activate_window())
        .unwrap();
    cx.update_window(window, |_, _window, cx| {
        prefs::update(cx, |p| p.flex = false);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(window, |_, window, cx| {
        assert!(!prefs::get(cx).flex);
        assert!(
            window.has_active_dialog(cx),
            "DLG-DISK should open after deferred effect"
        );
    })
    .unwrap();
}

#[gpui_kit::test]
fn window_titles_follow_language_after_refresh(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        bridge::install_theme(cx);
        gpui_kit::component::set_locale("vi");
        router::init(cx);
        router::open(Kind::Licenses, cx);
    });
    cx.run_until_parked();
    let handle = cx
        .update(|cx| cx.windows().into_iter().next())
        .expect("licenses window");
    let mut visual = VisualTestContext::from_window(handle, cx);
    assert_eq!(
        visual.window_title(),
        Some(ukeyrs_ui::tr("lc_title").to_string())
    );

    visual.update(|_window, cx| {
        bridge::save_language(cx, "en").expect("save language");
        router::refresh_window_titles(cx);
    });
    visual.run_until_parked();
    assert_eq!(
        visual.window_title(),
        Some(ukeyrs_ui::tr("lc_title").to_string())
    );
    gpui_kit::component::set_locale("vi");
}

#[gpui_kit::test]
fn licenses_rows_are_keyboard_selectable(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        ukeyrs_ui::bridge::install_theme(cx);
        gpui_kit::component::set_locale("vi");
    });
    let window: AnyWindowHandle = cx
        .add_window(|window, cx| Licenses::new("", window, cx))
        .into();
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find(0usize).selected(), Some(true));
        assert_eq!(window.find(1usize).selected(), Some(false));
        assert_eq!(window.find(0usize).role(), Some(Role::Button));

        for _ in 0..4 {
            if window.find(0usize).focused() == Some(true) {
                break;
            }
            window.focus_next(cx);
            window.render_frame(cx);
        }
        assert_eq!(window.find(0usize).focused(), Some(true));

        window.focus_next(cx);
        window.render_frame(cx);
        assert_eq!(window.find(1usize).focused(), Some(true));

        window.press("enter", cx);
        assert_eq!(window.find(0usize).selected(), Some(false));
        assert_eq!(window.find(1usize).selected(), Some(true));

        window.press("space", cx);
        assert_eq!(window.find(0usize).selected(), Some(false));
        assert_eq!(window.find(1usize).selected(), Some(true));
    })
    .unwrap();
}
