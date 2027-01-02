//! 省略入力の照合・展開・取り消しのテストです。
//! Kiểm thử khớp, mở rộng và bỏ qua gõ tắt.

mod support;

use support::{commit, commit_with, compose, session};
use unikey_core::{
    Charset, HostCommand, HostEvent, KeyInput, KeyPolicy, MAX_MACROS, MAX_OUTPUT_BYTES, MacroError,
    MacroTable, Session, TypingConfig, TypingMethod,
};

fn with_macros(config: TypingConfig, items: &[(&str, &str)]) -> Session {
    let mut session = Session::new(config);
    session.set_macros(MacroTable::new(items.iter().copied()).expect("valid macros"));
    session
}

const SAMPLE: &[(&str, &str)] = &[
    ("vn", "Việt Nam"),
    ("VN", "VIỆT NAM"),
    ("tks", "cảm ơn bạn"),
    ("as", "áo sơ mi"),
    ("đc", "được"),
    ("btw", "by the way"),
    ("nl", "a\nb"),
];

#[test]
fn expands_on_typed_word_ends_and_passes_the_separator_through() {
    let mut session = with_macros(TypingConfig::default(), SAMPLE);
    for (keys, expected) in [
        ("vn", "Việt Nam"),
        ("VN", "VIỆT NAM"),
        ("Vn", "Việt Nam"),
        ("tks", "cảm ơn bạn"),
        ("ddc", "được"),
        ("btw", "by the way"),
        ("nl", "a\nb"),
        ("vnn", "vnn"),
    ] {
        for separator in [' ', ',', '.'] {
            assert_eq!(
                commit_with(&mut session, keys, separator),
                expected,
                "{keys}"
            );
        }
    }
}

#[test]
fn a_valid_vietnamese_word_beats_an_abbreviation_with_the_same_keys() {
    let mut session = with_macros(TypingConfig::default(), SAMPLE);
    assert_eq!(commit(&mut session, "as"), "á");
    assert_eq!(commit(&mut session, "ass"), "áo sơ mi");
}

#[test]
fn only_enter_and_tab_expand_among_commands() {
    for (kind, expected) in [
        (HostCommand::Enter, "Việt Nam"),
        (HostCommand::Tab, "Việt Nam"),
        (HostCommand::Escape, "vn"),
        (HostCommand::ArrowLeft, "vn"),
        (HostCommand::Shortcut, "vn"),
    ] {
        let mut session = with_macros(TypingConfig::default(), SAMPLE);
        compose(&mut session, "vn");
        let output = session.process_event(HostEvent::Command {
            kind,
            host_cancel: false,
        });
        assert_eq!(output.text, expected);
    }
}

#[test]
fn the_next_word_starts_clean_after_an_expansion() {
    let mut session = with_macros(TypingConfig::default(), SAMPLE);
    assert_eq!(commit(&mut session, "vn"), "Việt Nam");
    assert_eq!(compose(&mut session, "tieengs"), "tiếng");
    session.reset();
    compose(&mut session, "vn");
    session.process_key(KeyInput::Backspace);
    assert_eq!(commit(&mut session, "a"), "va");
}

#[test]
fn clearing_the_table_or_direct_mode_stops_expansion() {
    let mut session = with_macros(TypingConfig::default(), SAMPLE);
    session.set_macros(MacroTable::default());
    assert_eq!(commit(&mut session, "vn"), "vn");

    let mut direct = with_macros(
        TypingConfig {
            viet_key: false,
            ..TypingConfig::default()
        },
        SAMPLE,
    );
    assert!(!direct.process_key(KeyInput::Char('v')).consumed);
    assert_eq!(commit(&mut crate::session(TypingMethod::Telex), "vn"), "vn");
}

#[test]
fn replacement_uses_the_output_charset_without_losing_unmappable_text() {
    let charset = |charset| TypingConfig {
        charset,
        ..TypingConfig::default()
    };
    let items = &[("vn", "Việt 東")];
    for (target, expected) in [
        (Charset::Utf8Nfd, "Vie\u{323}\u{302}t 東"),
        (Charset::Tcvn3Abc, "ViÖt 東"),
        (Charset::Viqr, "Vie^.t 東"),
    ] {
        assert_eq!(
            commit(&mut with_macros(charset(target), items), "vn"),
            expected
        );
    }
}

#[test]
fn the_longest_replacement_fits_with_an_included_separator() {
    let long = "ế".repeat(256);
    let mut session = with_macros(
        TypingConfig {
            charset: Charset::Utf8Nfd,
            ..TypingConfig::default()
        },
        &[("a", &long)],
    );
    session.process_key(KeyInput::Char('a'));
    let output = session.process_key_with_policy(
        KeyInput::Char('。'),
        KeyPolicy {
            insert_separators: true,
        },
    );
    assert!(output.consumed && output.text.ends_with('。'));
    assert!(output.text.len() <= MAX_OUTPUT_BYTES);
    assert_eq!(output.text.chars().count(), 256 * 3 + 1);
}

#[test]
fn invalid_tables_are_rejected() {
    let error = |items: &[(&str, &str)]| MacroTable::new(items.iter().copied()).err();
    for key in ["", "a\u{7}"] {
        assert_eq!(
            error(&[("ok", "x"), (key, "x")]),
            Some(MacroError::InvalidKey { index: 1 })
        );
    }
    assert!(error(&[(&"a".repeat(32), "x")]).is_none());
    assert!(error(&[(&"a".repeat(33), "x")]).is_some());
    assert!(error(&[("a", &"x".repeat(256))]).is_none());
    assert_eq!(
        error(&[("a", &"x".repeat(257))]),
        Some(MacroError::InvalidText { index: 0 })
    );
    assert!(error(&[("a", "\u{0}")]).is_some());
    assert!(MacroTable::new((0..MAX_MACROS).map(|_| ("a", "b"))).is_ok());
    assert!(matches!(
        MacroTable::new((0..=MAX_MACROS).map(|_| ("a", "b"))),
        Err(MacroError::TooMany)
    ));
}

#[test]
fn viqr_escaped_punctuation_follows_the_expansion() {
    let mut session = with_macros(
        TypingConfig {
            method: TypingMethod::Viqr,
            ..TypingConfig::default()
        },
        &[("ko", "không"), ("vn", "Việt Nam")],
    );
    assert_eq!(commit(&mut session, "ko\\."), "không.");
    assert_eq!(commit(&mut session, "vn\\?"), "Việt Nam?");
}

#[test]
fn stale_keys_do_not_block_a_raw_key_match() {
    let mut session = with_macros(TypingConfig::default(), &[("ddc", "được")]);
    compose(&mut session, "ass");
    session.process_key(KeyInput::Backspace);
    session.process_key(KeyInput::Backspace);
    assert_eq!(commit(&mut session, "ddc"), "được");
}
