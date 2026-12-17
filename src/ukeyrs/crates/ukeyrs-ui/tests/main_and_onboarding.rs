//! メイン画面・オンボーディング画面の操作と設定同期の UI テストです。
//! Kiểm thử UI thao tác màn hình chính, onboarding và đồng bộ cấu hình.

extern crate gpui_kit as gpui;

mod support;

use gpui_kit::component::select::SelectEvent;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{ElementId, SharedString, TestAppContext};
use ukeyrs_config::{InputMode, Language, ToneStyle, TypingMethod};
use ukeyrs_platform::SourceStatus;
use ukeyrs_ui::app::AppState;
use ukeyrs_ui::i18n::{self, Locale};
use ukeyrs_ui::windows::{self, WindowKind};

use support::{
    Harness, HarnessOptions, current_revision, texts_contain, wait_for_applied, window_texts,
};

fn toggle_child(parent: &str, index: usize) -> ElementId {
    ElementId::from((
        ElementId::from(parent.to_string()),
        SharedString::from(format!("toggle-{index}")),
    ))
}

fn emit_select(
    cx: &mut TestAppContext,
    kind: WindowKind,
    field: fn(
        &ukeyrs_ui::app::AppWindow,
    ) -> Option<gpui_kit::Entity<ukeyrs_ui::components::UiSelectState>>,
    value: &str,
) {
    let entity = cx.update(|cx| {
        let entry = AppState::window_entry(cx, kind).expect("window open");
        field(entry.entity.read(cx)).expect("select state")
    });
    let value = SharedString::from(value.to_string());
    let window = cx.update(|cx| AppState::window_entry(cx, kind).expect("window").window);
    let mut vcx = gpui_kit::VisualTestContext::from_window(window, cx);
    vcx.update(|_, cx| {
        entity.update(cx, |_state, cx| {
            cx.emit(SelectEvent::Confirm(Some(value.clone())));
        });
    });
}

#[gpui_kit::test]
fn main_active_controls_update_config_and_ack_bridge(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        HarnessOptions::new(SourceStatus::Active).preset(|config| {
            config.onboarding_completed = true;
        }),
    );
    let mut main = harness.visual(cx, WindowKind::Main);
    let texts = window_texts(&mut main);
    assert!(texts_contain(&texts, &i18n::translate("main.active.title")));
    assert!(!texts_contain(
        &texts,
        &i18n::translate("main.inactive.title")
    ));
    assert!(texts_contain(
        &texts,
        &i18n::translate("input_menu.input_method")
    ));
    let method_label = cx.update(|cx| {
        let entry = AppState::window_entry(cx, WindowKind::Main).expect("main window");
        entry
            .entity
            .read(cx)
            .method_state
            .as_ref()
            .and_then(|state| state.read(cx).selected_value().cloned())
            .map(|value| value.to_string())
    });
    assert_eq!(
        method_label.as_deref(),
        Some(i18n::translate("input_method.telex").as_str())
    );

    let initial_revision = current_revision(cx);
    let e_toggle = toggle_child("main-mode-toggle", 1);
    main.update(|window, cx| window.click(e_toggle, cx));
    let revision = wait_for_applied(cx);
    assert_eq!(revision, initial_revision + 1);
    assert_eq!(harness.store.load().unwrap().config.mode, InputMode::Direct);
    assert_eq!(harness.channel.snapshot().mode, InputMode::Direct);

    main.update(|window, cx| window.click("main-flexible-switch", cx));
    let revision = wait_for_applied(cx);
    assert_eq!(harness.store.load().unwrap().config.revision, revision);
    assert!(!harness.store.load().unwrap().config.flexible_marks);
    assert!(!harness.channel.snapshot().flexible_marks);

    emit_select(
        cx,
        WindowKind::Main,
        |view| view.method_state.clone(),
        &i18n::translate("input_method.vni"),
    );
    let revision = wait_for_applied(cx);
    assert_eq!(
        harness.store.load().unwrap().config.typing_method,
        TypingMethod::Vni
    );
    assert_eq!(harness.channel.snapshot().typing_method, TypingMethod::Vni);
    assert!(revision > 0);

    emit_select(
        cx,
        WindowKind::Main,
        |view| view.tone_state.clone(),
        &i18n::translate("tone_placement.classic"),
    );
    let revision = wait_for_applied(cx);
    assert_eq!(
        harness.store.load().unwrap().config.tone_style,
        ToneStyle::Classic
    );
    assert_eq!(harness.store.load().unwrap().config.revision, revision);

    emit_select(
        cx,
        WindowKind::Main,
        |view| view.charset_state.clone(),
        &i18n::translate("encoding.unicode_precomposed"),
    );
    let revision_after_charset = current_revision(cx);
    assert_eq!(
        harness.store.load().unwrap().config.charset,
        ukeyrs_config::Charset::UnicodeNfc
    );
    assert_eq!(revision_after_charset, revision);

    let en_toggle = toggle_child("main-language-toggle", 1);
    main.update(|window, cx| window.click(en_toggle, cx));
    wait_for_applied(cx);
    assert_eq!(
        harness.store.load().unwrap().config.ui_language,
        Language::En
    );
    assert_eq!(main.cx.update(|cx| i18n::current(cx)), Locale::En);
    let texts = window_texts(&mut main);
    assert!(texts_contain(
        &texts,
        &i18n::translate_for(Locale::En, "main.active.title")
    ));
    assert!(texts_contain(
        &texts,
        &i18n::translate_for(Locale::En, "main.settings")
    ));

    main.update(|window, cx| window.click("main-settings-button", cx));
    cx.run_until_parked();
    let kinds = cx.update(AppState::open_window_kinds);
    assert!(kinds.contains(&WindowKind::Settings));
}

#[gpui_kit::test]
fn main_inactive_or_unavailable_shows_warning_and_guide_opens_onboarding(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        HarnessOptions::new(SourceStatus::Inactive).preset(|config| {
            config.onboarding_completed = true;
        }),
    );
    let mut main = harness.visual(cx, WindowKind::Main);
    let texts = window_texts(&mut main);
    assert!(
        texts_contain(&texts, &i18n::translate("main.inactive.title")),
        "texts: {texts:?}"
    );
    assert!(
        texts_contain(&texts, &i18n::translate("main.inactive.description")),
        "texts: {texts:?}"
    );
    assert!(texts_contain(&texts, &i18n::translate("main.guide")));
    assert!(!texts_contain(
        &texts,
        &i18n::translate("main.active.title")
    ));

    main.update(|window, cx| window.click("main-guide-button", cx));
    cx.run_until_parked();
    let kinds = cx.update(AppState::open_window_kinds);
    assert!(kinds.contains(&WindowKind::Onboarding));
    cx.update(|cx| windows::close_window(WindowKind::Onboarding, cx));
    cx.run_until_parked();

    harness.platform.set_source(SourceStatus::Unavailable);
    cx.update(|cx| cx.refresh_windows());
    let texts = window_texts(&mut main);
    assert!(texts_contain(
        &texts,
        &i18n::translate("main.inactive.title")
    ));
    assert!(!texts_contain(
        &texts,
        &i18n::translate("main.active.title")
    ));

    harness.platform.set_source(SourceStatus::Active);
    cx.update(|cx| cx.refresh_windows());
    let texts = window_texts(&mut main);
    assert!(texts_contain(&texts, &i18n::translate("main.active.title")));
    assert!(!texts_contain(
        &texts,
        &i18n::translate("main.inactive.title")
    ));
}

#[gpui_kit::test]
fn onboarding_walks_four_steps_and_finish_opens_main(cx: &mut TestAppContext) {
    let harness = Harness::new(cx, HarnessOptions::new(SourceStatus::Active));
    let is_macos = cfg!(target_os = "macos");
    let mut onboarding = harness.visual(cx, WindowKind::Onboarding);
    let welcome_title_key = if is_macos {
        "onboarding.welcome.title"
    } else {
        "onboarding.other.welcome.title"
    };
    let mut texts = window_texts(&mut onboarding);
    assert!(texts_contain(&texts, &i18n::translate(welcome_title_key)));
    assert!(texts_contain(&texts, "Bước 1/4"));
    assert!(texts_contain(
        &texts,
        &i18n::translate("onboarding.steps.security")
    ));
    assert!(texts_contain(
        &texts,
        &i18n::translate("onboarding.actions.next")
    ));
    assert!(!texts_contain(
        &texts,
        &i18n::translate("onboarding.actions.back")
    ));

    onboarding.update(|window, cx| window.click("onboarding-next", cx));
    let add_title_key = if is_macos {
        "onboarding.add_source.title"
    } else {
        "onboarding.other.add_source.title"
    };
    texts = window_texts(&mut onboarding);
    assert!(texts_contain(&texts, &i18n::translate(add_title_key)));
    assert!(texts_contain(&texts, "Bước 2/4"));
    assert!(texts_contain(
        &texts,
        &i18n::translate("onboarding.actions.back")
    ));
    if !cfg!(target_os = "linux") {
        onboarding.update(|window, cx| window.click("onboarding-open-keyboard-settings", cx));
        assert_eq!(
            harness
                .platform
                .open_keyboard_calls
                .load(std::sync::atomic::Ordering::SeqCst),
            1
        );
    }

    onboarding.update(|window, cx| window.click("onboarding-next", cx));
    texts = window_texts(&mut onboarding);
    assert!(texts_contain(
        &texts,
        &i18n::translate("onboarding.switch_modes.title")
    ));
    assert!(texts_contain(&texts, "Bước 3/4"));
    let shortcut_tokens =
        ukeyrs_ui::routes::shortcut_tokens(&harness.store.load().unwrap().config.shortcut.combo);
    for token in shortcut_tokens {
        assert!(
            texts_contain(&texts, &token),
            "shortcut token {token:?} missing from {texts:?}"
        );
    }

    onboarding.update(|window, cx| window.click("onboarding-back", cx));
    texts = window_texts(&mut onboarding);
    assert!(texts_contain(&texts, &i18n::translate(add_title_key)));
    assert!(texts_contain(&texts, "Bước 2/4"));

    onboarding.update(|window, cx| window.click("onboarding-step-3", cx));
    let security_title_key = if is_macos {
        "onboarding.password.title"
    } else {
        "onboarding.other.password.title"
    };
    texts = window_texts(&mut onboarding);
    assert!(texts_contain(&texts, &i18n::translate(security_title_key)));
    assert!(texts_contain(&texts, "Bước 4/4"));
    assert!(texts_contain(
        &texts,
        &i18n::translate("onboarding.actions.finish")
    ));
    assert!(!texts_contain(
        &texts,
        &i18n::translate("onboarding.actions.next")
    ));

    onboarding.update(|window, cx| window.click("onboarding-finish", cx));
    cx.run_until_parked();
    let revision = wait_for_applied(cx);
    let loaded = harness.store.load().unwrap().config;
    assert!(loaded.onboarding_completed);
    assert_eq!(loaded.revision, revision);
    assert!(harness.channel.snapshot().onboarding_completed);
    assert_eq!(
        cx.update(AppState::open_window_kinds),
        vec![WindowKind::Main]
    );
}
