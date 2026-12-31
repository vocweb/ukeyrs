//! ブリッジ統合テスト用の補助です。
//! Hỗ trợ kiểm thử tích hợp cầu nối.

#![allow(dead_code)]

use tempfile::TempDir;
use ukeyrs_config::ConfigPaths;
use ukeyrs_macos_ime::{
    BridgeEngine, ClientState, ConfigSyncOptions, Decision, DecisionAction, KeyEventKind,
    RawKeyEvent, SessionHandle, shortcut::ModifierFlags,
};

pub fn open_engine(start_watch: bool) -> (TempDir, BridgeEngine, ConfigPaths) {
    let dir = tempfile::tempdir().expect("tempdir");
    let paths = ConfigPaths::from_dir(dir.path().join("profile"));
    let engine = BridgeEngine::open(
        paths.clone(),
        ConfigSyncOptions {
            start_ipc: true,
            start_watch,
        },
    )
    .expect("open engine");
    (dir, engine, paths)
}

pub fn client_state() -> ClientState {
    ClientState {
        supports_unicode: true,
        marked: None,
        selection: Some(ukeyrs_macos_ime::composition::Utf16Range::new(0, 0)),
    }
}

pub fn modifiers() -> ModifierFlags {
    ModifierFlags::default()
}

pub fn char_event<'a>(text: &'a str) -> RawKeyEvent<'a> {
    RawKeyEvent {
        kind: KeyEventKind::KeyDown,
        key_code: 0,
        modifiers: ModifierFlags::default(),
        is_repeat: false,
        characters: text,
        key_name: text,
    }
}

pub fn press_char(
    engine: &mut BridgeEngine,
    handle: SessionHandle,
    token: u64,
    text: &str,
) -> Decision {
    let event = char_event(text);
    engine
        .handle_key(handle, token, &event, client_state(), true)
        .expect("handle key")
}

pub fn press_key(
    engine: &mut BridgeEngine,
    handle: SessionHandle,
    token: u64,
    key_code: u16,
    key_name: &str,
    modifiers: ModifierFlags,
    is_repeat: bool,
) -> Decision {
    let event = RawKeyEvent {
        kind: KeyEventKind::KeyDown,
        key_code,
        modifiers,
        is_repeat,
        characters: "",
        key_name,
    };
    engine
        .handle_key(handle, token, &event, client_state(), true)
        .expect("handle key")
}

pub fn type_text(
    engine: &mut BridgeEngine,
    handle: SessionHandle,
    token: u64,
    text: &str,
) -> Decision {
    let mut last = None;
    for ch in text.chars() {
        let single = ch.to_string();
        last = Some(press_char(engine, handle, token, &single));
    }
    last.unwrap_or_else(|| Decision::new(handle, token))
}

pub fn type_with_marked(
    engine: &mut BridgeEngine,
    handle: SessionHandle,
    token: u64,
    text: &str,
    location: usize,
) -> (ClientState, Decision) {
    let mut state = ClientState {
        supports_unicode: true,
        marked: Some(ukeyrs_macos_ime::composition::Utf16Range::new(location, 0)),
        selection: Some(ukeyrs_macos_ime::composition::Utf16Range::new(location, 0)),
    };
    state.marked = None;
    let mut last = Decision::new(handle, token);
    for ch in text.chars() {
        let single = ch.to_string();
        let event = RawKeyEvent {
            kind: KeyEventKind::KeyDown,
            key_code: 0,
            modifiers: ModifierFlags::default(),
            is_repeat: false,
            characters: &single,
            key_name: &single,
        };
        let decision = engine
            .handle_key(handle, token, &event, state, true)
            .expect("handle key");
        if decision.action == DecisionAction::SetMarked {
            let length = decision.text().encode_utf16().count();
            state.marked = Some(ukeyrs_macos_ime::composition::Utf16Range::new(
                location, length,
            ));
        }
        last = decision;
    }
    (state, last)
}

pub fn active_session(engine: &mut BridgeEngine, token: u64) -> SessionHandle {
    let handle = engine.create_session().expect("create session");
    engine
        .activate(handle, token, client_state())
        .expect("activate session");
    handle
}
