//! Hợp đồng kiểu dữ liệu, giới hạn và fixture chuẩn cho M1.
//! コントラクト型・制限・M1 標準フィクスチャの検証。

use std::collections::BTreeSet;
use std::path::PathBuf;

use unikey_core::{
    ABI_VERSION, CONFIG_SCHEMA_VERSION, Charset, ConfigError, EventOutcome, HostEvent, KeyInput,
    LimitReason, LimitUnit, Limits, MAX_RAW_KEYS, MAX_TEMP_GRAPHEMES, MAX_TEMP_SCALARS,
    MAX_TEMP_UTF8_BYTES, MAX_TEMP_UTF16_UNITS, Session, TextMetrics, TypingConfig, TypingMethod,
};
use unikey_testkit::{
    Classification, M0_COMPAT_COUNT, M0_CORPUS_EXPECTED_SHA256, M0_CORPUS_INPUT_SHA256, M0_GROUPS,
    M0_INTENTIONAL_COUNT, M0_TOTAL_CASES, load_fixture, verify_m0_manifest,
};

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/m0-corpus.json")
}

#[test]
fn default_config_matches_pinned_m0_golden_config() {
    let config = TypingConfig::default();
    assert_eq!(config.method, TypingMethod::Telex);
    assert!(config.modern_style);
    assert!(config.free_marking);
    assert!(config.spell_check);
    assert!(!config.auto_restore);
    assert!(config.viet_key);
    assert_eq!(config.charset, Charset::Utf8Nfc);
    assert_eq!(config.validate(), Ok(()));
    assert_eq!(CONFIG_SCHEMA_VERSION, 1);
    assert_eq!(ABI_VERSION, 1);
}

#[test]
fn config_abi_validation_rejects_unknown_values() {
    assert_eq!(
        TypingConfig::from_abi(0, true, true, true, false, true, 1),
        Err(ConfigError::UnsupportedMethod)
    );
    assert_eq!(
        TypingConfig::from_abi(9, true, true, true, false, true, 1),
        Err(ConfigError::UnsupportedMethod)
    );
    assert_eq!(
        TypingConfig::from_abi(1, true, true, true, false, true, 2),
        Err(ConfigError::UnsupportedCharset)
    );
    let ok = TypingConfig::from_abi(2, false, true, false, true, false, 1).expect("valid abi");
    assert_eq!(ok.method, TypingMethod::Vni);
    assert!(!ok.modern_style);
    assert!(ok.free_marking);
    assert!(!ok.spell_check);
    assert!(ok.auto_restore);
    assert!(!ok.viet_key);
}

#[test]
fn published_limits_are_consistent_and_validated() {
    let limits = Limits::DEFAULT;
    assert_eq!(limits.validate(), Ok(()));
    assert_eq!(limits.max_raw_keys, MAX_RAW_KEYS);
    assert_eq!(limits.max_temp_utf8_bytes, MAX_TEMP_UTF8_BYTES);
    assert_eq!(limits.max_temp_utf16_units, MAX_TEMP_UTF16_UNITS);
    assert_eq!(limits.max_temp_scalars, MAX_TEMP_SCALARS);
    assert_eq!(limits.max_temp_graphemes, MAX_TEMP_GRAPHEMES);
    assert_eq!(
        limits.check(MAX_RAW_KEYS + 1, 0, 0, 0, 0),
        Some(LimitReason::RawKeys)
    );
    assert_eq!(
        limits.check(0, MAX_TEMP_UTF8_BYTES + 1, 0, 0, 0),
        Some(LimitReason::TempUtf8Bytes)
    );
    assert_eq!(
        limits.check(0, 0, MAX_TEMP_UTF16_UNITS + 1, 0, 0),
        Some(LimitReason::TempUtf16Units)
    );
    assert_eq!(
        limits.check(0, 0, 0, MAX_TEMP_SCALARS + 1, 0),
        Some(LimitReason::TempScalars)
    );
    assert_eq!(
        limits.check(0, 0, 0, 0, MAX_TEMP_GRAPHEMES + 1),
        Some(LimitReason::TempGraphemes)
    );
    assert_eq!(limits.check(0, 0, 0, 0, 0), None);
    assert_eq!(
        Limits {
            max_raw_keys: 0,
            ..limits
        }
        .validate(),
        Err(ConfigError::InvalidLimit)
    );
    assert_eq!(
        Limits {
            max_temp_scalars: MAX_TEMP_SCALARS + 1,
            ..limits
        }
        .validate(),
        Err(ConfigError::InvalidLimit)
    );
}

#[test]
fn limit_units_distinguish_utf8_utf16_scalars_and_graphemes() {
    let metrics = TextMetrics::measure("ế");
    assert_eq!(metrics.utf8_bytes, 3);
    assert_eq!(metrics.utf16_units, 1);
    assert_eq!(metrics.scalars, 1);
    assert_eq!(metrics.graphemes, 1);
    let empty = TextMetrics::measure("");
    assert_eq!(empty.utf8_bytes, 0);
    assert_eq!(empty.utf16_units, 0);
    assert_eq!(empty.scalars, 0);
    assert_eq!(empty.graphemes, 0);
    assert_eq!(LimitUnit::RawKeys, LimitUnit::RawKeys);
    assert_eq!(LimitReason::CompositionRejected.as_abi(), 6);
}

#[test]
fn empty_input_and_empty_backspace_are_handled_without_state() {
    let mut session = Session::new(TypingConfig::default());
    assert_eq!(session.output(), "");
    assert!(!session.is_composing());
    let backspace = session.process_key(KeyInput::Backspace);
    assert_eq!(backspace.outcome, EventOutcome::HandledByApp);
    assert!(!backspace.consumed);
    assert!(backspace.pass_through);
    assert_eq!(backspace.text, "");
    let space = session.process_key(KeyInput::Char(' '));
    assert_eq!(space.outcome, EventOutcome::HandledByApp);
    assert!(!space.consumed);
    assert!(space.pass_through);
    assert_eq!(space.text, "");
    let ch = session.process_key(KeyInput::Char('a'));
    assert_eq!(ch.outcome, EventOutcome::Compose);
    assert!(ch.consumed);
    assert_eq!(ch.text, "a");
    let lost = session.process_event(HostEvent::OwnershipLost);
    assert_eq!(lost.outcome, EventOutcome::Canceled);
    assert_eq!(lost.text, "");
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
fn fixture_contains_d_group_core_cases_and_thousand_case_corpus() {
    let corpus = load_fixture(&fixture_path()).expect("fixture must load");
    verify_m0_manifest(&corpus).expect("M0 manifest must verify");
    assert_eq!(corpus.cases.len(), M0_TOTAL_CASES);
    assert!(corpus.cases.len() >= 1000);
    assert_eq!(corpus.compat_count, M0_COMPAT_COUNT);
    assert_eq!(corpus.intentional_count, M0_INTENTIONAL_COUNT);
    assert_eq!(corpus.input_sha256, M0_CORPUS_INPUT_SHA256);
    assert_eq!(corpus.expected_sha256, M0_CORPUS_EXPECTED_SHA256);
    assert_eq!(corpus.by_group.len(), M0_GROUPS.len());
    for (group, count) in M0_GROUPS {
        assert_eq!(corpus.by_group.get(*group), Some(count), "group {group}");
    }
    let ids: BTreeSet<&str> = corpus.cases.iter().map(|case| case.id.as_str()).collect();
    assert_eq!(ids.len(), corpus.cases.len());
    assert!(
        corpus
            .cases
            .iter()
            .all(|case| case.classification == Classification::Compat)
    );
    let telex_keys: BTreeSet<String> = corpus
        .cases
        .iter()
        .filter(|case| case.method_text == "telex")
        .map(|case| {
            case.keys
                .iter()
                .map(|key| match key {
                    unikey_testkit::KeyToken::Char(ch) => *ch,
                    unikey_testkit::KeyToken::Backspace => '\u{8}',
                })
                .collect::<String>()
        })
        .collect();
    for (sequence, expected) in D_GROUP {
        assert!(
            telex_keys.contains(*sequence),
            "missing D sequence {sequence}"
        );
        let case = corpus
            .cases
            .iter()
            .find(|case| {
                case.method_text == "telex"
                    && case
                        .keys
                        .iter()
                        .map(|key| match key {
                            unikey_testkit::KeyToken::Char(ch) => *ch,
                            unikey_testkit::KeyToken::Backspace => '\u{8}',
                        })
                        .collect::<String>()
                        == *sequence
            })
            .expect("D case");
        assert_eq!(case.expected, *expected);
    }
    for required_group in [
        "matrix_core_telex",
        "matrix_core_vni",
        "tone_placement_style",
        "qu_gi_sweep",
        "vowel_cluster_sweep",
        "coda_sweep",
        "repeat_change_remove_tone",
        "case_variants",
        "word_boundary_punctuation",
        "backspace",
        "limits",
        "english_mode",
        "config_variants",
        "onset_sweep",
    ] {
        assert!(corpus.by_group.contains_key(required_group));
    }
    let english_case = corpus
        .cases
        .iter()
        .find(|case| case.group == "english_mode" && case.method_text == "telex")
        .expect("english case");
    assert_eq!(english_case.expected, "software window terminal git rust");
    assert!(!english_case.options.viet_key);
    let boundary_case = corpus
        .cases
        .iter()
        .find(|case| {
            case.group == "word_boundary_punctuation" && case.steps.iter().any(|s| s.contains(','))
        })
        .expect("punctuation case");
    assert!(boundary_case.expected.contains(','));
}
