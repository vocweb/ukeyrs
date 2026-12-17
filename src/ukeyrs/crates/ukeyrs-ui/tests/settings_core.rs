//! Kiểm thử tích hợp vỏ Cài đặt, trang Chung, Kiểu gõ, tìm kiếm và khôi phục mặc định.
//! 設定シェル、一般、入力方式、検索、既定値復元の統合テスト。

extern crate gpui_kit as gpui;

mod support;

use gpui_kit::component::input::InputState;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ElementId, Entity, SharedString, TestAppContext};
use ukeyrs_config::{InputMode, ToneStyle, TypingMethod};
use ukeyrs_platform::SourceStatus;
use ukeyrs_ui::app::{AppState, state};
use ukeyrs_ui::i18n;
use ukeyrs_ui::routes::SettingsSection;
use ukeyrs_ui::windows::WindowKind;

use support::{Harness, HarnessOptions, texts_contain, wait_for_applied, window_texts};

fn toggle_child(group: &str, index: usize) -> ElementId {
    ElementId::from((
        ElementId::from(group.to_string()),
        SharedString::from(format!("toggle-{index}")),
    ))
}

fn click(vcx: &mut gpui_kit::VisualTestContext, cx: &mut TestAppContext, id: impl Into<ElementId>) {
    cx.run_until_parked();
    let id = id.into();
    vcx.update(|window, cx| window.click(id, cx));
    cx.run_until_parked();
}

fn search_state(cx: &mut TestAppContext) -> Entity<InputState> {
    let entry =
        cx.update(|cx| AppState::window_entry(cx, WindowKind::Settings).expect("settings window"));
    cx.update(|cx| {
        entry
            .entity
            .read(cx)
            .search_state
            .clone()
            .expect("search state")
    })
}

#[gpui_kit::test]
fn settings_shell_general_controls_and_actions_work(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        HarnessOptions::new(SourceStatus::Active).preset(|config| {
            config.onboarding_completed = true;
        }),
    );
    harness.open_settings(cx, SettingsSection::General);
    let mut vcx = harness.visual(cx, WindowKind::Settings);

    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate("settings.nav.general")
    ));
    assert!(texts_contain(
        &texts,
        &i18n::translate("settings.general.appearance")
    ));
    assert!(texts_contain(
        &texts,
        &i18n::translate("settings.general.theme.label")
    ));
    assert!(
        !texts_contain(&texts, &i18n::translate("settings.nav.encoding")),
        "M4 Bảng mã must not appear yet"
    );
    assert!(
        !texts_contain(&texts, &i18n::translate("settings.nav.macros")),
        "M4 Gõ tắt must not appear yet"
    );

    click(&mut vcx, cx, "settings-open-keyboard-settings");
    assert_eq!(
        harness
            .platform
            .open_keyboard_calls
            .load(std::sync::atomic::Ordering::SeqCst),
        1
    );

    click(
        &mut vcx,
        cx,
        toggle_child("settings-general-mode-toggle", 1),
    );
    let revision = wait_for_applied(cx);
    assert_eq!(harness.store.load().unwrap().config.mode, InputMode::Direct);
    assert_eq!(harness.channel.snapshot().mode, InputMode::Direct);
    assert_eq!(harness.store.load().unwrap().config.revision, revision);

    click(&mut vcx, cx, "settings-open-guide");
    let kinds = cx.update(AppState::open_window_kinds);
    assert!(kinds.contains(&WindowKind::Onboarding));
}

#[gpui_kit::test]
fn settings_search_filters_navigates_and_shows_empty_state(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        HarnessOptions::new(SourceStatus::Active).preset(|config| {
            config.onboarding_completed = true;
        }),
    );
    harness.open_settings(cx, SettingsSection::General);
    let mut vcx = harness.visual(cx, WindowKind::Settings);

    click(&mut vcx, cx, "sidebar-search");
    vcx.simulate_input("ng");
    cx.run_until_parked();
    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate("settings.general.interface_language.label")
    ));
    assert!(texts_contain(
        &texts,
        &i18n::translate("settings.general.input_source.label")
    ));
    assert!(!texts_contain(
        &texts,
        &i18n::translate("settings.general.appearance")
    ));

    vcx.simulate_input("zzzz");
    cx.run_until_parked();
    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate("settings.search.no_results")
    ));

    // Xóa từ khóa trả lại trang đang xem.
    vcx.simulate_keystrokes("backspace backspace backspace backspace backspace backspace");
    cx.run_until_parked();
    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate("settings.general.appearance")
    ));

    // Tìm và bấm một mục để điều hướng sang trang Phím tắt.
    click(&mut vcx, cx, "sidebar-search");
    vcx.simulate_input("ph");
    cx.run_until_parked();
    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate("settings.shortcuts.enable")
    ));
    click(&mut vcx, cx, "settings-search-result-shortcuts-enable");
    let section = cx.update(|cx| state(cx).settings_section);
    assert_eq!(section, SettingsSection::Shortcuts);
    let search_entity = search_state(cx);
    let query = cx.update(|cx| search_entity.read(cx).value().to_string());
    assert!(query.is_empty());
    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate("settings.shortcuts.combination.label")
    ));
}

#[gpui_kit::test]
fn typing_page_updates_config_and_restores_only_typing_defaults(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        HarnessOptions::new(SourceStatus::Active).preset(|config| {
            config.onboarding_completed = true;
            config.mode = InputMode::Direct;
            config.shortcut.enabled = false;
        }),
    );
    harness.open_settings(cx, SettingsSection::Typing);
    let mut vcx = harness.visual(cx, WindowKind::Settings);

    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate("settings.nav.typing")
    ));
    assert!(texts_contain(
        &texts,
        &i18n::translate("input_method.simple_telex")
    ));

    // Telex -> VNI.
    click(&mut vcx, cx, "typing-method-vni");
    wait_for_applied(cx);
    assert_eq!(
        harness.store.load().unwrap().config.typing_method,
        TypingMethod::Vni
    );
    // M4 method không được thay đổi config.
    click(&mut vcx, cx, "typing-method-simple-telex");
    cx.run_until_parked();
    assert_eq!(
        harness.store.load().unwrap().config.typing_method,
        TypingMethod::Vni
    );

    // Kiểu cũ.
    click(&mut vcx, cx, toggle_child("typing-tone-toggle", 0));
    wait_for_applied(cx);
    assert_eq!(
        harness.store.load().unwrap().config.tone_style,
        ToneStyle::Classic
    );

    click(&mut vcx, cx, "typing-flexible-switch");
    wait_for_applied(cx);
    assert!(!harness.store.load().unwrap().config.flexible_marks);

    click(&mut vcx, cx, "typing-repeat-switch");
    wait_for_applied(cx);
    assert!(!harness.store.load().unwrap().config.repeat_key_removes_mark);

    // Hủy hộp thoại: không đổi gì.
    click(&mut vcx, cx, "settings-reset-typing");
    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate("dialogs.restore_defaults.title")
    ));
    click(&mut vcx, cx, "restore-cancel-button");
    assert_eq!(
        harness.store.load().unwrap().config.typing_method,
        TypingMethod::Vni
    );

    // Esc hủy an toàn.
    click(&mut vcx, cx, "settings-reset-typing");
    vcx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(
        harness.store.load().unwrap().config.typing_method,
        TypingMethod::Vni
    );

    // Enter không kích hoạt nút xác nhận nguy hiểm làm mặc định.
    click(&mut vcx, cx, "settings-reset-typing");
    vcx.simulate_keystrokes("enter");
    cx.run_until_parked();
    assert_eq!(
        harness.store.load().unwrap().config.typing_method,
        TypingMethod::Vni
    );

    // Xác nhận nút Khôi phục chỉ đặt lại các trường trang Kiểu gõ.
    click(&mut vcx, cx, "settings-reset-typing");
    click(&mut vcx, cx, "restore-confirm-button");
    let revision = wait_for_applied(cx);
    let config = harness.store.load().unwrap().config;
    assert_eq!(config.typing_method, TypingMethod::Telex);
    assert_eq!(config.tone_style, ToneStyle::Modern);
    assert!(config.flexible_marks);
    assert!(config.repeat_key_removes_mark);
    assert_eq!(config.mode, InputMode::Direct);
    assert!(!config.shortcut.enabled);
    assert_eq!(config.revision, revision);
    assert_eq!(harness.channel.snapshot().revision, revision);
    let _ = search_state;
}
