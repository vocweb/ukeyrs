//! Vùng Unicode xung quanh soạn thảo: emoji, chữ Nhật, chuỗi tổ hợp.
//! 絵文字・日本語・結合文字列など、編集領域周辺の Unicode 境界の検証。

use unikey_core::{EventOutcome, HostEvent, KeyInput, Session, TextMetrics, TypingConfig};

fn type_word(session: &mut Session, text: &str) {
    for ch in text.chars() {
        let out = session.process_key(KeyInput::Char(ch));
        assert!(out.consumed, "char {ch} consumed");
    }
}

#[test]
fn surrounding_emoji_and_japanese_stay_intact_outside_owned_region() {
    let mut host = String::from("😀日本");
    let mut session = Session::new(TypingConfig::default());
    type_word(&mut session, "tieengs");
    assert_eq!(session.output(), "tiếng");
    let separator = session.process_key(KeyInput::Char('!'));
    assert_eq!(separator.outcome, EventOutcome::CommitBeforeSeparator);
    assert_eq!(separator.text, "tiếng");
    host.push_str(separator.text);
    host.push('!');
    let external = session.process_key(KeyInput::Char('😀'));
    assert_eq!(external.outcome, EventOutcome::HandledByApp);
    assert!(!external.consumed);
    assert!(external.pass_through);
    assert_eq!(external.text, "");
    host.push('😀');
    assert_eq!(host, "😀日本tiếng!😀");
    let backspace = session.process_key(KeyInput::Backspace);
    assert_eq!(backspace.outcome, EventOutcome::HandledByApp);
    assert!(backspace.pass_through);
}

#[test]
fn non_ascii_char_commits_word_without_splitting_input_character() {
    let mut session = Session::new(TypingConfig::default());
    type_word(&mut session, "tiees");
    let japanese = session.process_key(KeyInput::Char('日'));
    assert_eq!(japanese.outcome, EventOutcome::CommitBeforeSeparator);
    assert!(japanese.finalize);
    assert!(japanese.pass_through);
    assert!(!japanese.consumed);
    assert_eq!(japanese.text, "tiế");
    assert!(!japanese.text.contains('日'));
    let next = session.process_key(KeyInput::Char('a'));
    assert_eq!(next.text, "a");
}

#[test]
fn combining_sequence_outside_composition_is_not_normalized_or_split() {
    let mut host = String::from("e\u{0301}");
    let mut session = Session::new(TypingConfig::default());
    // 入力中に基本文字 e と結合記号を渡すと単語境界で分かれ、コア所有の書記素の内部では分かれません。
    // Khi đang soạn, cơ sở e rồi dấu kết hợp tách tại ranh giới từ, không tách trong cụm ký tự lõi sở hữu.
    let first = session.process_key(KeyInput::Char('e'));
    assert_eq!(first.text, "e");
    let combining = session.process_key(KeyInput::Char('\u{0301}'));
    assert_eq!(combining.outcome, EventOutcome::CommitBeforeSeparator);
    assert_eq!(combining.text, "e");
    assert!(combining.pass_through);
    host.push_str(combining.text);
    host.push('\u{0301}');
    assert_eq!(host, "e\u{0301}e\u{0301}");
    type_word(&mut session, "tieengs");
    assert_eq!(session.output(), "tiếng");
    assert!(
        session
            .output()
            .chars()
            .all(|ch| !matches!(ch as u32, 0x0300..=0x036F))
    );
    let copy = session.process_event(HostEvent::CompositionRejected {
        host_accepted_scalars: 0,
    });
    assert_eq!(copy.outcome, EventOutcome::CompositionRejected);
    assert_eq!(copy.text, "");
}

#[test]
fn backspace_inside_composition_removes_whole_vietnamese_grapheme() {
    let surrounding = String::from("日本");
    let mut session = Session::new(TypingConfig::default());
    type_word(&mut session, "tieengs");
    let after_one = session.process_key(KeyInput::Backspace);
    assert_eq!(after_one.text, "tiến");
    let after_two = session.process_key(KeyInput::Backspace);
    assert_eq!(after_two.text, "tiế");
    let after_three = session.process_key(KeyInput::Backspace);
    assert_eq!(after_three.text, "ti");
    assert_eq!(surrounding, "日本");
    let metrics = TextMetrics::measure("tiếng");
    assert_eq!(metrics.utf8_bytes, 7);
    assert_eq!(metrics.utf16_units, 5);
    assert_eq!(metrics.scalars, 5);
    assert_eq!(metrics.graphemes, 5);
}

#[test]
fn multi_scalar_unicode_outside_core_is_never_owned() {
    let mut session = Session::new(TypingConfig::default());
    let family = "👨‍👩‍👧‍👦";
    for ch in family.chars() {
        let out = session.process_key(KeyInput::Char(ch));
        assert!(!out.consumed);
        assert!(out.pass_through);
        assert_eq!(out.text, "");
    }
    assert_eq!(session.output(), "");
    let a = session.process_key(KeyInput::Char('a'));
    assert!(a.consumed);
    assert_eq!(a.text, "a");
}
