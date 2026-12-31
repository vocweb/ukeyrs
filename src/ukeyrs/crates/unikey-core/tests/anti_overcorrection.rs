//! Ca chống đổi nhầm từ khóa, ranh giới từ và chế độ E.
//! 誤変換防止・語境界・E モードの検証。

use unikey_core::{EventOutcome, HostEvent, KeyInput, Session, TypingConfig};
use unikey_testkit::{KeyToken, run_tokens};

fn type_seq(seq: &str) -> String {
    let keys: Vec<KeyToken> = seq.chars().map(KeyToken::Char).collect();
    run_tokens(TypingConfig::default(), &keys).1
}

#[test]
fn wrong_conversion_paths_stay_raw_or_keep_word_intact() {
    assert_eq!(type_seq("kas"), "kas");
    assert_eq!(type_seq("kaf"), "kaf");
    assert_eq!(type_seq("kkas"), "kkas");
    assert_eq!(type_seq("dduocj"), "đuọc");
    assert_eq!(type_seq("dduoc"), "đuoc");
    assert_eq!(type_seq("dduoc w"), "đuoc ư");
    assert_eq!(type_seq("dduoc j"), "đuoc j");
    assert_eq!(type_seq("tieengs Vieejt"), "tiếng Việt");
    assert_eq!(type_seq("tieengs, Vieejt?"), "tiếng, Việt?");
    assert_eq!(type_seq("tieengs\t"), "tiếng\t");
    assert_eq!(type_seq("tieengs\n"), "tiếng");
    assert_eq!(type_seq("tieengs\"tieengs\""), "tiếng\"tiếng\"");
}

#[test]
fn e_mode_passes_every_character_through_unchanged() {
    let config = TypingConfig {
        viet_key: false,
        ..TypingConfig::default()
    };
    for text in [
        "software window terminal git rust",
        "software window terminal git rust 123",
        "hello world",
        "telex vni viqr abc xyz",
        "Gmail GitHub Google",
        "1 2 3 4 5 6 7 8 9 0",
        "a! b? c. d, e; f:",
        "tieengs vieejt dduocwj",
        "the quick brown fox jumps over the lazy dog",
        "foo_bar baz-qux",
        "email@example.com",
        "C++ Rust 2026",
        "1234567890",
        "UKeyRs GPUI Kit",
        "abc def ghi jkl",
    ] {
        let keys: Vec<KeyToken> = text.chars().map(KeyToken::Char).collect();
        assert_eq!(run_tokens(config, &keys).1, text);
    }
}

#[test]
fn mode_toggle_from_v_to_e_and_back_commits_once() {
    let mut session = Session::new(TypingConfig::default());
    for ch in "dduocwj".chars() {
        let _ = session.process_key(KeyInput::Char(ch));
    }
    let toggle = session.process_event(HostEvent::ModeToggle {
        viet_key: false,
        auto_repeat: false,
    });
    assert_eq!(
        toggle.outcome,
        EventOutcome::ModeChanged { viet_key: false }
    );
    assert!(toggle.consumed);
    assert!(toggle.finalize);
    assert_eq!(toggle.text, "được");
    assert!(!toggle.mode_viet);
    let raw = session.process_key(KeyInput::Char('a'));
    assert_eq!(raw.outcome, EventOutcome::HandledByApp);
    assert!(raw.pass_through);
    assert!(!raw.consumed);
    let back = session.process_event(HostEvent::ModeToggle {
        viet_key: true,
        auto_repeat: false,
    });
    assert!(back.consumed);
    assert!(!back.finalize);
    assert!(back.mode_viet);
}
