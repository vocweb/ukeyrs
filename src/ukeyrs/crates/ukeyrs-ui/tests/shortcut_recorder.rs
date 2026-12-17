//! Kiểm thử tích hợp phím tắt V/E: bật/tắt, ghi tổ hợp, xung đột, chưa xác minh, khôi phục.
//! V/E ショートカットの有効化、記録、衝突、未確認、復元の統合テスト。

extern crate gpui_kit as gpui;

mod support;

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ElementId, TestAppContext};
use ukeyrs_config::{InputMode, KeyCombo, TypingMethod};
use ukeyrs_platform::SourceStatus;
use ukeyrs_ui::app::AppState;
use ukeyrs_ui::i18n;
use ukeyrs_ui::routes::SettingsSection;
use ukeyrs_ui::windows::WindowKind;

use support::{Harness, HarnessOptions, texts_contain, wait_for_applied, window_texts};

fn click(vcx: &mut gpui_kit::VisualTestContext, cx: &mut TestAppContext, id: impl Into<ElementId>) {
    cx.run_until_parked();
    let id = id.into();
    vcx.update(|window, cx| window.click(id, cx));
    cx.run_until_parked();
}

fn open_shortcuts(cx: &mut TestAppContext) -> Harness {
    let harness = Harness::new(
        cx,
        HarnessOptions::new(SourceStatus::Active).preset(|config| {
            config.onboarding_completed = true;
        }),
    );
    harness.open_settings(cx, SettingsSection::Shortcuts);
    harness
}

#[gpui_kit::test]
fn shortcut_enable_toggle_records_with_modifier_and_escape_cancels(cx: &mut TestAppContext) {
    let harness = open_shortcuts(cx);
    let mut vcx = harness.visual(cx, WindowKind::Settings);

    click(&mut vcx, cx, "shortcuts-enable-switch");
    wait_for_applied(cx);
    assert!(!harness.store.load().unwrap().config.shortcut.enabled);
    click(&mut vcx, cx, "shortcuts-enable-switch");
    wait_for_applied(cx);
    assert!(harness.store.load().unwrap().config.shortcut.enabled);

    // Mở popover ghi tổ hợp rồi Esc hủy.
    click(&mut vcx, cx, "shortcuts-record-button");
    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate("dialogs.record_shortcut.title")
    ));
    vcx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(
        harness
            .store
            .load()
            .unwrap()
            .config
            .shortcut
            .combo
            .canonical(),
        KeyCombo::parse("ctrl+alt+v").unwrap().canonical()
    );

    // Không có modifier thì không lưu và vẫn mở.
    click(&mut vcx, cx, "shortcuts-record-button");
    vcx.simulate_keystrokes("n");
    cx.run_until_parked();
    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate("dialogs.record_shortcut.title")
    ));
    assert_eq!(
        harness
            .store
            .load()
            .unwrap()
            .config
            .shortcut
            .combo
            .canonical(),
        "ctrl+alt+v"
    );

    // Tổ hợp hợp lệ được lưu, bật phím tắt, bridge ACK và popover đóng.
    vcx.simulate_keystrokes("ctrl-alt-n");
    let revision = wait_for_applied(cx);
    let config = harness.store.load().unwrap().config;
    assert_eq!(config.shortcut.combo.canonical(), "ctrl+alt+n");
    assert!(config.shortcut.enabled);
    assert_eq!(config.revision, revision);
    assert_eq!(
        harness.channel.snapshot().shortcut.combo.canonical(),
        "ctrl+alt+n"
    );
    let texts = window_texts(&mut vcx);
    assert!(!texts_contain(
        &texts,
        &i18n::translate("dialogs.record_shortcut.title")
    ));
    let entity = cx.update(|cx| {
        AppState::window_entry(cx, WindowKind::Settings)
            .unwrap()
            .entity
    });
    let open = cx.update(|cx| entity.read(cx).recorder_open);
    assert!(!open);
}

#[gpui_kit::test]
fn unverified_shortcut_stays_open_and_warns_without_saving(cx: &mut TestAppContext) {
    let harness = open_shortcuts(cx);
    let mut vcx = harness.visual(cx, WindowKind::Settings);
    harness.platform.set_unverified(true);

    click(&mut vcx, cx, "shortcuts-record-button");
    vcx.simulate_keystrokes("ctrl-alt-m");
    cx.run_until_parked();
    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate("dialogs.shortcut_unverified.message")
    ));
    assert_eq!(
        harness
            .store
            .load()
            .unwrap()
            .config
            .shortcut
            .combo
            .canonical(),
        "ctrl+alt+v"
    );
    let entity = cx.update(|cx| {
        AppState::window_entry(cx, WindowKind::Settings)
            .unwrap()
            .entity
    });
    assert!(cx.update(|cx| entity.read(cx).recorder_open));

    harness.platform.set_unverified(false);
    vcx.simulate_keystrokes("ctrl-alt-m");
    let revision = wait_for_applied(cx);
    let config = harness.store.load().unwrap().config;
    assert_eq!(config.shortcut.combo.canonical(), "ctrl+alt+m");
    assert_eq!(config.revision, revision);
    assert!(!cx.update(|cx| entity.read(cx).recorder_open));
}

#[gpui_kit::test]
fn conflict_dialog_keeps_config_and_choose_another_reopens_recorder(cx: &mut TestAppContext) {
    let harness = open_shortcuts(cx);
    let mut vcx = harness.visual(cx, WindowKind::Settings);
    harness.platform.set_conflict(Some("ctrl+space"));

    click(&mut vcx, cx, "shortcuts-record-button");
    vcx.simulate_keystrokes("ctrl-space");
    cx.run_until_parked();
    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate("dialogs.shortcut_conflict.title")
    ));
    assert_eq!(
        harness
            .store
            .load()
            .unwrap()
            .config
            .shortcut
            .combo
            .canonical(),
        "ctrl+alt+v"
    );
    click(&mut vcx, cx, "conflict-cancel-button");
    let entity = cx.update(|cx| {
        AppState::window_entry(cx, WindowKind::Settings)
            .unwrap()
            .entity
    });
    assert!(!cx.update(|cx| entity.read(cx).conflict_dialog_open));
    assert!(!cx.update(|cx| entity.read(cx).recorder_open));

    // Mở lại, gặp xung đột, chọn tổ hợp khác rồi ghi tổ hợp khả dụng.
    click(&mut vcx, cx, "shortcuts-record-button");
    vcx.simulate_keystrokes("ctrl-space");
    cx.run_until_parked();
    click(&mut vcx, cx, "conflict-choose-button");
    assert!(cx.update(|cx| entity.read(cx).recorder_open));
    assert!(!cx.update(|cx| entity.read(cx).conflict_dialog_open));
    // Hộp thoại xung đột Enter = chọn tổ hợp khác (an toàn), không lưu.
    vcx.simulate_keystrokes("ctrl-alt-k");
    let revision = wait_for_applied(cx);
    let config = harness.store.load().unwrap().config;
    assert_eq!(config.shortcut.combo.canonical(), "ctrl+alt+k");
    assert_eq!(config.revision, revision);
}

#[gpui_kit::test]
fn restore_shortcut_defaults_confirms_and_keeps_other_settings(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        HarnessOptions::new(SourceStatus::Active).preset(|config| {
            config.onboarding_completed = true;
            config.typing_method = TypingMethod::Vni;
            config.mode = InputMode::Direct;
        }),
    );
    harness.open_settings(cx, SettingsSection::Shortcuts);
    let mut vcx = harness.visual(cx, WindowKind::Settings);
    harness.platform.set_conflict(Some("ctrl+alt+x"));

    click(&mut vcx, cx, "shortcuts-record-button");
    vcx.simulate_keystrokes("ctrl-alt-n");
    wait_for_applied(cx);
    click(&mut vcx, cx, "shortcuts-enable-switch");
    wait_for_applied(cx);
    assert!(!harness.store.load().unwrap().config.shortcut.enabled);
    assert_eq!(
        harness
            .store
            .load()
            .unwrap()
            .config
            .shortcut
            .combo
            .canonical(),
        "ctrl+alt+n"
    );

    // Esc hủy khôi phục.
    click(&mut vcx, cx, "settings-reset-shortcuts");
    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate("dialogs.restore_shortcuts.title")
    ));
    vcx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!harness.store.load().unwrap().config.shortcut.enabled);

    // Xác nhận chỉ đặt lại cấu hình phím tắt.
    click(&mut vcx, cx, "settings-reset-shortcuts");
    click(&mut vcx, cx, "restore-confirm-button");
    let revision = wait_for_applied(cx);
    let config = harness.store.load().unwrap().config;
    assert!(config.shortcut.enabled);
    assert_eq!(config.shortcut.combo.canonical(), "ctrl+alt+v");
    assert_eq!(config.typing_method, TypingMethod::Vni);
    assert_eq!(config.mode, InputMode::Direct);
    assert_eq!(config.revision, revision);
    assert_eq!(
        harness.channel.snapshot().shortcut.combo.canonical(),
        "ctrl+alt+v"
    );
}
