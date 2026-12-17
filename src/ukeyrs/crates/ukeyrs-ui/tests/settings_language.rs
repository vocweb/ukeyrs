//! Kiểm thử đổi ngôn ngữ giao diện áp dụng ngay và lưu cấu hình.
//! 言語切替が即時反映され設定へ保存されることの統合テスト。

extern crate gpui_kit as gpui;

mod support;

use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::SelectEvent;
use gpui_kit::{Entity, SharedString, TestAppContext};
use ukeyrs_config::Language;
use ukeyrs_platform::SourceStatus;
use ukeyrs_ui::app::AppState;
use ukeyrs_ui::i18n::{self, Locale};
use ukeyrs_ui::routes::SettingsSection;
use ukeyrs_ui::windows::WindowKind;

use support::{Harness, HarnessOptions, texts_contain, wait_for_applied, window_texts};

fn language_state(cx: &mut TestAppContext) -> Entity<ukeyrs_ui::components::UiSelectState> {
    let entry =
        cx.update(|cx| AppState::window_entry(cx, WindowKind::Settings).expect("settings window"));
    cx.update(|cx| {
        entry
            .entity
            .read(cx)
            .language_state
            .clone()
            .expect("language state")
    })
}

#[gpui_kit::test]
fn language_switch_applies_immediately_persists_and_acks(cx: &mut TestAppContext) {
    let harness = Harness::new(
        cx,
        HarnessOptions::new(SourceStatus::Active).preset(|config| {
            config.onboarding_completed = true;
        }),
    );
    harness.open_settings(cx, SettingsSection::General);
    let state_entity = language_state(cx);
    cx.update(|cx| {
        state_entity.update(cx, |_, cx| {
            cx.emit(SelectEvent::<SearchableVec<SharedString>>::Confirm(Some(
                SharedString::from(i18n::translate("language.english")),
            )));
        });
    });
    let revision = wait_for_applied(cx);
    assert_eq!(
        harness.store.load().unwrap().config.ui_language,
        Language::En
    );
    assert_eq!(harness.channel.snapshot().ui_language, Language::En);
    assert_eq!(harness.store.load().unwrap().config.revision, revision);
    assert_eq!(cx.update(|cx| i18n::current(cx)), Locale::En);
    let mut vcx = harness.visual(cx, WindowKind::Settings);
    let texts = window_texts(&mut vcx);
    assert!(texts_contain(&texts, "General"));
    assert!(texts_contain(&texts, "Appearance"));
    assert!(!texts_contain(
        &texts,
        &i18n::translate_for(Locale::Vi, "settings.general.appearance")
    ));

    // Chuyển lại VI ngay lập tức.
    cx.update(|cx| {
        state_entity.update(cx, |_, cx| {
            cx.emit(SelectEvent::<SearchableVec<SharedString>>::Confirm(Some(
                SharedString::from(i18n::translate_for(Locale::En, "language.vietnamese")),
            )));
        });
    });
    wait_for_applied(cx);
    assert_eq!(
        harness.store.load().unwrap().config.ui_language,
        Language::Vi
    );
    assert_eq!(cx.update(|cx| i18n::current(cx)), Locale::Vi);
    let texts = window_texts(&mut vcx);
    assert!(texts_contain(
        &texts,
        &i18n::translate_for(Locale::Vi, "settings.general.appearance")
    ));
}
