//! 単語終了時の自動復元と、入力中の生キー復元のテストです。
//! Kiểm thử tự khôi phục khi hết từ và trả phím gốc khi còn soạn.

mod support;

use support::{commit, compose};
use unikey_core::{
    EventOutcome, HostCommand, HostEvent, KeyInput, Session, TypingConfig, TypingMethod,
};

fn with_restore(method: TypingMethod, auto_restore: bool) -> Session {
    Session::new(TypingConfig {
        method,
        auto_restore,
        ..TypingConfig::default()
    })
}

#[test]
fn english_words_return_to_the_typed_keys_only_when_enabled() {
    for word in [
        "text", "software", "window", "terminal", "Windows", "expect",
    ] {
        assert_eq!(
            commit(&mut with_restore(TypingMethod::Telex, true), word),
            word
        );
        assert_ne!(
            commit(&mut with_restore(TypingMethod::Telex, false), word),
            word
        );
    }
    assert_eq!(
        commit(&mut with_restore(TypingMethod::Telex, true), "git"),
        "git"
    );
}

#[test]
fn vietnamese_and_ambiguous_words_are_kept() {
    for (keys, expected) in [
        ("tieengs", "tiếng"),
        ("dduocwj", "được"),
        ("nghieeng", "nghiêng"),
        ("khuyur", "khuỷu"),
        ("quaf", "quà"),
        ("gif", "gì"),
        ("dd", "đ"),
        ("w", "ư"),
        // 英単語 rust は有効な音節 rút と同じキーなので、ベトナム語を優先します。
        // Từ tiếng Anh rust trùng phím với âm tiết hợp lệ rút nên ưu tiên tiếng Việt.
        ("rust", "rút"),
    ] {
        assert_eq!(
            commit(&mut with_restore(TypingMethod::Telex, true), keys),
            expected
        );
    }
}

#[test]
fn a_mark_the_user_already_undid_is_not_restored() {
    assert_eq!(
        commit(&mut with_restore(TypingMethod::Telex, true), "tesst"),
        "test"
    );
    assert_eq!(
        commit(&mut with_restore(TypingMethod::Vni, true), "mp3"),
        "mp3"
    );
}

#[test]
fn restoration_follows_backspace_and_moved_tones() {
    let mut session = with_restore(TypingMethod::Telex, true);
    compose(&mut session, "text");
    session.process_key(KeyInput::Backspace);
    session.process_key(KeyInput::Backspace);
    assert_eq!(session.output(), "t");
    assert_eq!(commit(&mut session, "axk"), "taxk");

    let mut session = with_restore(TypingMethod::Telex, true);
    compose(&mut session, "hosa");
    assert_eq!(session.output(), "hoá");
    session.process_key(KeyInput::Backspace);
    assert_eq!(commit(&mut session, "wk"), "howk");
}

#[test]
fn every_way_of_ending_a_word_restores_except_escape() {
    let typed = |event: HostEvent| {
        let mut session = with_restore(TypingMethod::Telex, true);
        compose(&mut session, "text");
        session.process_event(event).text.to_owned()
    };
    let command = |kind| HostEvent::Command {
        kind,
        host_cancel: false,
    };
    for event in [
        command(HostCommand::Enter),
        command(HostCommand::Tab),
        command(HostCommand::ArrowLeft),
        command(HostCommand::Shortcut),
        HostEvent::Paste,
        HostEvent::FocusWillChange {
            host_allows_commit: true,
        },
        HostEvent::ModeToggle {
            viet_key: false,
            auto_repeat: false,
        },
    ] {
        assert_eq!(typed(event), "text", "{event:?}");
    }
    assert_eq!(typed(command(HostCommand::Escape)), "tẽt");
}

#[test]
fn restore_keys_event_returns_raw_keys_and_keeps_composing() {
    let mut session = with_restore(TypingMethod::Telex, false);
    compose(&mut session, "russ");
    let mut session = with_restore(TypingMethod::Telex, false);
    compose(&mut session, "rust");
    let output = session.process_event(HostEvent::RestoreKeys);
    assert_eq!(
        (output.text, output.outcome),
        ("rust", EventOutcome::Compose)
    );
    assert!(output.consumed && output.composing);
    assert_eq!(compose(&mut session, "swa"), "rustswa");
    session.process_key(KeyInput::Backspace);
    assert_eq!(commit(&mut session, "x"), "rustswx");

    let output = session.process_event(HostEvent::RestoreKeys);
    assert_eq!(output.outcome, EventOutcome::HandledByApp);
}

/// `<` は Backspace を表します。
/// Ký hiệu `<` là phím Backspace.
fn commit_edited(session: &mut Session, keys: &str) -> String {
    for ch in keys.chars() {
        session.process_key(match ch {
            '<' => KeyInput::Backspace,
            ch => KeyInput::Char(ch),
        });
    }
    commit(session, "")
}

#[test]
fn escaped_or_repeated_viqr_punctuation_does_not_undo_the_word() {
    for (keys, expected) in [
        ("ba.n\\.", "bạn."),
        ("tie^'ng\\.", "tiếng."),
        ("Vie^.t\\?", "Việt?"),
        ("tie^n..", "tiên."),
        ("te~xt\\.", "te~xt."),
    ] {
        assert_eq!(
            commit(&mut with_restore(TypingMethod::Viqr, true), keys),
            expected
        );
    }
}

#[test]
fn keys_of_an_undone_mark_disappear_with_the_letter_that_replaced_it() {
    for (method, keys, expected) in [
        (TypingMethod::Telex, "tass<<ext", "text"),
        (TypingMethod::Telex, "ass<ak", "aak"),
        (TypingMethod::Telex, "aaa<sk", "ask"),
        (TypingMethod::Telex, "ass<<text", "text"),
        (TypingMethod::Telex, "asz<text", "text"),
        (TypingMethod::Telex, "asff<sk", "ask"),
        (TypingMethod::Vni, "a11<<a1k", "a1k"),
        (TypingMethod::Vni, "a66<1k", "a1k"),
        (TypingMethod::Telex, "uow<tk", "uwtk"),
        (TypingMethod::Vni, "uo7<tk", "u7tk"),
        (TypingMethod::Viqr, "uot+<<tk", "u+tk"),
        (TypingMethod::Custom, "text", "text"),
    ] {
        let mut session = with_restore(method, true);
        assert_eq!(commit_edited(&mut session, keys), expected, "{keys}");
    }
}
