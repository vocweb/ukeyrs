//! core_session 向けのファジング入力列です。
//! Chuỗi đầu vào fuzzing cho target core_session.

#![no_main]

use std::hint::black_box;

use libfuzzer_sys::fuzz_target;
use unikey_core::{
    Charset, HostCommand, HostEvent, KeyInput, Session, TypingConfig, TypingMethod,
};

const SAMPLE_UNICODE: &[char] = &[
    'đ', 'ư', 'ơ', 'ế', 'ệ', 'ấ', 'ă', 'ộ', '日', '😀', '\u{0301}', '\u{0303}', '\t', '\n', '\u{0008}',
];

fn pick_char(data: &[u8], index: usize) -> char {
    let byte = data[index];
    let next = data.get(index.wrapping_add(1)).copied().unwrap_or(0);
    match byte % 32 {
        0..=7 => (b'a' + (byte % 26)) as char,
        8..=13 => (b'A' + (byte % 26)) as char,
        14 => ' ',
        15 => match byte % 6 {
            0 => ',',
            1 => '.',
            2 => '!',
            3 => '?',
            4 => '(',
            _ => '"',
        },
        16..=23 => SAMPLE_UNICODE[(byte as usize) % SAMPLE_UNICODE.len()],
        24 => char::from_u32(((byte as u32) << 8) | u32::from(next))
            .unwrap_or('a'),
        25 => (b'0' + (byte % 10)) as char,
        26 => 'd',
        27 => 'w',
        28 => 's',
        29 => 'z',
        30 => '1',
        _ => (b'a' + (next % 26)) as char,
    }
}

fuzz_target!(|data: &[u8]| {
    if data.len() < 3 {
        return;
    }
    let method = if data[0] & 1 == 0 {
        TypingMethod::Telex
    } else {
        TypingMethod::Vni
    };
    let config = TypingConfig {
        method,
        modern_style: data[1] & 1 == 0,
        free_marking: data[1] & 2 == 0,
        spell_check: data[1] & 4 == 0,
        auto_restore: data[1] & 8 != 0,
        viet_key: data[1] & 16 == 0,
        charset: Charset::Utf8Nfc,
    };
    let mut session = Session::new(config);
    let limit = data.len().min(1024);
    let mut index = 2_usize;
    while index < limit {
        let byte = data[index];
        let op = byte % 12;
        match op {
            0..=6 => {
                let ch = pick_char(data, index);
                let output = session.process_key(KeyInput::Char(ch));
                black_box(&output);
            }
            7 => {
                let output = session.process_key(KeyInput::Backspace);
                black_box(&output);
            }
            8 => {
                let command = match data[index] % 8 {
                    0 => HostCommand::Enter,
                    1 => HostCommand::Tab,
                    2 => HostCommand::ArrowLeft,
                    3 => HostCommand::ArrowRight,
                    4 => HostCommand::ArrowUp,
                    5 => HostCommand::ArrowDown,
                    6 => HostCommand::Escape,
                    _ => HostCommand::Shortcut,
                };
                let output = session.process_event(HostEvent::Command {
                    kind: command,
                    host_cancel: data[index] & 1 == 1,
                });
                black_box(&output);
            }
            9 => {
                let output = session.process_event(HostEvent::ModeToggle {
                    viet_key: data[index] & 1 == 0,
                    auto_repeat: data[index] & 2 != 0,
                });
                black_box(&output);
            }
            10 => {
                let output = session.process_event(match data[index] % 5 {
                    0 => HostEvent::FocusWillChange {
                        host_allows_commit: data[index] & 1 == 0,
                    },
                    1 => HostEvent::SensitiveField {
                        active: data[index] & 1 == 0,
                    },
                    2 => HostEvent::CompositionRejected {
                        host_accepted_scalars: usize::from(data[index]),
                    },
                    3 => HostEvent::Paste,
                    _ => HostEvent::Other,
                });
                black_box(&output);
            }
            _ => {
                let output = session.process_event(match data[index] % 4 {
                    0 => HostEvent::OwnershipLost,
                    1 => HostEvent::OwnershipAcquired,
                    2 => HostEvent::Other,
                    _ => HostEvent::Command {
                        kind: HostCommand::Shortcut,
                        host_cancel: false,
                    },
                });
                black_box(&output);
            }
        }
        index += 1 + usize::from(data[index] & 1);
    }
    let output = session.output();
    assert!(output.len() <= unikey_core::MAX_TEMP_UTF8_BYTES);
    let _ = black_box(output);
});
