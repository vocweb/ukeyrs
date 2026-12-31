//! Bảng sự kiện, vòng đời phiên, cập nhật cấu hình và quyền xử lý phím.
//! イベント表・セッション寿命・設定更新・キー所有権の検証。

use unikey_core::{
    EventOutcome, HostCommand, HostEvent, KeyInput, KeyPolicy, LimitReason, Session, TypingConfig,
    TypingMethod,
};

fn type_word(session: &mut Session, text: &str) {
    for ch in text.chars() {
        let outcome = session.process_key(KeyInput::Char(ch));
        assert!(outcome.consumed, "char {ch} should be consumed");
    }
}

#[test]
fn sensitive_field_clears_old_state_and_blocks_everything_until_released() {
    let mut session = Session::new(TypingConfig::default());
    type_word(&mut session, "tieeng");
    assert_eq!(session.output(), "tiêng");
    let event = session.process_event(HostEvent::SensitiveField { active: true });
    assert_eq!(event.outcome, EventOutcome::Protected);
    assert!(event.cancel);
    assert_eq!(event.text, "");
    assert!(!session.is_composing());
    let blocked = session.process_key(KeyInput::Char('s'));
    assert_eq!(blocked.outcome, EventOutcome::Protected);
    assert!(!blocked.consumed);
    assert!(blocked.pass_through);
    let toggle = session.process_event(HostEvent::ModeToggle {
        viet_key: false,
        auto_repeat: false,
    });
    assert_eq!(toggle.outcome, EventOutcome::Protected);
    assert!(session.mode_viet());
    let command = session.process_event(HostEvent::Command {
        kind: HostCommand::Enter,
        host_cancel: false,
    });
    assert_eq!(command.outcome, EventOutcome::Protected);
    let release = session.process_event(HostEvent::SensitiveField { active: false });
    assert_eq!(release.outcome, EventOutcome::Ignored);
    assert!(!session.is_sensitive());
    let first = session.process_key(KeyInput::Char('t'));
    assert!(first.consumed);
    assert_eq!(first.text, "t");
    type_word(&mut session, "ieengs");
    assert_eq!(session.output(), "tiếng");
}

#[test]
fn ownership_loss_drops_state_and_rejects_late_work_until_acquired() {
    let mut session = Session::new(TypingConfig::default());
    type_word(&mut session, "dduocwj");
    assert_eq!(session.output(), "được");
    let lost = session.process_event(HostEvent::OwnershipLost);
    assert_eq!(lost.outcome, EventOutcome::Canceled);
    assert!(lost.cancel);
    assert_eq!(lost.text, "");
    let late = session.process_key(KeyInput::Char('a'));
    assert_eq!(late.outcome, EventOutcome::HandledByApp);
    assert!(late.pass_through);
    assert!(!late.consumed);
    let late_toggle = session.process_event(HostEvent::ModeToggle {
        viet_key: false,
        auto_repeat: false,
    });
    assert_eq!(late_toggle.outcome, EventOutcome::HandledByApp);
    assert!(session.mode_viet());
    let acquired = session.process_event(HostEvent::OwnershipAcquired);
    assert_eq!(acquired.outcome, EventOutcome::Ignored);
    let first = session.process_key(KeyInput::Char('v'));
    assert!(first.consumed);
    assert_eq!(first.text, "v");
}

#[test]
fn focus_move_commits_only_when_host_allows() {
    let mut allowed = Session::new(TypingConfig::default());
    type_word(&mut allowed, "tieengs");
    let outcome = allowed.process_event(HostEvent::FocusWillChange {
        host_allows_commit: true,
    });
    assert_eq!(outcome.outcome, EventOutcome::CommitBeforeMove);
    assert!(outcome.finalize);
    assert_eq!(outcome.text, "tiếng");
    let after = allowed.process_key(KeyInput::Char('a'));
    assert_eq!(after.outcome, EventOutcome::HandledByApp);
    assert!(after.pass_through);
    let _ = allowed.process_event(HostEvent::OwnershipAcquired);
    let fresh = allowed.process_key(KeyInput::Char('a'));
    assert_eq!(fresh.text, "a");

    let mut denied = Session::new(TypingConfig::default());
    type_word(&mut denied, "tieengs");
    let outcome = denied.process_event(HostEvent::FocusWillChange {
        host_allows_commit: false,
    });
    assert_eq!(outcome.outcome, EventOutcome::Canceled);
    assert!(outcome.cancel);
    assert!(!outcome.finalize);
    assert_eq!(outcome.text, "");
}

#[test]
fn mode_toggle_commits_once_and_ignores_auto_repeat() {
    let mut session = Session::new(TypingConfig::default());
    type_word(&mut session, "dduocwj");
    let repeat = session.process_event(HostEvent::ModeToggle {
        viet_key: false,
        auto_repeat: true,
    });
    assert_eq!(repeat.outcome, EventOutcome::Ignored);
    assert!(repeat.consumed);
    assert!(!repeat.finalize);
    assert_eq!(repeat.text, "được");
    assert!(session.mode_viet());
    let toggle = session.process_event(HostEvent::ModeToggle {
        viet_key: false,
        auto_repeat: false,
    });
    assert_eq!(
        toggle.outcome,
        EventOutcome::ModeChanged { viet_key: false }
    );
    assert!(toggle.finalize);
    assert!(toggle.consumed);
    assert_eq!(toggle.text, "được");
    assert!(!toggle.mode_viet);
    let raw = session.process_key(KeyInput::Char('t'));
    assert_eq!(raw.outcome, EventOutcome::HandledByApp);
    assert!(raw.pass_through);
    let back = session.process_event(HostEvent::ModeToggle {
        viet_key: true,
        auto_repeat: false,
    });
    assert_eq!(back.outcome, EventOutcome::ModeChanged { viet_key: true });
    assert!(back.consumed);
    assert!(!back.finalize);
    assert_eq!(back.text, "");
    let typing = session.process_key(KeyInput::Char('a'));
    assert!(typing.consumed);
    assert_eq!(typing.text, "a");
}

#[test]
fn composition_rejection_discards_temp_and_reports_accepted_prefix() {
    let mut session = Session::new(TypingConfig::default());
    type_word(&mut session, "tieengs");
    assert_eq!(session.output(), "tiếng");
    let rejected = session.process_event(HostEvent::CompositionRejected {
        host_accepted_scalars: 2,
    });
    assert_eq!(rejected.outcome, EventOutcome::CompositionRejected);
    assert!(rejected.cancel);
    assert_eq!(rejected.accepted_scalars, 2);
    assert_eq!(rejected.limit, Some(LimitReason::CompositionRejected));
    assert_eq!(rejected.text, "");
    let next = session.process_key(KeyInput::Char('v'));
    assert!(next.consumed);
    assert_eq!(next.text, "v");
    type_word(&mut session, "ieetj");
    assert_eq!(session.output(), "việt");

    let mut clamp = Session::new(TypingConfig::default());
    type_word(&mut clamp, "dduoc");
    let rejected = clamp.process_event(HostEvent::CompositionRejected {
        host_accepted_scalars: 999,
    });
    assert_eq!(rejected.accepted_scalars, 4);
}

#[test]
fn host_commands_commit_once_or_cancel_with_priority() {
    for command in [
        HostCommand::Enter,
        HostCommand::Tab,
        HostCommand::ArrowLeft,
        HostCommand::ArrowRight,
        HostCommand::ArrowUp,
        HostCommand::ArrowDown,
        HostCommand::Escape,
        HostCommand::Shortcut,
        HostCommand::Other,
    ] {
        let mut session = Session::new(TypingConfig::default());
        type_word(&mut session, "tieengs");
        let outcome = session.process_event(HostEvent::Command {
            kind: command,
            host_cancel: false,
        });
        assert_eq!(outcome.outcome, EventOutcome::CommitAndHandCommand(command));
        assert!(outcome.finalize);
        assert!(outcome.pass_through);
        assert_eq!(outcome.text, "tiếng");
        let after = session.process_event(HostEvent::Command {
            kind: command,
            host_cancel: false,
        });
        assert_eq!(after.outcome, EventOutcome::HandledByApp);
        assert_eq!(after.text, "");
    }

    let mut cancel = Session::new(TypingConfig::default());
    type_word(&mut cancel, "tieengs");
    let canceled = cancel.process_event(HostEvent::Command {
        kind: HostCommand::Escape,
        host_cancel: true,
    });
    assert_eq!(canceled.outcome, EventOutcome::Canceled);
    assert!(canceled.cancel);
    assert!(!canceled.finalize);
    assert_eq!(canceled.text, "");
    let fresh = cancel.process_key(KeyInput::Char('a'));
    assert_eq!(fresh.text, "a");
}

#[test]
fn paste_is_passed_through_without_key_analysis() {
    let mut session = Session::new(TypingConfig::default());
    type_word(&mut session, "tieengs");
    let pasted = session.process_event(HostEvent::Paste);
    assert_eq!(pasted.outcome, EventOutcome::PastePassThrough);
    assert!(pasted.finalize);
    assert!(pasted.pass_through);
    assert_eq!(pasted.text, "tiếng");
    let fresh = session.process_key(KeyInput::Char('a'));
    assert_eq!(fresh.text, "a");
    let mut empty = Session::new(TypingConfig::default());
    let empty_paste = empty.process_event(HostEvent::Paste);
    assert_eq!(empty_paste.outcome, EventOutcome::PastePassThrough);
    assert!(!empty_paste.finalize);
    assert!(empty_paste.pass_through);
}

#[test]
fn separator_default_hands_key_to_app_and_insert_policy_consumes_it() {
    let mut session = Session::new(TypingConfig::default());
    type_word(&mut session, "tieengs");
    let space = session.process_key(KeyInput::Char(' '));
    assert_eq!(space.outcome, EventOutcome::CommitBeforeSeparator);
    assert!(!space.consumed);
    assert!(space.finalize);
    assert!(space.pass_through);
    assert_eq!(space.text, "tiếng");
    let next = session.process_key(KeyInput::Char('v'));
    assert_eq!(next.text, "v");

    let mut inserted = Session::new(TypingConfig::default());
    type_word(&mut inserted, "tieengs");
    let outcome = inserted.process_key_with_policy(
        KeyInput::Char(' '),
        KeyPolicy {
            insert_separators: true,
        },
    );
    assert_eq!(outcome.outcome, EventOutcome::CommitIncludingSeparator);
    assert!(outcome.consumed);
    assert!(outcome.finalize);
    assert_eq!(outcome.text, "tiếng ");
    let next = inserted.process_key(KeyInput::Char('v'));
    assert_eq!(next.text, "v");

    let mut empty = Session::new(TypingConfig::default());
    let space = empty.process_key(KeyInput::Char(' '));
    assert_eq!(space.outcome, EventOutcome::HandledByApp);
    assert!(!space.consumed);
    assert!(space.pass_through);
}

#[test]
fn backspace_only_edits_owned_temp_and_returns_key_when_empty() {
    let mut session = Session::new(TypingConfig::default());
    type_word(&mut session, "tieengs");
    let back = session.process_key(KeyInput::Backspace);
    assert!(back.consumed);
    assert_eq!(back.text, "tiến");
    let back = session.process_key(KeyInput::Backspace);
    assert_eq!(back.text, "tiế");
    let back = session.process_key(KeyInput::Backspace);
    assert_eq!(back.text, "ti");
    type_word(&mut session, "ngs");
    assert_eq!(session.output(), "tings");
    for _ in 0..5 {
        let _ = session.process_key(KeyInput::Backspace);
    }
    assert_eq!(session.output(), "");
    let passed = session.process_key(KeyInput::Backspace);
    assert_eq!(passed.outcome, EventOutcome::HandledByApp);
    assert!(!passed.consumed);
    assert!(passed.pass_through);
}

#[test]
fn live_config_update_keeps_owned_text_and_applies_new_method() {
    let mut session = Session::new(TypingConfig::default());
    let first = session.process_key(KeyInput::Char('a'));
    assert_eq!(first.text, "a");
    let before = session.config_revision();
    let updated_config = TypingConfig {
        method: TypingMethod::Vni,
        modern_style: true,
        ..TypingConfig::default()
    };
    let revision = session.update_config(updated_config).expect("valid update");
    assert_eq!(revision, before + 1);
    assert_eq!(session.config().method, TypingMethod::Vni);
    let tone = session.process_key(KeyInput::Char('1'));
    assert!(tone.consumed);
    assert_eq!(tone.text, "á");
    let reset = session.process_key(KeyInput::Char('z'));
    // VNI では z は通常の文字として追加されます。
    // Trong VNI, z là chữ cái thường được nối vào.
    assert_eq!(reset.text, "áz");
}

#[test]
fn reset_and_close_clear_state_and_close_rejects_later_work() {
    let mut session = Session::new(TypingConfig::default());
    type_word(&mut session, "dduocwj");
    let revision = session.config_revision();
    let result = session.update_config(TypingConfig::default());
    assert_eq!(result, Ok(revision + 1));
    session.reset();
    assert_eq!(session.output(), "");
    assert!(!session.is_composing());
    assert!(session.mode_viet());
    assert_eq!(session.config_revision(), revision + 1);
    let fresh = session.process_key(KeyInput::Char('a'));
    assert_eq!(fresh.text, "a");
    session.close();
    assert!(session.is_closed());
    assert_eq!(session.output(), "");
    let blocked = session.process_key(KeyInput::Char('b'));
    assert_eq!(blocked.outcome, EventOutcome::HandledByApp);
    assert!(blocked.pass_through);
    let blocked_event = session.process_event(HostEvent::OwnershipAcquired);
    assert_eq!(blocked_event.outcome, EventOutcome::HandledByApp);
}
