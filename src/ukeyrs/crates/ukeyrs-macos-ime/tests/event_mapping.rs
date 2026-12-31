//! イベント分類の統合テストです。
//! Kiểm thử tích hợp phân loại sự kiện.

use ukeyrs_config::{AppConfig, InputMode, KeyCombo};
use ukeyrs_macos_ime::HostCommandKind;
use ukeyrs_macos_ime::event_mapper::{KeyEventKind, MappedEvent, RawKeyEvent, map_event};
use ukeyrs_macos_ime::shortcut::ModifierFlags;

fn event<'a>(
    key_code: u16,
    characters: &'a str,
    key_name: &'a str,
    modifiers: ModifierFlags,
    is_repeat: bool,
) -> RawKeyEvent<'a> {
    RawKeyEvent {
        kind: KeyEventKind::KeyDown,
        key_code,
        modifiers,
        is_repeat,
        characters,
        key_name,
    }
}

fn mods(control: bool, option: bool, shift: bool, command: bool) -> ModifierFlags {
    ModifierFlags {
        control,
        option,
        shift,
        command,
        function: false,
        caps_lock: false,
    }
}

#[test]
fn hotkey_respects_enabled_state_rebinding_and_repeat_skip() {
    let mut config = AppConfig::default();
    assert_eq!(
        map_event(
            &event(9, "v", "v", mods(true, true, false, false), false),
            &config
        ),
        MappedEvent::ModeToggle {
            viet_key: false,
            auto_repeat: false
        }
    );
    config.shortcut.enabled = false;
    assert_eq!(
        map_event(
            &event(9, "v", "v", mods(true, true, false, false), false),
            &config
        ),
        MappedEvent::HostCommand {
            kind: HostCommandKind::Shortcut,
            host_cancel: false
        }
    );
    config.shortcut.enabled = true;
    config.shortcut.combo = KeyCombo::parse("ctrl+alt+e").unwrap();
    assert_eq!(
        map_event(
            &event(14, "e", "e", mods(true, true, false, false), true),
            &config
        ),
        MappedEvent::ModeToggle {
            viet_key: false,
            auto_repeat: true
        }
    );
    assert_ne!(
        map_event(
            &event(9, "v", "v", mods(true, true, false, false), false),
            &config
        ),
        MappedEvent::ModeToggle {
            viet_key: false,
            auto_repeat: false
        }
    );
}

#[test]
fn paste_commands_and_printable_keys_classify_consistently() {
    let config = AppConfig::default();
    assert_eq!(
        map_event(
            &event(9, "v", "v", mods(false, false, false, true), false),
            &config
        ),
        MappedEvent::Paste
    );
    assert_eq!(
        map_event(
            &event(51, "", "", mods(false, false, false, false), false),
            &config
        ),
        MappedEvent::Backspace
    );
    assert_eq!(
        map_event(
            &event(49, " ", " ", mods(false, false, false, false), false),
            &config
        ),
        MappedEvent::Char(' ')
    );
    assert_eq!(
        map_event(
            &event(36, "\r", "\r", mods(false, false, false, false), false),
            &config
        ),
        MappedEvent::HostCommand {
            kind: HostCommandKind::Enter,
            host_cancel: false
        }
    );
    let direct = AppConfig {
        mode: InputMode::Direct,
        ..AppConfig::default()
    };
    assert_eq!(
        map_event(
            &event(9, "v", "v", mods(true, true, false, false), false),
            &direct
        ),
        MappedEvent::ModeToggle {
            viet_key: true,
            auto_repeat: false
        }
    );
}
