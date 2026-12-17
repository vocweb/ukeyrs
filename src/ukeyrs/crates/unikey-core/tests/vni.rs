//! Kiểm thử quy tắc VNI và số độc lập.
//! VNI 規則と独立した数字入力の検証。

use unikey_core::{Session, TypingConfig, TypingMethod};
use unikey_testkit::{KeyToken, run_tokens};

fn vni_config() -> TypingConfig {
    TypingConfig {
        method: TypingMethod::Vni,
        ..TypingConfig::default()
    }
}

fn type_vni(seq: &str) -> String {
    let keys: Vec<KeyToken> = seq.chars().map(KeyToken::Char).collect();
    run_tokens(vni_config(), &keys).1
}

#[test]
fn cases_05_to_08_vni_typing_and_editing() {
    assert_eq!(type_vni("tie6ng1 Vie6t5"), "tiếng Việt");
    assert_eq!(type_vni("tie6ng1 Vie6t5!"), "tiếng Việt!");
    assert_eq!(type_vni("tie6ng12"), "tiềng");
    assert_eq!(type_vni("tie6ng13"), "tiểng");
    assert_eq!(type_vni("tie6ng10"), "tiêng");
    assert_eq!(type_vni("toa2"), "toà");
    assert_eq!(type_vni("toa1"), "toá");
    assert_eq!(type_vni("uy2"), "uỳ");
    assert_eq!(type_vni("uy1"), "uý");
    assert_eq!(type_vni("nghie6ng1"), "nghiếng");
    assert_eq!(type_vni("truo7ng2"), "trường");
    assert_eq!(type_vni("khu7u3"), "khửu");
    assert_eq!(type_vni("qua1"), "quá");
    assert_eq!(type_vni("quy1"), "quý");
    assert_eq!(type_vni("gia1"), "giá");
    assert_eq!(type_vni("gia1 gia6y1"), "giá giấy");
    assert_eq!(type_vni("d9a"), "đa");
    assert_eq!(type_vni("D9a"), "Đa");
}

#[test]
fn vni_digits_are_independent_numbers_and_literal_when_inapplicable() {
    assert_eq!(type_vni("9"), "9");
    assert_eq!(type_vni("123"), "123");
    assert_eq!(type_vni("tie6ng1 123"), "tiếng 123");
    assert_eq!(type_vni("1a"), "1a");
    assert_eq!(type_vni("b1a"), "b1a");
    assert_eq!(type_vni("too1"), "too1");
    assert_eq!(type_vni("too5"), "too5");
    assert_eq!(type_vni("quu1"), "quu1");
    assert_eq!(type_vni("qu7a1"), "qu7a1");
    assert_eq!(type_vni("qu7a1 123"), "qu7a1 123");
    assert_eq!(type_vni("tie6ng1123"), "tiêng123");
}

#[test]
fn vni_repeat_change_and_remove_tone() {
    assert_eq!(type_vni("tie6ng11"), "tiêng1");
    assert_eq!(type_vni("tie6ng12"), "tiềng");
    assert_eq!(type_vni("tie6ng13"), "tiểng");
    assert_eq!(type_vni("tie6ng10"), "tiêng");
    assert_eq!(type_vni("vie6t55"), "viêt5");
    assert_eq!(type_vni("vie6t53"), "việt3");
    assert_eq!(type_vni("vie6t50"), "viêt");
    assert_eq!(type_vni("vie6t550"), "viêt50");
    assert_eq!(type_vni("hoa22"), "hoa2");
    assert_eq!(type_vni("hoa23"), "hoả");
    assert_eq!(type_vni("hoa20"), "hoa");
    assert_eq!(type_vni("na822"), "nă2");
    assert_eq!(type_vni("na823"), "nẳ");
    assert_eq!(type_vni("na820"), "nă");
    assert_eq!(type_vni("lu7a44"), "lưa4");
    assert_eq!(type_vni("lu7a43"), "lửa");
    assert_eq!(type_vni("lu7a40"), "lưa");
    assert_eq!(type_vni("khuy33"), "khuy3");
    assert_eq!(type_vni("khuy30"), "khuy");
}

#[test]
fn vni_spell_check_off_allows_tone_after_invalid_literal_digit() {
    let config = TypingConfig {
        method: TypingMethod::Vni,
        spell_check: false,
        ..TypingConfig::default()
    };
    let keys: Vec<KeyToken> = "qu7a1".chars().map(KeyToken::Char).collect();
    assert_eq!(run_tokens(config, &keys).1, "qu7á");
    let mut session = Session::new(config);
    for ch in "qu7a1".chars() {
        let _ = session.process_key(unikey_core::KeyInput::Char(ch));
    }
    assert_eq!(session.output(), "qu7á");
}
