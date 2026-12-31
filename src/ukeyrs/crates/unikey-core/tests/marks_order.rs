//! Nhóm D và hoán vị dấu Telex theo thứ tự linh hoạt.
//! Telex の D 群と自由な声調・字形キー順の検証。

use unikey_core::{HostEvent, KeyInput, Session, TypingConfig, TypingMethod};
use unikey_testkit::{KeyToken, run_tokens};

fn keys_from_str(seq: &str) -> Vec<KeyToken> {
    seq.chars().map(KeyToken::Char).collect()
}

fn type_seq(seq: &str) -> String {
    let (_, final_text) = run_tokens(TypingConfig::default(), &keys_from_str(seq));
    final_text
}

fn type_vni(seq: &str) -> String {
    let config = TypingConfig {
        method: TypingMethod::Vni,
        ..TypingConfig::default()
    };
    let (_, final_text) = run_tokens(config, &keys_from_str(seq));
    final_text
}

const D_GROUP: &[(&str, &str)] = &[
    ("dduocwj", "được"),
    ("dduocjw", "được"),
    ("dduowcj", "được"),
    ("dduowjc", "được"),
    ("dduojcw", "được"),
    ("dduojwc", "được"),
    ("vieetj", "việt"),
    ("vieejt", "việt"),
    ("vietej", "việt"),
    ("vietje", "việt"),
    ("viejet", "việt"),
    ("viejte", "việt"),
    ("tienges", "tiếng"),
    ("tiengse", "tiếng"),
    ("tienegs", "tiếng"),
    ("tienesg", "tiếng"),
    ("tiensge", "tiếng"),
    ("tienseg", "tiếng"),
    ("tieengs", "tiếng"),
    ("tieensg", "tiếng"),
    ("tieesng", "tiếng"),
    ("tiesnge", "tiếng"),
    ("tiesneg", "tiếng"),
    ("tieseng", "tiếng"),
];

#[test]
fn d_group_all_24_permutations_match_after_final_space_and_punctuation() {
    assert_eq!(D_GROUP.len(), 24);
    for (seq, expected) in D_GROUP {
        assert_eq!(type_seq(seq), *expected, "final {seq}");
        assert_eq!(
            type_seq(&format!("{seq} ")),
            format!("{expected} "),
            "space {seq}"
        );
        assert_eq!(
            type_seq(&format!("{seq},")),
            format!("{expected},"),
            "comma {seq}"
        );
        assert_eq!(
            type_seq(&format!("{seq}.")),
            format!("{expected}."),
            "dot {seq}"
        );
        assert_eq!(
            type_seq(&format!("{seq}!")),
            format!("{expected}!"),
            "bang {seq}"
        );
    }
}

#[test]
fn d_group_works_in_vni_equivalent_key_sequences() {
    assert_eq!(type_vni("d9uoc75"), "được");
    assert_eq!(type_vni("vie6t5"), "việt");
    assert_eq!(type_vni("vie65t"), "việt");
    assert_eq!(type_vni("tie6ng1"), "tiếng");
    assert_eq!(type_vni("tie61ng"), "tiếng");
    assert_eq!(type_vni("tie6ng1 "), "tiếng ");
    assert_eq!(type_vni("tie6ng1,"), "tiếng,");
}

#[test]
fn core_cases_01_to_04_chunked_typing_matches_nfc() {
    assert_eq!(type_seq("tienges Vieejt"), "tiếng Việt");
    assert_eq!(type_seq("tienges Vieejt!"), "tiếng Việt!");
    assert_eq!(type_seq("tienges Vieejt."), "tiếng Việt.");
    assert_eq!(type_seq("tienges, Vieejt?"), "tiếng, Việt?");
    assert_eq!(type_seq("tieengs vieejt"), "tiếng việt");
    assert_eq!(type_seq("dduocwj dduocwj"), "được được");
    let (steps, final_text) = run_tokens(TypingConfig::default(), &keys_from_str("tienges"));
    assert_eq!(final_text, "tiếng");
    assert!(steps.contains(&"tiêng".to_string()));
    assert_eq!(steps.last().map(String::as_str), Some("tiếng"));
}

#[test]
fn tone_placement_old_and_modern_styles_match_case_09() {
    let modern = TypingConfig::default();
    let old = TypingConfig {
        modern_style: false,
        ..TypingConfig::default()
    };
    let run = |config, seq: &str| run_tokens(config, &keys_from_str(seq)).1;
    assert_eq!(run(modern, "hoas"), "hoá");
    assert_eq!(run(old, "hoas"), "hóa");
    assert_eq!(run(modern, "hoaf"), "hoà");
    assert_eq!(run(old, "hoaf"), "hòa");
    assert_eq!(run(old, "tuys"), "túy");
    assert_eq!(run(old, "tuyf"), "tùy");
    assert_eq!(run(modern, "quyr"), "quỷ");
    assert_eq!(run(old, "quyr"), "quỷ");
    assert_eq!(run(modern, "hoej"), "hoẹ");
    assert_eq!(run(old, "hoej"), "họe");
    assert_eq!(run(modern, "toanx"), "toãn");
    assert_eq!(run(old, "toanx"), "toãn");
    assert_eq!(run(modern, "hoatj"), "hoạt");
    assert_eq!(run(old, "hoatj"), "hoạt");
}

#[test]
fn qu_gi_clusters_and_mixed_case_marks_work() {
    assert_eq!(type_seq("quas"), "quá");
    assert_eq!(type_seq("quys"), "quý");
    assert_eq!(type_seq("gias"), "giá");
    assert_eq!(type_seq("giays"), "giáy");
    assert_eq!(type_seq("nghiengs"), "nghiéng");
    assert_eq!(type_seq("truongf"), "truòng");
    assert_eq!(type_seq("truowngf"), "trường");
    assert_eq!(type_seq("khuyus"), "khuýu");
    assert_eq!(type_seq("quwas"), "quứa");
    assert_eq!(type_seq("DDA"), "ĐA");
    assert_eq!(type_seq("dDa"), "đa");
    assert_eq!(type_seq("TIEENGS"), "TIẾNG");
    assert_eq!(type_seq("Vieetj"), "Việt");
}

#[test]
fn repeat_change_and_remove_tone_keys() {
    assert_eq!(type_seq("tieengss"), "tiêngs");
    assert_eq!(type_seq("tieengsr"), "tiểng");
    assert_eq!(type_seq("tieengsz"), "tiêng");
    assert_eq!(type_seq("vieetjj"), "viêtj");
    assert_eq!(type_seq("vieetjr"), "việtr");
    assert_eq!(type_seq("vieetjz"), "viêt");
    assert_eq!(type_seq("hoaff"), "hoaf");
    assert_eq!(type_seq("hoafr"), "hoả");
    assert_eq!(type_seq("hoafz"), "hoa");
    assert_eq!(type_seq("toanss"), "toans");
    assert_eq!(type_seq("toansr"), "toản");
    assert_eq!(type_seq("toansz"), "toan");
    assert_eq!(type_seq("aaa"), "aa");
}

#[test]
fn repeated_tone_and_anti_overcorrection_boundaries() {
    assert_eq!(type_seq("dduoc w"), "đuoc ư");
    assert_eq!(type_seq("dduoc j"), "đuoc j");
    assert_eq!(type_seq("kas"), "kas");
    assert_eq!(type_seq("kaf"), "kaf");
    assert_eq!(type_seq("quu1"), "quu1");
    assert_eq!(type_seq("too1"), "tô1");
    assert_eq!(type_seq("tieengstieengs"), "tiếngtieengs");
    assert_eq!(type_seq("tieengs123"), "tiếng123");
    assert_eq!(type_seq("tieengs\ntieengs"), "tiếngtiếng");
    assert_eq!(type_seq("tieengs(tieengs)"), "tiếng(tiếng)");
    let mut session = Session::new(TypingConfig::default());
    for ch in "dduoc".chars() {
        let _ = session.process_key(KeyInput::Char(ch));
    }
    let space = session.process_key(KeyInput::Char(' '));
    assert!(space.finalize);
    assert_eq!(space.text, "đuoc");
    let _ = session.process_event(HostEvent::Command {
        kind: unikey_core::HostCommand::Other,
        host_cancel: false,
    });
    let fresh = session.process_key(KeyInput::Char('w'));
    assert_eq!(fresh.text, "ư");
}
