//! Kiểm thử tích hợp Quyền riêng tư và Giới thiệu với hành động OS thật qua mock.
//! プライバシーと情報ページ、OS 操作をモックで検証する統合テスト。

extern crate gpui_kit as gpui;

mod support;

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ElementId, TestAppContext};
use ukeyrs_platform::{AppMetadata, SourceStatus};
use ukeyrs_ui::i18n;
use ukeyrs_ui::platform::build_info;
use ukeyrs_ui::routes::SettingsSection;
use ukeyrs_ui::windows::WindowKind;

use support::{Harness, HarnessOptions, texts_contain, window_texts};

fn click(vcx: &mut gpui_kit::VisualTestContext, cx: &mut TestAppContext, id: impl Into<ElementId>) {
    cx.run_until_parked();
    let id = id.into();
    vcx.update(|window, cx| window.click(id, cx));
    cx.run_until_parked();
}

#[gpui_kit::test]
fn privacy_shows_commitments_and_reveals_actual_config_file(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        HarnessOptions::new(SourceStatus::Active).preset(|config| {
            config.onboarding_completed = true;
        }),
    );
    harness.open_settings(cx, SettingsSection::Privacy);
    let mut vcx = harness.visual(cx, WindowKind::Settings);

    let texts = window_texts(&mut vcx);
    for key in [
        "settings.privacy.offline.title",
        "settings.privacy.no_logging.title",
        "settings.privacy.no_clipboard.title",
        "settings.privacy.no_permissions.title",
        "settings.privacy.password_fields.title",
        "settings.privacy.secure_input.title",
        "settings.privacy.terminal_warning.title",
        "settings.privacy.configuration.title",
        "settings.privacy.reveal_data",
    ] {
        assert!(
            texts_contain(&texts, &i18n::translate(key)),
            "missing privacy text {key}"
        );
    }
    assert!(!texts_contain(&texts, "["), "no placeholder in privacy");
    assert!(!texts_contain(
        &texts,
        &i18n::translate("settings.nav.encoding")
    ));
    assert!(!texts_contain(
        &texts,
        &i18n::translate("settings.nav.macros")
    ));

    click(&mut vcx, cx, "privacy-reveal-config-button");
    assert_eq!(
        harness
            .platform
            .reveal_calls
            .load(std::sync::atomic::Ordering::SeqCst),
        1
    );
    let paths = harness
        .platform
        .revealed_paths
        .lock()
        .expect("reveal paths")
        .clone();
    assert_eq!(paths, vec![harness.paths.config_file()]);
    assert_eq!(
        harness
            .platform
            .open_keyboard_calls
            .load(std::sync::atomic::Ordering::SeqCst),
        0
    );
    assert!(harness.platform.opened_urls().is_empty());
}

#[gpui_kit::test]
fn about_uses_real_metadata_and_opens_only_configured_urls(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        HarnessOptions::new(SourceStatus::Active).preset(|config| {
            config.onboarding_completed = true;
        }),
    );
    let metadata = AppMetadata {
        name: "UKeyRs".into(),
        version: "9.8.7".into(),
        build: "abc123def456".into(),
        arch: "Test Arch (arm64)".into(),
        license: "MIT".into(),
        source_url: "https://example.invalid/ukeyrs".into(),
        notices_url: "https://example.invalid/ukeyrs/blob/develop/NOTICE".into(),
    };
    harness.platform.set_metadata(metadata.clone());
    harness.open_settings(cx, SettingsSection::About);
    let mut vcx = harness.visual(cx, WindowKind::Settings);

    let texts = window_texts(&mut vcx);
    let expected_version = i18n::translate("settings.about.version_format")
        .replace("{version}", &metadata.version)
        .replace("{build}", &metadata.build);
    assert!(texts_contain(&texts, &expected_version));
    assert!(texts_contain(&texts, &metadata.arch));
    assert!(texts_contain(&texts, &metadata.license));
    assert!(texts_contain(
        &texts,
        &i18n::translate("settings.about.credit")
    ));
    assert!(texts_contain(
        &texts,
        &i18n::translate("settings.about.uninstall.title")
    ));
    assert!(texts_contain(
        &texts,
        &i18n::translate("settings.about.source_code")
    ));
    assert!(!texts_contain(&texts, "[PHIÊN BẢN]"));
    assert!(!texts_contain(&texts, "[GIẤY PHÉP]"));
    assert!(!texts_contain(&texts, "[BUILD]"));
    assert!(!texts_contain(&texts, "[PHIÊN"));
    assert!(texts_contain(&texts, "9.8.7 (abc123def456)"));

    click(&mut vcx, cx, "about-source-button");
    click(&mut vcx, cx, "about-notices-button");
    assert_eq!(
        harness.platform.opened_urls(),
        vec![metadata.source_url.clone(), metadata.notices_url.clone()]
    );
    assert_eq!(
        harness
            .platform
            .reveal_calls
            .load(std::sync::atomic::Ordering::SeqCst),
        0
    );
    let real = build_info::metadata();
    assert_eq!(real.version, env!("CARGO_PKG_VERSION"));
    assert!(!real.build.is_empty());
    assert!(!real.build.contains('['));
    assert_eq!(real.license, "MIT");
}
