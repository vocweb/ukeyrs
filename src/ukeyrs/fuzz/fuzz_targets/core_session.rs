//! core_session 向けのファジング入力列です。
//! Chuỗi đầu vào fuzzing cho target core_session.

#![no_main]

use std::hint::black_box;

use libfuzzer_sys::fuzz_target;
use unikey_core::{
    Charset, CustomMethod, HostCommand, HostEvent, KeyInput, MAX_OUTPUT_BYTES, MacroTable, Session,
    TypingConfig, TypingMethod,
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
            _ => '\\',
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
    let method = [
        TypingMethod::Telex,
        TypingMethod::Vni,
        TypingMethod::SimpleTelex,
        TypingMethod::Viqr,
        TypingMethod::Custom,
    ][usize::from(data[0] % 5)];
    let config = TypingConfig {
        method,
        modern_style: data[1] & 1 == 0,
        free_marking: data[1] & 2 == 0,
        spell_check: data[1] & 4 == 0,
        auto_restore: data[1] & 8 != 0,
        viet_key: data[1] & 16 == 0,
        charset: [
            Charset::Utf8Nfc,
            Charset::Utf8Nfd,
            Charset::Tcvn3Abc,
            Charset::VniWindows,
            Charset::Viqr,
        ][usize::from((data[0] / 5) % 5)],
    };
    let mut session = Session::new(config);
    if let Ok(custom) =
        CustomMethod::parse(["s", "f", "?", "x", "j .", "aa ee oo", "w", "w (", "dd", "z"])
    {
        session.set_custom_method(custom);
    }
    if data[1] & 32 != 0
        && let Ok(macros) = MacroTable::new([("d", "đường 東😀"), ("as", ""), ("W", "ế\nw")])
    {
        session.set_macros(macros);
    }
    let limit = data.len().min(1024);
    let mut index = 2_usize;
    while index < limit {
        let byte = data[index];
        let op = byte % 12;
        // 余りで操作を選ぶため、同じ下位ビットを再利用せず商で引数を選ぶ。
        // Dùng thương để chọn tham số vì phần dư chọn thao tác đã cố định hai bit thấp.
        let variant = byte / 12;
        match op {
            0..=6 => {
                let ch = pick_char(data, index);
                let output = session.process_key(KeyInput::Char(ch));
                assert!(output.consumed != output.pass_through);
                assert!(output.finalize || output.composing != output.text.is_empty());
            }
            7 => {
                let output = session.process_key(KeyInput::Backspace);
                black_box(&output);
            }
            8 => {
                let command = match variant % 9 {
                    0 => HostCommand::Enter,
                    1 => HostCommand::Tab,
                    2 => HostCommand::ArrowLeft,
                    3 => HostCommand::ArrowRight,
                    4 => HostCommand::ArrowUp,
                    5 => HostCommand::ArrowDown,
                    6 => HostCommand::Escape,
                    7 => HostCommand::Shortcut,
                    _ => HostCommand::Other,
                };
                let output = session.process_event(HostEvent::Command {
                    kind: command,
                    host_cancel: variant >= 9,
                });
                black_box(&output);
            }
            9 => {
                let output = session.process_event(HostEvent::ModeToggle {
                    viet_key: variant & 1 == 0,
                    auto_repeat: variant & 2 != 0,
                });
                black_box(&output);
            }
            10 => {
                let output = session.process_event(match variant % 6 {
                    0 => HostEvent::FocusWillChange {
                        host_allows_commit: variant & 1 == 0,
                    },
                    1 => HostEvent::SensitiveField {
                        active: variant & 1 == 0,
                    },
                    2 => HostEvent::CompositionRejected {
                        host_accepted_scalars: usize::from(
                            data.get(index + 1).copied().unwrap_or(0),
                        ),
                    },
                    3 => HostEvent::Paste,
                    4 => HostEvent::RestoreKeys,
                    _ => HostEvent::Other,
                });
                black_box(&output);
            }
            _ => {
                let output = session.process_event(match variant % 3 {
                    0 => HostEvent::OwnershipLost,
                    1 => HostEvent::OwnershipAcquired,
                    _ => HostEvent::Other,
                });
                black_box(&output);
            }
        }
        index += 1 + usize::from(data[index] & 1);
    }
    let output = session.output();
    assert!(output.len() <= MAX_OUTPUT_BYTES);
    let _ = black_box(output);
});
