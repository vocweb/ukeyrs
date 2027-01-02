//! Simple Telex、VIQR、利用者定義方式の受け入れテストです。
//! Kiểm thử Simple Telex, VIQR và kiểu gõ tự định nghĩa.

mod support;

use support::{commit, commit_with, compose, session};
use unikey_core::{
    CustomMethod, CustomMethodError, EventOutcome, KeyInput, Session, TypingConfig, TypingMethod,
};

const TELEX_KEYS: [&str; 10] = ["s", "f", "r", "x", "j", "aa ee oo", "w", "w", "dd", "z"];
const VNI_KEYS: [&str; 10] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "0"];

fn custom(keys: [&str; 10]) -> Session {
    let mut session = session(TypingMethod::Custom);
    session.set_custom_method(CustomMethod::parse(keys).expect("valid keys"));
    session
}

#[test]
fn simple_telex_keeps_a_lone_w_and_matches_telex_elsewhere() {
    for (keys, telex, simple) in [
        ("w", "ư", "w"),
        ("W", "Ư", "W"),
        ("window", "ưindow", "window"),
        ("quw", "quư", "quw"),
        ("uw", "ư", "ư"),
        ("dduwowcj", "được", "được"),
        ("tieengs", "tiếng", "tiếng"),
        ("nghieengx", "nghiễng", "nghiễng"),
        ("truwowngf", "trường", "trường"),
        ("tesst", "test", "test"),
    ] {
        assert_eq!(compose(&mut session(TypingMethod::Telex), keys), telex);
        assert_eq!(
            compose(&mut session(TypingMethod::SimpleTelex), keys),
            simple
        );
    }
}

#[test]
fn viqr_marks_apply_only_where_they_can_act() {
    for (keys, expected) in [
        ("tie^'ng", "tiếng"),
        ("tie^ng'", "tiếng"),
        ("tieng^'", "tiếng"),
        ("Vie^.t", "Việt"),
        ("ddu+o+.c", "được"),
        ("dduoc+.", "được"),
        ("thuo+?", "thuở"),
        ("huo+", "huơ"),
        ("\\dev", "\\dev"),
        ("d\\d", "dd"),
        ("DDa`", "Đà"),
        ("a(n", "ăn"),
        ("hoa?", "hoả"),
        ("nga~", "ngã"),
        ("quye^`n", "quyền"),
        ("u*", "ư"),
        ("quo+", "quơ"),
        ("a^^", "a^"),
        ("ban..", "ban."),
        ("ban\\.", "ban."),
        ("a\\'", "a'"),
    ] {
        assert_eq!(
            compose(&mut session(TypingMethod::Viqr), keys),
            expected,
            "{keys}"
        );
    }
}

#[test]
fn viqr_punctuation_without_a_target_still_ends_the_word() {
    for keys in ["text.", "bc?", "ban,", "ban\\..", "con("] {
        let mut session = session(TypingMethod::Viqr);
        let (head, last) = keys.split_at(keys.len() - 1);
        let shown = compose(&mut session, head);
        let output = session.process_key(KeyInput::Char(last.chars().next().unwrap()));
        assert_eq!(
            output.outcome,
            EventOutcome::CommitBeforeSeparator,
            "{keys}"
        );
        assert_eq!(output.text, shown);
        assert!(!output.consumed && output.pass_through);
    }
    let mut session = session(TypingMethod::Viqr);
    for ch in ".?'^(+~`".chars() {
        let output = session.process_key(KeyInput::Char(ch));
        assert_eq!(output.outcome, EventOutcome::HandledByApp);
    }
}

#[test]
fn punctuation_is_never_a_mark_in_letter_and_digit_methods() {
    for method in [
        TypingMethod::Telex,
        TypingMethod::SimpleTelex,
        TypingMethod::Vni,
    ] {
        for ch in "'`?~.^(+*\\".chars() {
            assert_eq!(commit_with(&mut session(method), "ban", ch), "ban");
        }
    }
}

#[test]
fn custom_presets_type_the_same_words_as_their_base_method() {
    for (telex, vni, expected) in [
        ("tieengs", "tie6ng1", "tiếng"),
        ("dduocwj", "d9uoc75", "được"),
        ("vieejt", "vie65t", "việt"),
        ("DDaf", "D9a2", "Đà"),
        ("nawm", "na8m", "năm"),
        ("muaw", "mua7", "mưa"),
        ("toanfz", "toan20", "toan"),
        ("aaa", "a66", "a"),
    ] {
        let telex_out = compose(&mut custom(TELEX_KEYS), telex);
        let vni_out = compose(&mut custom(VNI_KEYS), vni);
        if expected == "a" {
            assert_eq!((telex_out.as_str(), vni_out.as_str()), ("aa", "a6"));
        } else {
            assert_eq!(telex_out, expected, "{telex}");
            assert_eq!(vni_out, expected, "{vni}");
        }
    }
}

#[test]
fn custom_keys_may_be_reassigned_to_symbols_or_left_empty() {
    let mut keys = TELEX_KEYS;
    keys[0] = "/";
    keys[9] = "";
    assert_eq!(compose(&mut custom(keys), "tieeng/"), "tiếng");
    assert_eq!(compose(&mut custom(keys), "tieengs"), "tiêngs");
    assert_eq!(compose(&mut custom(keys), "af"), "à");
    assert_eq!(compose(&mut custom(keys), "afz"), "àz");
    assert_eq!(commit_with(&mut custom(keys), "bcd", '/'), "bcd");
}

#[test]
fn invalid_custom_keys_are_rejected_with_their_position() {
    let with = |index: usize, value: &'static str| {
        let mut keys = TELEX_KEYS;
        keys[index] = value;
        CustomMethod::parse(keys)
    };
    assert_eq!(with(9, "s"), Err(CustomMethodError::Conflict { index: 9 }));
    assert_eq!(with(4, "S"), Err(CustomMethodError::Conflict { index: 4 }));
    for (index, value) in [
        (0, "abc"),
        (0, "ss"),
        (5, "xx"),
        (8, "ad"),
        (2, "ế"),
        (0, "s s"),
    ] {
        assert_eq!(
            with(index, value),
            Err(CustomMethodError::InvalidKey { index })
        );
    }
    assert_eq!(
        CustomMethod::parse(TELEX_KEYS.into_iter().take(9)),
        Err(CustomMethodError::WrongCount)
    );
    assert_eq!(
        CustomMethod::parse(TELEX_KEYS.into_iter().chain(["q"])),
        Err(CustomMethodError::WrongCount)
    );
}

#[test]
fn custom_method_without_keys_passes_letters_through_unchanged() {
    assert_eq!(
        compose(&mut session(TypingMethod::Custom), "tieengs"),
        "tieengs"
    );
}

#[test]
fn backspace_then_retype_keeps_extended_methods_consistent() {
    let mut viqr = session(TypingMethod::Viqr);
    assert_eq!(compose(&mut viqr, "tie^'n"), "tiến");
    viqr.process_key(KeyInput::Backspace);
    viqr.process_key(KeyInput::Backspace);
    assert_eq!(viqr.output(), "ti");
    assert_eq!(commit(&mut viqr, "a"), "tia");
    assert_eq!(
        commit(&mut Session::new(TypingConfig::default()), "tieengs"),
        "tiếng"
    );
}
