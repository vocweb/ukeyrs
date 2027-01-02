//! M4 の統合テストで共有する入力補助です。
//! Hàm nhập phím dùng chung cho kiểm thử tích hợp M4.
#![allow(dead_code)]

use unikey_core::{KeyInput, Session, TypingConfig, TypingMethod};

pub fn session(method: TypingMethod) -> Session {
    Session::new(TypingConfig {
        method,
        ..TypingConfig::default()
    })
}

pub fn compose(session: &mut Session, keys: &str) -> String {
    for ch in keys.chars() {
        let output = session.process_key(KeyInput::Char(ch));
        assert!(output.consumed, "{ch:?} ended the word in {keys:?}");
    }
    session.output().to_owned()
}

pub fn commit_with(session: &mut Session, keys: &str, separator: char) -> String {
    compose(session, keys);
    let output = session.process_key(KeyInput::Char(separator));
    assert!(output.finalize && !output.consumed);
    output.text.to_owned()
}

pub fn commit(session: &mut Session, keys: &str) -> String {
    commit_with(session, keys, ' ')
}
