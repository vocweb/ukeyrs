//! 出力文字集合と手動変換のテストです。
//! Kiểm thử bảng mã đầu ra và chuyển mã thủ công.

mod support;

use support::{commit, compose};
use unikey_core::{
    Charset, ConvertOptions, EventOutcome, HostEvent, KeyInput, LimitReason, Session, TypingConfig,
    TypingMethod, convert,
};

const SAMPLE: &str = "Gõ tiếng Việt nhanh và chính xác.";
const LEGACY: [Charset; 3] = [Charset::Tcvn3Abc, Charset::VniWindows, Charset::Viqr];
const PLAIN: ConvertOptions = ConvertOptions {
    strip_marks: false,
    normalize_nfc: true,
};
const STRIP: ConvertOptions = ConvertOptions {
    strip_marks: true,
    normalize_nfc: true,
};

fn with_charset(method: TypingMethod, charset: Charset) -> Session {
    Session::new(TypingConfig {
        method,
        charset,
        ..TypingConfig::default()
    })
}

#[test]
fn typing_emits_the_selected_charset_while_composing_and_on_commit() {
    for (charset, expected) in [
        (Charset::Utf8Nfc, "tiếng"),
        (Charset::Utf8Nfd, "tie\u{302}\u{301}ng"),
        (Charset::Tcvn3Abc, "tiÕng"),
        (Charset::VniWindows, "tieáng"),
        (Charset::Viqr, "tie^'ng"),
    ] {
        for (method, keys) in [
            (TypingMethod::Telex, "tieengs"),
            (TypingMethod::Vni, "tie6ng1"),
        ] {
            let mut session = with_charset(method, charset);
            assert_eq!(compose(&mut session, keys), expected);
            session.reset();
            assert_eq!(commit(&mut session, keys), expected);
        }
    }
}

#[test]
fn backspace_removes_one_vietnamese_letter_in_every_charset() {
    for charset in LEGACY.into_iter().chain([Charset::Utf8Nfd]) {
        let mut session = with_charset(TypingMethod::Telex, charset);
        compose(&mut session, "ees");
        session.process_key(KeyInput::Backspace);
        assert_eq!(session.output(), "");
        assert!(!session.is_composing());
    }
}

#[test]
fn rejection_and_limits_use_the_emitted_text() {
    let mut session = with_charset(TypingMethod::Telex, Charset::Viqr);
    compose(&mut session, "ees");
    let output = session.process_event(HostEvent::CompositionRejected {
        host_accepted_scalars: 9,
    });
    assert_eq!(output.accepted_scalars, 3);

    let mut session = Session::with_limits(
        TypingConfig {
            charset: Charset::Viqr,
            ..TypingConfig::default()
        },
        unikey_core::Limits {
            max_temp_scalars: 3,
            ..unikey_core::Limits::DEFAULT
        },
    )
    .expect("limits");
    compose(&mut session, "ees");
    let output = session.process_key(KeyInput::Char('n'));
    assert_eq!(
        output.outcome,
        EventOutcome::LimitReached(LimitReason::TempScalars)
    );
    assert_eq!(output.text, "e^'");
}

#[test]
fn every_pair_of_charsets_round_trips_vietnamese_text() {
    let all = [Charset::Utf8Nfc, Charset::Utf8Nfd]
        .into_iter()
        .chain(LEGACY)
        .collect::<Vec<_>>();
    for &from in &all {
        let source = convert(SAMPLE, Charset::Utf8Nfc, from, PLAIN);
        for &to in &all {
            let there = convert(&source.text, from, to, PLAIN);
            assert!(there.lost.is_empty());
            let back = convert(&there.text, to, Charset::Utf8Nfc, PLAIN);
            assert_eq!(back.text, SAMPLE, "{from:?} -> {to:?}");
        }
    }
    assert_eq!(SAMPLE.chars().count(), 33);
}

#[test]
fn losses_are_reported_at_their_output_position() {
    let result = convert("Họp 東京!", Charset::Utf8Nfc, Charset::Tcvn3Abc, PLAIN);
    assert_eq!(result.text, "Häp ??!");
    assert!(
        result
            .lost
            .iter()
            .all(|range| &result.text[range.clone()] == "?")
    );
    assert_eq!(result.lost.len(), 2);
    // 元からある `?` は損失に数えません。
    // Dấu `?` có sẵn trong nguồn không bị tính là mất mát.
    assert!(
        convert("à?", Charset::Utf8Nfc, Charset::Viqr, PLAIN)
            .lost
            .is_empty()
    );
}

#[test]
fn stripping_marks_still_reports_characters_the_target_cannot_hold() {
    for from in [Charset::Utf8Nfc, Charset::Utf8Nfd, Charset::Viqr] {
        let source = convert(SAMPLE, Charset::Utf8Nfc, from, PLAIN).text;
        for to in LEGACY {
            let result = convert(&source, from, to, STRIP);
            assert_eq!(result.text, "Go tieng Viet nhanh va chinh xac.");
        }
    }
    let result = convert("Đường 東", Charset::Utf8Nfc, Charset::Tcvn3Abc, STRIP);
    assert_eq!((result.text.as_str(), result.lost.len()), ("Duong ?", 1));
}

#[test]
fn normalization_choice_controls_decomposed_input() {
    let nfd = convert("ế", Charset::Utf8Nfc, Charset::Utf8Nfd, PLAIN).text;
    let raw = ConvertOptions {
        strip_marks: false,
        normalize_nfc: false,
    };
    assert_eq!(
        convert(&nfd, Charset::Utf8Nfc, Charset::Utf8Nfc, raw).text,
        "ế"
    );
    assert_eq!(
        convert(&nfd, Charset::Utf8Nfc, Charset::Viqr, PLAIN).text,
        "e^'"
    );
    assert_eq!(
        convert(&nfd, Charset::Utf8Nfc, Charset::Viqr, raw)
            .lost
            .len(),
        2
    );
    assert_eq!(
        convert(&nfd, Charset::Utf8Nfd, Charset::Viqr, raw).text,
        "e^'"
    );
    assert_eq!(
        convert("", Charset::Viqr, Charset::Tcvn3Abc, PLAIN).text,
        ""
    );
}

#[test]
fn viqr_escapes_plain_punctuation_that_would_read_as_a_mark() {
    for (text, viqr) in [
        ("Tôi đi xa.", "To^i ddi xa\\."),
        ("add", "ad\\d"),
        ("ddd", "d\\d\\d"),
        ("a\\.b", "a\\\\.b"),
        ("tiếng? 'à'", "tie^'ng? 'a`'"),
        ("ă(â^", "a((a^^"),
    ] {
        let encoded = convert(text, Charset::Utf8Nfc, Charset::Viqr, PLAIN);
        assert_eq!(
            convert(&encoded.text, Charset::Viqr, Charset::Utf8Nfc, PLAIN).text,
            text
        );
        assert_eq!(encoded.text, viqr);
    }
    assert_eq!(
        convert("xá.", Charset::Utf8Nfc, Charset::Viqr, STRIP).text,
        "xa."
    );
}

#[test]
fn a_lost_character_never_reads_back_as_a_mark() {
    for (text, viqr) in [
        ("xa東", "xa\\?"),
        ("to😀", "to\\?"),
        ("a’", "a\\?"),
        ("東", "?"),
    ] {
        let result = convert(text, Charset::Utf8Nfc, Charset::Viqr, PLAIN);
        assert_eq!(result.text, viqr);
        assert_eq!(result.lost.len(), 1);
        assert_eq!(&result.text[result.lost[0].clone()], "?");
    }
}

#[test]
fn viqr_reports_the_one_sequence_it_cannot_write() {
    for text in ["dđ", "DĐ", "add đ dđ"] {
        let result = convert(text, Charset::Utf8Nfc, Charset::Viqr, PLAIN);
        assert_eq!(result.lost.len(), 1, "{text}");
        assert_eq!(&result.text[result.lost[0].clone()], "?");
    }
    for text in ["Dđ", "dĐ", "ddđ"] {
        let result = convert(text, Charset::Utf8Nfc, Charset::Viqr, PLAIN);
        assert!(result.lost.is_empty(), "{text} -> {}", result.text);
        let back = convert(&result.text, Charset::Viqr, Charset::Utf8Nfc, PLAIN);
        assert_eq!(back.text, text);
    }
    // 原文の `\\` は、変換時に付ける `\\` とは別物です。
    // Dấu `\\` có sẵn trong văn bản khác với `\\` do bộ chuyển đổi thêm vào.
    assert_eq!(
        convert("\\dđ", Charset::Utf8Nfc, Charset::Viqr, PLAIN)
            .lost
            .len(),
        1
    );
    assert!(
        convert("đd đđ", Charset::Utf8Nfc, Charset::Viqr, PLAIN)
            .lost
            .is_empty()
    );
}
