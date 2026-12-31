//! 設定同期・IPC・メニュー操作の統合テストです。
//! Kiểm thử tích hợp đồng bộ cấu hình, IPC và thao tác menu.

mod support;

use std::time::{Duration, Instant};

use support::{active_session, client_state, open_engine, type_text, type_with_marked};
use ukeyrs_config::{
    AppConfig, ConfigIpcClient, ConfigPaths, ConfigStore, InputMode, TypingMethod,
};
use ukeyrs_macos_ime::commands::{OPEN_ABOUT, OPEN_PANEL, OPEN_SETTINGS};
use ukeyrs_macos_ime::composition::Utf16Range;
use ukeyrs_macos_ime::{ClientState, DecisionAction};

#[test]
fn ipc_config_update_applies_before_next_key_without_disk_read() {
    let (dir, mut engine, paths) = open_engine(false);
    let handle = active_session(&mut engine, 1);
    let _ = type_text(&mut engine, handle, 1, "tieengs");
    let config_file = paths.config_file();
    let _ = std::fs::remove_file(&config_file);

    let updated = AppConfig {
        revision: 1,
        mode: InputMode::Direct,
        ..AppConfig::default()
    };
    let endpoint = paths.ipc_endpoint();
    let ack =
        ConfigIpcClient::notify(&endpoint, &updated, Duration::from_secs(2)).expect("ipc notify");
    assert_eq!(ack, 1);
    assert!(
        !config_file.exists(),
        "IPC apply must not write the disk file"
    );

    let space = support::char_event(" ");
    let decision = engine
        .handle_key(
            handle,
            1,
            &space,
            ClientState {
                supports_unicode: true,
                marked: Some(Utf16Range::new(0, 5)),
                selection: Some(Utf16Range::new(5, 0)),
            },
            true,
        )
        .expect("next key after IPC");
    assert_eq!(decision.action, DecisionAction::InsertText);
    assert_eq!(decision.text(), "tiếng");
    assert!(!decision.consume);
    assert!(decision.menu_changed);
    assert!(
        !config_file.exists(),
        "key handling must not read config disk file"
    );
    let pass = support::press_char(&mut engine, handle, 1, "a");
    assert_eq!(pass.action, DecisionAction::None);
    assert!(!pass.consume);
    assert_eq!(engine.current_config().mode, InputMode::Direct);

    let _ = dir;
}

#[test]
fn watcher_fallback_picks_up_external_config_write() {
    let (_dir, mut engine, paths) = open_engine(true);
    let store = ConfigStore::new(paths.clone());
    let _ = store
        .update(0, |config| {
            config.mode = InputMode::Direct;
            Ok(())
        })
        .expect("external config write");
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        if engine.current_config().mode == InputMode::Direct {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "watcher fallback did not update config"
        );
        std::thread::sleep(Duration::from_millis(25));
    }
}

#[test]
fn menu_actions_commit_composition_and_persist_config() {
    let (_dir, mut engine, paths) = open_engine(false);
    let handle = active_session(&mut engine, 1);
    let (state, _) = type_with_marked(&mut engine, handle, 1, "tieengs", 2);

    let direct = engine
        .apply_menu_action(
            handle,
            1,
            state,
            ukeyrs_platform::menu::MenuAction::ModeDirect.id(),
        )
        .expect("menu direct");
    assert_eq!(direct.action, DecisionAction::InsertText);
    assert_eq!(direct.text(), "tiếng");
    assert_eq!(direct.replacement, Some(Utf16Range::new(2, 5)));
    assert!(direct.menu_changed);
    assert!(!direct.mode_viet);
    let loaded = ConfigStore::new(paths.clone()).load().expect("load").config;
    assert_eq!(loaded.mode, InputMode::Direct);

    let snapshot = engine.menu_snapshot().expect("menu snapshot");
    let direct_entry = snapshot
        .entries
        .iter()
        .find(|entry| entry.action_id == ukeyrs_platform::menu::MenuAction::ModeDirect.id())
        .expect("direct entry");
    assert!(direct_entry.checked);
    let v_entry = snapshot
        .entries
        .iter()
        .find(|entry| entry.action_id == ukeyrs_platform::menu::MenuAction::ModeVietnamese.id())
        .expect("v entry");
    assert!(!v_entry.checked);

    let vni = engine
        .apply_menu_action(
            handle,
            1,
            client_state(),
            ukeyrs_platform::menu::MenuAction::MethodVni.id(),
        )
        .expect("menu vni");
    assert!(vni.menu_changed);
    let loaded = ConfigStore::new(paths.clone()).load().expect("load").config;
    assert_eq!(loaded.typing_method, TypingMethod::Vni);
    let snapshot = engine.menu_snapshot().expect("menu snapshot");
    let vni_child = snapshot
        .entries
        .iter()
        .find(|entry| {
            entry.action_id == ukeyrs_platform::menu::MenuAction::MethodVni.id()
                && entry.parent_index.is_some()
        })
        .expect("vni child");
    assert!(vni_child.checked);

    let panel = engine
        .apply_menu_action(
            handle,
            1,
            client_state(),
            ukeyrs_platform::menu::MenuAction::OpenControlPanel.id(),
        )
        .expect("open panel");
    assert_eq!(panel.open_target, OPEN_PANEL);
    let settings = engine
        .apply_menu_action(
            handle,
            1,
            client_state(),
            ukeyrs_platform::menu::MenuAction::OpenSettings.id(),
        )
        .expect("open settings");
    assert_eq!(settings.open_target, OPEN_SETTINGS);
    let about = engine
        .apply_menu_action(
            handle,
            1,
            client_state(),
            ukeyrs_platform::menu::MenuAction::OpenAbout.id(),
        )
        .expect("open about");
    assert_eq!(about.open_target, OPEN_ABOUT);
}

#[test]
fn config_paths_helper_is_available_for_tests() {
    let dir = tempfile::tempdir().unwrap();
    let paths = ConfigPaths::from_dir(dir.path().join("profile"));
    assert!(paths.config_file().ends_with("config.json"));
}
