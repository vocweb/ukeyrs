//! セッションライフサイクル・構成・ホスト信号の統合テストです。
//! Kiểm thử tích hợp vòng đời phiên, composition và tín hiệu chủ phiên.

mod support;

use support::{
    active_session, char_event, client_state, open_engine, press_char, press_key, type_text,
    type_with_marked,
};
use ukeyrs_config::InputMode;
use ukeyrs_macos_ime::composition::Utf16Range;
use ukeyrs_macos_ime::{
    BridgeError, ClientState, Decision, DecisionAction, SessionHandle, shortcut::ModifierFlags,
};

fn assert_marked(decision: &Decision, expected: &str) {
    assert_eq!(decision.action, DecisionAction::SetMarked, "{decision:?}");
    assert_eq!(decision.text(), expected);
    assert!(decision.consume);
}

#[test]
fn telex_w_commits_only_the_visible_marked_text() {
    let (_dir, mut engine, _paths) = open_engine(false);
    let handle = active_session(&mut engine, 1);
    for (keys, expected) in [("vuawf", "vừa"), ("chuaw", "chưa"), ("ww", "w")] {
        let (state, decision) = type_with_marked(&mut engine, handle, 1, keys, 4);
        assert_marked(&decision, expected);
        let commit = engine
            .handle_key(handle, 1, &char_event(" "), state, true)
            .expect("separator");
        assert_eq!(commit.action, DecisionAction::InsertText);
        assert_eq!(commit.text(), expected);
        assert_eq!(commit.replacement, state.marked);
        assert!(!commit.consume);
    }
}

#[test]
fn compose_commit_and_cancel_follow_utf16_marked_range() {
    let (_dir, mut engine, _paths) = open_engine(false);
    let handle = active_session(&mut engine, 1);
    let (state, decision) = type_with_marked(&mut engine, handle, 1, "tieengs", 4);
    assert_marked(&decision, "tiếng");
    assert_eq!(decision.selection_utf16, 5);
    assert_eq!(
        state.marked,
        Some(Utf16Range::new(4, 5)),
        "client tracked range must match expected marked range"
    );

    let space = char_event(" ");
    let commit = engine
        .handle_key(handle, 1, &space, state, true)
        .expect("separator");
    assert_eq!(commit.action, DecisionAction::InsertText);
    assert_eq!(commit.text(), "tiếng");
    assert!(!commit.consume, "separator must pass through to the app");
    assert_eq!(commit.replacement, Some(Utf16Range::new(4, 5)));

    // 次のキーは新しい構成として扱われます。
    // Phím kế tiếp được coi là vùng soạn mới.
    let next = press_char(&mut engine, handle, 1, "v");
    assert_marked(&next, "v");
    assert_eq!(next.replacement, None);

    // クライアントが別の marked range を報告したら所有権を失った扱いにします。
    // Nếu client báo marked range khác thì coi như mất quyền sở hữu.
    let _ = engine
        .commit_composition(handle, 1, client_state())
        .expect("clear before fresh word");
    let (tracked_state, tracked) = type_with_marked(&mut engine, handle, 1, "va", 10);
    assert_marked(&tracked, "va");
    assert_eq!(tracked_state.marked, Some(Utf16Range::new(10, 2)));
    let changed = ClientState {
        supports_unicode: true,
        marked: Some(Utf16Range::new(40, 1)),
        selection: Some(Utf16Range::new(41, 0)),
    };
    let mismatch = engine
        .handle_key(handle, 1, &char_event("i"), changed, true)
        .expect("mismatch");
    assert_eq!(mismatch.action, DecisionAction::None);
    assert!(!mismatch.consume);
    let clean = press_char(&mut engine, handle, 1, "a");
    assert_marked(&clean, "a");
}

#[test]
fn commit_request_commits_once_and_stale_client_callbacks_are_ignored() {
    let (_dir, mut engine, _paths) = open_engine(false);
    let handle = active_session(&mut engine, 1);
    let _ = type_text(&mut engine, handle, 1, "tieengs");
    let state = ClientState {
        supports_unicode: true,
        marked: Some(Utf16Range::new(0, 5)),
        selection: Some(Utf16Range::new(5, 0)),
    };
    let commit = engine
        .commit_composition(handle, 1, state)
        .expect("commit request");
    assert_eq!(commit.action, DecisionAction::InsertText);
    assert_eq!(commit.text(), "tiếng");
    let duplicate = engine
        .commit_composition(handle, 1, state)
        .expect("second commit request");
    assert_eq!(duplicate.action, DecisionAction::None);
    assert_eq!(duplicate.text(), "");

    // 新しいクライアントが有効化された後、旧クライアントの deactivate/commit は無視されます。
    // Sau khi client mới kích hoạt, deactivate/commit của client cũ bị bỏ qua.
    engine.activate(handle, 2, state).expect("activate new");
    let stale_deactivate = engine
        .deactivate(handle, 1, state)
        .expect("stale deactivate");
    assert_eq!(stale_deactivate.action, DecisionAction::None);
    let stale_commit = engine
        .commit_composition(handle, 1, state)
        .expect("stale commit");
    assert_eq!(stale_commit.action, DecisionAction::None);
    let fresh = press_char(&mut engine, handle, 2, "a");
    assert_marked(&fresh, "a");
}

#[test]
fn deactivate_clears_marked_without_inserting_and_restores_clean_session() {
    let (_dir, mut engine, _paths) = open_engine(false);
    let handle = active_session(&mut engine, 1);
    let (state, _) = type_with_marked(&mut engine, handle, 1, "vieetj", 0);
    let deactivated = engine.deactivate(handle, 1, state).expect("deactivate");
    assert_eq!(deactivated.action, DecisionAction::ClearMarked);
    assert_eq!(deactivated.text(), "");
    assert!(!deactivated.consume);
    assert_eq!(deactivated.replacement, Some(Utf16Range::new(0, 4)));

    // S4: 戻った通常フィールドの最初のキーから清潔な構成で始まります。
    // S4: phím đầu tiên khi trở lại trường thường bắt đầu với phiên sạch.
    engine
        .activate(handle, 2, client_state())
        .expect("reactivate");
    let first = press_char(&mut engine, handle, 2, "t");
    assert_marked(&first, "t");
    let _ = type_text(&mut engine, handle, 2, "ieengs");
    let space = char_event(" ");
    let committed = engine
        .handle_key(
            handle,
            2,
            &space,
            ClientState {
                supports_unicode: true,
                marked: Some(Utf16Range::new(0, 5)),
                selection: Some(Utf16Range::new(5, 0)),
            },
            true,
        )
        .expect("commit");
    assert_eq!(committed.action, DecisionAction::InsertText);
    assert_eq!(committed.text(), "tiếng");
}

#[test]
fn client_change_source_inactive_and_unsupported_client_never_write() {
    let (_dir, mut engine, _paths) = open_engine(false);
    let handle = active_session(&mut engine, 1);
    let _ = type_text(&mut engine, handle, 1, "tieengs");

    let changed = engine.client_changed(handle, 2).expect("client changed");
    assert_eq!(changed.action, DecisionAction::None);
    assert!(!changed.consume);
    let unverified = engine
        .handle_key(handle, 2, &char_event("a"), client_state(), true)
        .expect("unverified");
    assert_eq!(unverified.action, DecisionAction::None);
    let stale = engine
        .client_changed(handle, 1)
        .expect("stale client changed");
    assert_eq!(stale.action, DecisionAction::None);

    engine
        .activate(handle, 3, client_state())
        .expect("activate");
    let _ = type_text(&mut engine, handle, 3, "vieetj");
    let inactive_event = char_event("a");
    let inactive = engine
        .handle_key(handle, 3, &inactive_event, client_state(), false)
        .expect("source inactive");
    assert_eq!(inactive.action, DecisionAction::None);
    assert!(!inactive.consume);
    let clean = press_char(&mut engine, handle, 3, "a");
    assert_marked(&clean, "a");

    let unsupported = ClientState {
        supports_unicode: false,
        marked: Some(Utf16Range::new(0, 1)),
        selection: Some(Utf16Range::new(1, 0)),
    };
    let blocked = engine
        .handle_key(handle, 3, &char_event("b"), unsupported, true)
        .expect("unsupported");
    assert_eq!(blocked.action, DecisionAction::None);
    assert!(!blocked.consume);
    let clean_again = press_char(&mut engine, handle, 3, "c");
    assert_marked(&clean_again, "c");
}

#[test]
fn backspace_clears_marked_at_empty_then_passes_to_app() {
    let (_dir, mut engine, _paths) = open_engine(false);
    let handle = active_session(&mut engine, 1);
    let _ = press_char(&mut engine, handle, 1, "a");
    let backspace = backspace_event();
    let cleared = engine
        .handle_key(handle, 1, &backspace, client_state(), true)
        .expect("backspace");
    assert_eq!(cleared.action, DecisionAction::ClearMarked);
    assert!(cleared.consume);
    let app_handled = engine
        .handle_key(handle, 1, &backspace, client_state(), true)
        .expect("second backspace");
    assert_eq!(app_handled.action, DecisionAction::None);
    assert!(!app_handled.consume);
}

fn backspace_event() -> ukeyrs_macos_ime::RawKeyEvent<'static> {
    ukeyrs_macos_ime::RawKeyEvent {
        kind: ukeyrs_macos_ime::KeyEventKind::KeyDown,
        key_code: 51,
        modifiers: ModifierFlags::default(),
        is_repeat: false,
        characters: "",
        key_name: "",
    }
}

#[test]
fn session_destroy_invalidates_handles_and_generations() {
    let (_dir, mut engine, _paths) = open_engine(false);
    let handle = active_session(&mut engine, 1);
    let other = engine.create_session().expect("second session");
    let stale: SessionHandle = SessionHandle {
        id: other.id,
        generation: handle.generation,
    };
    assert!(matches!(
        engine.deactivate(stale, 1, client_state()),
        Err(BridgeError::StaleGeneration)
    ));
    engine.destroy_session(handle).expect("destroy");
    assert!(matches!(
        engine.handle_key(handle, 1, &char_event("a"), client_state(), true),
        Err(BridgeError::UnknownSession)
    ));
    assert_eq!(engine.session_count(), 1);
}

#[test]
fn hotkey_toggles_once_ignores_repeat_and_persists_mode() {
    let (_dir, mut engine, paths) = open_engine(false);
    let handle = active_session(&mut engine, 1);
    let _ = type_text(&mut engine, handle, 1, "tieengs");
    let hotkey = press_key(
        &mut engine,
        handle,
        1,
        9,
        "v",
        ModifierFlags {
            control: true,
            option: true,
            shift: false,
            command: false,
            function: false,
            caps_lock: false,
        },
        false,
    );
    assert_eq!(hotkey.action, DecisionAction::InsertText);
    assert_eq!(hotkey.text(), "tiếng");
    assert!(hotkey.consume);
    assert!(hotkey.menu_changed);
    assert!(!hotkey.mode_viet);
    let loaded = ukeyrs_config::ConfigStore::new(paths.clone())
        .load()
        .expect("load")
        .config;
    assert_eq!(loaded.mode, InputMode::Direct);

    let repeat = press_key(
        &mut engine,
        handle,
        1,
        9,
        "v",
        ModifierFlags {
            control: true,
            option: true,
            shift: false,
            command: false,
            function: false,
            caps_lock: false,
        },
        true,
    );
    assert_eq!(repeat.action, DecisionAction::None);
    assert!(repeat.consume);
    assert!(!repeat.mode_viet);

    let pass = press_char(&mut engine, handle, 1, "a");
    assert_eq!(pass.action, DecisionAction::None);
    assert!(!pass.consume);

    let back_to_v = press_key(
        &mut engine,
        handle,
        1,
        9,
        "v",
        ModifierFlags {
            control: true,
            option: true,
            shift: false,
            command: false,
            function: false,
            caps_lock: false,
        },
        false,
    );
    assert!(back_to_v.consume);
    assert!(back_to_v.mode_viet);
    let composed = type_text(&mut engine, handle, 1, "tieengs");
    assert_marked(&composed, "tiếng");
}

#[test]
fn navigation_commands_commit_then_pass_through_once() {
    let (_dir, mut engine, _paths) = open_engine(false);
    let handle = active_session(&mut engine, 1);
    let _ = type_text(&mut engine, handle, 1, "tieengs");
    let enter = press_key(
        &mut engine,
        handle,
        1,
        36,
        "\r",
        ModifierFlags::default(),
        false,
    );
    assert_eq!(enter.action, DecisionAction::InsertText);
    assert_eq!(enter.text(), "tiếng");
    assert!(!enter.consume);
    let again = press_key(
        &mut engine,
        handle,
        1,
        36,
        "\r",
        ModifierFlags::default(),
        false,
    );
    assert_eq!(again.action, DecisionAction::None);
    assert!(!again.consume);
}

#[test]
fn paste_commits_current_word_and_never_converts_paste() {
    let (_dir, mut engine, _paths) = open_engine(false);
    let handle = active_session(&mut engine, 1);
    let _ = type_text(&mut engine, handle, 1, "tieengs");
    let paste = press_key(
        &mut engine,
        handle,
        1,
        9,
        "v",
        ModifierFlags {
            control: false,
            option: false,
            shift: false,
            command: true,
            function: false,
            caps_lock: false,
        },
        false,
    );
    assert_eq!(paste.action, DecisionAction::InsertText);
    assert_eq!(paste.text(), "tiếng");
    assert!(!paste.consume);
}
