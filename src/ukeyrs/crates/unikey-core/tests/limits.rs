//! Giới hạn công bố theo từng đơn vị và chính sách tràn không tách cụm.
//! 単位ごとの公開制限と、書記素を分断しない溢れ方針の検証。

use unikey_core::{EventOutcome, KeyInput, LimitReason, Limits, Session, TypingConfig};

fn small_limits() -> Limits {
    Limits {
        max_raw_keys: 100,
        max_temp_utf8_bytes: 100,
        max_temp_utf16_units: 100,
        max_temp_scalars: 100,
        max_temp_graphemes: 100,
    }
}

fn max_raw_keys_boundary() {
    let config = TypingConfig::default();
    let mut session = Session::with_limits(
        config,
        Limits {
            max_raw_keys: 3,
            ..small_limits()
        },
    )
    .expect("limits");
    for ch in "ban".chars() {
        let out = session.process_key(KeyInput::Char(ch));
        assert!(out.consumed);
        assert_eq!(out.limit, None);
    }
    assert_eq!(session.output(), "ban");
    let overflow = session.process_key(KeyInput::Char('x'));
    assert_eq!(
        overflow.outcome,
        EventOutcome::LimitReached(LimitReason::RawKeys)
    );
    assert!(overflow.finalize);
    assert!(!overflow.consumed);
    assert!(overflow.pass_through);
    assert_eq!(overflow.limit, Some(LimitReason::RawKeys));
    assert_eq!(overflow.text, "ban");
    let rest = session.process_key(KeyInput::Char('y'));
    assert_eq!(rest.outcome, EventOutcome::HandledByApp);
    assert!(!rest.consumed);
    assert!(rest.pass_through);
    assert_eq!(rest.text, "");
    let separator = session.process_key(KeyInput::Char(' '));
    assert_eq!(separator.outcome, EventOutcome::HandledByApp);
    assert!(separator.pass_through);
    let next_word = session.process_key(KeyInput::Char('a'));
    assert!(next_word.consumed);
    assert_eq!(next_word.text, "a");
    assert_eq!(next_word.limit, None);
}

#[test]
fn overflow_at_each_published_unit_is_reported_separately() {
    // スカラー制限です。
    // Giới hạn điểm mã Unicode.
    let mut scalars = Session::with_limits(
        TypingConfig::default(),
        Limits {
            max_temp_scalars: 2,
            ..small_limits()
        },
    )
    .expect("limits");
    for ch in "ba".chars() {
        assert!(scalars.process_key(KeyInput::Char(ch)).consumed);
    }
    let out = scalars.process_key(KeyInput::Char('n'));
    assert_eq!(
        out.outcome,
        EventOutcome::LimitReached(LimitReason::TempScalars)
    );
    assert_eq!(out.limit, Some(LimitReason::TempScalars));
    assert_eq!(out.text, "ba");

    // UTF-8 バイト制限です（ここではベトナム語文字が 3 バイト）。
    // Giới hạn byte UTF-8 (ký tự tiếng Việt dùng 3 byte ở đây).
    let mut bytes = Session::with_limits(
        TypingConfig::default(),
        Limits {
            max_temp_utf8_bytes: 4,
            ..small_limits()
        },
    )
    .expect("limits");
    for ch in "tiee".chars() {
        let out = bytes.process_key(KeyInput::Char(ch));
        assert!(out.consumed, "key {ch} accepted");
    }
    assert_eq!(bytes.output(), "tiê");
    let out = bytes.process_key(KeyInput::Char('n'));
    assert_eq!(
        out.outcome,
        EventOutcome::LimitReached(LimitReason::TempUtf8Bytes)
    );
    assert_eq!(out.limit, Some(LimitReason::TempUtf8Bytes));
    assert_eq!(out.text, "tiê");

    // UTF-16 コード単位制限です。
    // Giới hạn đơn vị mã UTF-16.
    let mut utf16 = Session::with_limits(
        TypingConfig::default(),
        Limits {
            max_temp_utf16_units: 2,
            ..small_limits()
        },
    )
    .expect("limits");
    for ch in "ba".chars() {
        assert!(utf16.process_key(KeyInput::Char(ch)).consumed);
    }
    let out = utf16.process_key(KeyInput::Char('n'));
    assert_eq!(
        out.outcome,
        EventOutcome::LimitReached(LimitReason::TempUtf16Units)
    );
    assert_eq!(out.limit, Some(LimitReason::TempUtf16Units));

    // 書記素クラスタ制限です。
    // Giới hạn cụm ký tự hiển thị.
    let mut graphemes = Session::with_limits(
        TypingConfig::default(),
        Limits {
            max_temp_graphemes: 2,
            ..small_limits()
        },
    )
    .expect("limits");
    for ch in "ba".chars() {
        assert!(graphemes.process_key(KeyInput::Char(ch)).consumed);
    }
    let out = graphemes.process_key(KeyInput::Char('n'));
    assert_eq!(
        out.outcome,
        EventOutcome::LimitReached(LimitReason::TempGraphemes)
    );
    assert_eq!(out.limit, Some(LimitReason::TempGraphemes));
}

#[test]
fn overflow_keeps_whole_graphemes_and_does_not_reinitialize_mid_word() {
    let mut session = Session::with_limits(
        TypingConfig::default(),
        Limits {
            max_temp_scalars: 2,
            ..small_limits()
        },
    )
    .expect("limits");
    // 3 スカラーの単語を作った後に溢れ、確定テキストが結合記号を含まないことを確認します。
    // Tạo từ 3 điểm mã rồi làm tràn, xác nhận văn bản đã chốt không chứa dấu kết hợp.
    for ch in "tiee".chars() {
        let out = session.process_key(KeyInput::Char(ch));
        if out.outcome == EventOutcome::LimitReached(LimitReason::TempScalars) {
            break;
        }
    }
    let committed = session.output().to_string();
    assert!(!committed.is_empty());
    assert!(
        committed
            .chars()
            .all(|ch| !matches!(ch as u32, 0x0300..=0x036F))
    );
    // 同じ単語の残りは通過し、新しい入力は始まりません。
    // Phần còn lại của cùng từ được chuyển tiếp, không bắt đầu vùng soạn mới.
    let pass = session.process_key(KeyInput::Char('g'));
    assert_eq!(pass.outcome, EventOutcome::HandledByApp);
    assert!(pass.pass_through);
    assert!(!pass.consumed);
    let separator = session.process_key(KeyInput::Char(' '));
    assert!(separator.pass_through);
    let new_word = session.process_key(KeyInput::Char('b'));
    assert!(new_word.consumed);
    assert_eq!(new_word.text, "b");
}

#[test]
fn default_published_raw_limit_matches_constant() {
    assert_eq!(unikey_core::MAX_RAW_KEYS, 256);
    let mut session = Session::new(TypingConfig::default());
    let word = "a".repeat(unikey_core::MAX_RAW_KEYS);
    for ch in word.chars() {
        let out = session.process_key(KeyInput::Char(ch));
        assert!(out.consumed, "should accept up to published limit");
        assert_eq!(out.limit, None);
    }
    let overflow = session.process_key(KeyInput::Char('b'));
    assert_eq!(
        overflow.outcome,
        EventOutcome::LimitReached(LimitReason::RawKeys)
    );
    assert!(!overflow.consumed);
    assert!(overflow.finalize);
    assert_eq!(overflow.limit, Some(LimitReason::RawKeys));
    assert!(!overflow.text.is_empty());
}

#[test]
fn max_raw_keys_boundary_helper_runs() {
    max_raw_keys_boundary();
}

#[test]
fn vni_120_character_reference_boundary_applies_to_last_slot() {
    let config = TypingConfig {
        method: unikey_core::TypingMethod::Vni,
        ..TypingConfig::default()
    };
    let mut tone = Session::new(config);
    for _ in 0..120 {
        assert!(tone.process_key(KeyInput::Char('a')).consumed);
    }
    let out = tone.process_key(KeyInput::Char('1'));
    assert_eq!(out.outcome, EventOutcome::Compose);
    assert_eq!(out.text.chars().count(), 120);
    assert!(out.text.ends_with('á'));
    let mut shape = Session::new(config);
    for _ in 0..120 {
        assert!(shape.process_key(KeyInput::Char('a')).consumed);
    }
    let out = shape.process_key(KeyInput::Char('6'));
    assert!(out.text.ends_with('â'));
    assert_eq!(out.text.chars().count(), 120);
}
