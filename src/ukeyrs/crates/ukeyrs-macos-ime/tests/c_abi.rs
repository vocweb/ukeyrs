//! ブリッジ C ABI のスモークテストです。
//! Kiểm thử nhanh C ABI của cầu nối.

use std::mem::zeroed;
use std::path::Path;

use ukeyrs_macos_ime::{
    STATUS_OK, UkeyrsClientState, UkeyrsDecision, UkeyrsKeyEvent, UkeyrsMenuSnapshot,
    ukeyrs_bridge_abi_version, ukeyrs_bridge_activate, ukeyrs_bridge_handle_key,
    ukeyrs_bridge_init, ukeyrs_bridge_menu_snapshot, ukeyrs_bridge_session_create,
    ukeyrs_bridge_session_destroy, ukeyrs_bridge_shutdown,
};

#[test]
fn c_abi_init_session_key_and_menu_snapshot_round_trip() {
    assert_eq!(ukeyrs_bridge_abi_version(), 1);
    let dir = tempfile::tempdir().unwrap();
    let dir_text = dir.path().join("profile").to_string_lossy().into_owned();
    let status = ukeyrs_bridge_init(dir_text.as_ptr(), dir_text.len());
    assert_eq!(status, STATUS_OK);
    let mut session_id = 0_u64;
    let mut generation = 0_u64;
    assert_eq!(
        ukeyrs_bridge_session_create(&mut session_id, &mut generation),
        STATUS_OK
    );
    assert_ne!(session_id, 0);
    assert_ne!(generation, 0);

    let state = UkeyrsClientState {
        supports_unicode: 1,
        has_marked: 0,
        marked_location: 0,
        marked_length: 0,
        has_selection: 1,
        selection_location: 0,
        selection_length: 0,
        reserved: 0,
    };
    let mut decision: UkeyrsDecision = unsafe { zeroed() };
    assert_eq!(
        ukeyrs_bridge_activate(session_id, generation, 1, &state, &mut decision),
        STATUS_OK
    );

    let text = "t";
    let event = UkeyrsKeyEvent {
        kind: 0,
        key_code: 0,
        modifiers: 0,
        is_repeat: 0,
        characters_utf8: text.as_ptr(),
        characters_len: text.len(),
        key_name_utf8: text.as_ptr(),
        key_name_len: text.len(),
    };
    let mut decision: UkeyrsDecision = unsafe { zeroed() };
    assert_eq!(
        ukeyrs_bridge_handle_key(session_id, generation, 1, &event, &state, 1, &mut decision),
        STATUS_OK
    );
    assert_eq!(decision.action, 1, "expected setMarkedText");
    assert_eq!(decision.consume, 1);
    let seen = std::str::from_utf8(&decision.text[..decision.text_len as usize]).unwrap();
    assert_eq!(seen, "t");

    let mut menu: UkeyrsMenuSnapshot = unsafe { zeroed() };
    assert_eq!(ukeyrs_bridge_menu_snapshot(&mut menu), STATUS_OK);
    assert!(menu.count > 0 && menu.count <= 32);
    let first_label = &menu.entries[0].label;
    let end = first_label
        .iter()
        .position(|b| *b == 0)
        .unwrap_or(first_label.len());
    assert!(
        std::str::from_utf8(&first_label[..end])
            .unwrap()
            .contains("UKeyRs")
    );

    assert_eq!(
        ukeyrs_bridge_session_destroy(session_id, generation),
        STATUS_OK
    );
    ukeyrs_bridge_shutdown();
    let _ = Path::new(&dir_text);
}
