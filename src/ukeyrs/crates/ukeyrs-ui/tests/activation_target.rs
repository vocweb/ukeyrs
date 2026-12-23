//! 起動シグナルによるウィンドウ対象指定のテストです。
//! Kiểm thử chỉ định cửa sổ qua tín hiệu khởi động.

extern crate gpui_kit as gpui;

mod support;

use gpui_kit::TestAppContext;
use ukeyrs_config::InputMode;
use ukeyrs_platform::SourceStatus;
use ukeyrs_ui::app::state;
use ukeyrs_ui::routes::SettingsSection;
use ukeyrs_ui::windows::{self, StartupTarget, WindowKind};

use support::{Harness, HarnessOptions};

#[test]
fn startup_target_parses_only_fixed_values() {
    assert_eq!(StartupTarget::parse("main"), Some(StartupTarget::Main));
    assert_eq!(
        StartupTarget::parse("settings"),
        Some(StartupTarget::Settings)
    );
    assert_eq!(StartupTarget::parse("about"), Some(StartupTarget::About));
    assert_eq!(StartupTarget::parse("other"), None);
    let args = ["--open", "settings"].map(str::to_string);
    assert_eq!(
        StartupTarget::parse_args(args),
        Some(StartupTarget::Settings)
    );
}

#[gpui_kit::test]
fn activation_target_reloads_external_config_before_opening(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        HarnessOptions::new(SourceStatus::Active).preset(|config| {
            config.onboarding_completed = true;
        }),
    );
    let initial_revision = harness.store.load().expect("load").config.revision;
    harness
        .store
        .update(initial_revision, |config| {
            config.mode = InputMode::Direct;
            Ok(())
        })
        .expect("external write");
    assert_eq!(cx.update(|cx| state(cx).config.mode), InputMode::Vietnamese);
    cx.update(|cx| windows::handle_activation_target(cx, Some("main")));
    cx.run_until_parked();
    assert_eq!(cx.update(|cx| state(cx).config.mode), InputMode::Direct);
    assert_eq!(
        cx.update(|cx| state(cx).config.revision),
        initial_revision + 1
    );
}

#[gpui_kit::test]
fn activation_target_opens_settings_and_about_in_single_instance(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        HarnessOptions::new(SourceStatus::Active).preset(|config| {
            config.onboarding_completed = true;
        }),
    );
    assert_eq!(
        cx.update(ukeyrs_ui::app::AppState::open_window_kinds),
        vec![WindowKind::Main]
    );

    cx.update(|cx| windows::handle_activation_target(cx, Some("settings")));
    cx.run_until_parked();
    let kinds = cx.update(ukeyrs_ui::app::AppState::open_window_kinds);
    assert_eq!(kinds, vec![WindowKind::Main, WindowKind::Settings]);
    assert_eq!(
        cx.update(|cx| state(cx).settings_section),
        SettingsSection::General
    );

    cx.update(|cx| windows::handle_activation_target(cx, Some("about")));
    cx.run_until_parked();
    let kinds = cx.update(ukeyrs_ui::app::AppState::open_window_kinds);
    assert_eq!(kinds, vec![WindowKind::Main, WindowKind::Settings]);
    assert_eq!(
        cx.update(|cx| state(cx).settings_section),
        SettingsSection::About
    );

    cx.update(|cx| windows::close_window(WindowKind::Main, cx));
    cx.run_until_parked();
    cx.update(|cx| windows::handle_activation_target(cx, Some("main")));
    cx.run_until_parked();
    let kinds = cx.update(ukeyrs_ui::app::AppState::open_window_kinds);
    assert!(kinds.contains(&WindowKind::Main));
    let _ = harness;
}
