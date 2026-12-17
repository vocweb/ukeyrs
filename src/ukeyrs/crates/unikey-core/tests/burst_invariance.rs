//! Bất biến theo thời gian và độc lập giữa các phiên.
//! 時間非依存とセッション間の独立不変条件の検証。

use unikey_core::{HostEvent, KeyInput, Session, TypingConfig};
use unikey_testkit::{KeyToken, run_tokens};

fn sequence_final(seq: &str) -> String {
    let keys: Vec<KeyToken> = seq.chars().map(KeyToken::Char).collect();
    run_tokens(TypingConfig::default(), &keys).1
}

#[test]
fn same_key_order_is_deterministic_without_timers() {
    let samples = [
        "dduocwj",
        "tieengs Vieejt!",
        "tieengs, Vieejt?",
        "hoafr",
        "quwas",
        "nghiengs",
        "dduoc w",
    ];
    for sample in samples {
        let first = sequence_final(sample);
        for _ in 0..20 {
            assert_eq!(sequence_final(sample), first, "repeat {sample}");
        }
    }
}

#[test]
fn two_sessions_interleaved_stay_isolated() {
    let mut first = Session::new(TypingConfig::default());
    let mut second = Session::new(TypingConfig::default());
    let first_keys = ['d', 'd', 'u', 'o', 'c', 'w', 'j'];
    let second_keys = ['t', 'i', 'e', 'e', 'n', 'g', 's'];
    for (a, b) in first_keys.iter().zip(second_keys.iter()) {
        let out_a = first.process_key(KeyInput::Char(*a));
        let out_b = second.process_key(KeyInput::Char(*b));
        assert!(out_a.consumed);
        assert!(out_b.consumed);
        // 無関係なホスト通知は入力中の変換状態を乱してはいけません。
        // Thông báo chủ phiên không liên quan không được phá trạng thái soạn đang hoạt động.
        let other = first.process_event(HostEvent::Other);
        assert!(other.pass_through);
    }
    assert_eq!(first.output(), "được");
    assert_eq!(second.output(), "tiếng");
}

#[test]
fn unrelated_events_between_keys_do_not_change_result() {
    let mut plain = Session::new(TypingConfig::default());
    let mut interrupted = Session::new(TypingConfig::default());
    for ch in "tieengs".chars() {
        let _ = plain.process_key(KeyInput::Char(ch));
        let _ = interrupted.process_event(HostEvent::Other);
        let _ = interrupted.process_key(KeyInput::Char(ch));
    }
    assert_eq!(plain.output(), "tiếng");
    assert_eq!(interrupted.output(), "tiếng");
}

#[test]
fn two_sessions_with_different_configs_do_not_share_state() {
    let mut modern = Session::new(TypingConfig::default());
    let old_config = TypingConfig {
        modern_style: false,
        ..TypingConfig::default()
    };
    let mut old = Session::new(old_config);
    for ch in "hoas".chars() {
        let _ = modern.process_key(KeyInput::Char(ch));
        let _ = old.process_key(KeyInput::Char(ch));
    }
    assert_eq!(modern.output(), "hoá");
    assert_eq!(old.output(), "hóa");
}
