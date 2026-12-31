//! NSEvent 入力をコアイベントとホストコマンドへ分類します。
//! Phân loại đầu vào NSEvent thành sự kiện lõi và lệnh chủ phiên.

use ukeyrs_config::AppConfig;

use crate::shortcut::{ModifierFlags, matches_combo, normalize_event_key};

/// NSEvent の種類です。
/// Loại NSEvent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyEventKind {
    /// keyDown。
    /// keyDown.
    KeyDown,
    /// flagsChanged。
    /// flagsChanged.
    FlagsChanged,
    /// その他（マウスなど）。
    /// Khác (chuột v.v.).
    Other,
}

/// コアへ渡すホストコマンド分類です。
/// Phân loại lệnh chủ phiên gửi tới lõi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum HostCommandKind {
    /// 未分類のコマンド。
    /// Lệnh chưa phân loại.
    Other = 0,
    /// Enter。
    /// Enter.
    Enter = 1,
    /// Tab。
    /// Tab.
    Tab = 2,
    /// 左矢印。
    /// Mũi tên trái.
    ArrowLeft = 3,
    /// 右矢印。
    /// Mũi tên phải.
    ArrowRight = 4,
    /// 上矢印。
    /// Mũi tên lên.
    ArrowUp = 5,
    /// 下矢印。
    /// Mũi tên xuống.
    ArrowDown = 6,
    /// Escape。
    /// Escape.
    Escape = 7,
    /// アプリショートカット。
    /// Phím tắt ứng dụng.
    Shortcut = 8,
}

impl KeyEventKind {
    /// C ABI の整数から変換します。
    /// Chuyển từ số nguyên C ABI.
    #[must_use]
    pub const fn from_code(code: u32) -> Self {
        match code {
            0 => Self::KeyDown,
            1 => Self::FlagsChanged,
            _ => Self::Other,
        }
    }
}

/// ブリッジへ渡される生キーイベントです。
/// Sự kiện phím thô truyền vào cầu nối.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawKeyEvent<'a> {
    /// イベント種別。
    /// Loại sự kiện.
    pub kind: KeyEventKind,
    /// macOS keyCode。
    /// keyCode macOS.
    pub key_code: u16,
    /// 修飾キー。
    /// Phím bổ trợ.
    pub modifiers: ModifierFlags,
    /// 自動連続入力か。
    /// Có phải tự lặp hay không.
    pub is_repeat: bool,
    /// NSEvent characters の UTF-8 文字列。
    /// Chuỗi UTF-8 của NSEvent characters.
    pub characters: &'a str,
    /// charactersIgnoringModifiers の UTF-8 文字列。
    /// Chuỗi UTF-8 của charactersIgnoringModifiers.
    pub key_name: &'a str,
}

/// コアとホストへ振り分けるイベントです。
/// Sự kiện phân luồng tới lõi và chủ phiên.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MappedEvent {
    /// 通常文字。
    /// Ký tự thông thường.
    Char(char),
    /// Backspace。
    /// Backspace.
    Backspace,
    /// ホストコマンド。
    /// Lệnh chủ phiên.
    HostCommand {
        /// コマンド分類。
        /// Phân loại lệnh.
        kind: HostCommandKind,
        /// 明示的なホスト取消か。
        /// Có phải hủy rõ ràng từ chủ phiên hay không.
        host_cancel: bool,
    },
    /// 貼り付け。
    /// Dán.
    Paste,
    /// V/E ショートカット。
    /// Phím tắt V/E.
    ModeToggle {
        /// 変更後のベトナム語モード。
        /// Chế độ tiếng Việt sau khi đổi.
        viet_key: bool,
        /// 自動連続入力か。
        /// Có phải tự lặp hay không.
        auto_repeat: bool,
    },
    /// アプリへそのまま渡します。
    /// Chuyển nguyên trạng cho ứng dụng.
    PassThrough,
}

/// 生イベントをコア処理とホスト処理へ分類します。
/// Phân loại sự kiện thô cho xử lý lõi và chủ phiên.
#[must_use]
pub fn map_event(event: &RawKeyEvent<'_>, config: &AppConfig) -> MappedEvent {
    if event.kind != KeyEventKind::KeyDown {
        return MappedEvent::PassThrough;
    }

    if config.shortcut.enabled
        && matches_combo(
            &config.shortcut.combo,
            event.modifiers,
            event.key_code,
            event.key_name,
        )
    {
        return MappedEvent::ModeToggle {
            viet_key: !config.mode.is_vietnamese(),
            auto_repeat: event.is_repeat,
        };
    }

    if event.modifiers.command {
        let key = normalize_event_key(event.key_code, event.key_name);
        if key.as_deref() == Some("v") {
            return MappedEvent::Paste;
        }
    }

    if event.modifiers.has_command_modifier() {
        return MappedEvent::HostCommand {
            kind: HostCommandKind::Shortcut,
            host_cancel: false,
        };
    }

    match event.key_code {
        51 => return MappedEvent::Backspace,
        36 | 76 => {
            return MappedEvent::HostCommand {
                kind: HostCommandKind::Enter,
                host_cancel: false,
            };
        }
        48 => {
            return MappedEvent::HostCommand {
                kind: HostCommandKind::Tab,
                host_cancel: false,
            };
        }
        53 => {
            return MappedEvent::HostCommand {
                kind: HostCommandKind::Escape,
                host_cancel: false,
            };
        }
        123 => {
            return MappedEvent::HostCommand {
                kind: HostCommandKind::ArrowLeft,
                host_cancel: false,
            };
        }
        124 => {
            return MappedEvent::HostCommand {
                kind: HostCommandKind::ArrowRight,
                host_cancel: false,
            };
        }
        125 => {
            return MappedEvent::HostCommand {
                kind: HostCommandKind::ArrowDown,
                host_cancel: false,
            };
        }
        126 => {
            return MappedEvent::HostCommand {
                kind: HostCommandKind::ArrowUp,
                host_cancel: false,
            };
        }
        117 | 115 | 119 | 116 | 121 | 122 | 120 | 99 | 118 | 96 | 97 | 98 | 100 | 101 | 109
        | 103 | 111 => {
            return MappedEvent::HostCommand {
                kind: HostCommandKind::Other,
                host_cancel: false,
            };
        }
        _ => {}
    }

    let mut scalars = event.characters.chars();
    let Some(first) = scalars.next() else {
        return MappedEvent::PassThrough;
    };
    if scalars.next().is_some() {
        return MappedEvent::PassThrough;
    }
    match first {
        '\r' | '\n' => MappedEvent::HostCommand {
            kind: HostCommandKind::Enter,
            host_cancel: false,
        },
        '\t' => MappedEvent::HostCommand {
            kind: HostCommandKind::Tab,
            host_cancel: false,
        },
        '\u{1b}' => MappedEvent::HostCommand {
            kind: HostCommandKind::Escape,
            host_cancel: false,
        },
        ch => MappedEvent::Char(ch),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ukeyrs_config::KeyCombo;
    use ukeyrs_config::{AppConfig, InputMode};

    fn key_event<'a>(
        key_code: u16,
        characters: &'a str,
        key_name: &'a str,
        modifiers: ModifierFlags,
    ) -> RawKeyEvent<'a> {
        RawKeyEvent {
            kind: KeyEventKind::KeyDown,
            key_code,
            modifiers,
            is_repeat: false,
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
    fn printable_characters_and_backspace_map_to_core_input() {
        let config = AppConfig::default();
        assert_eq!(
            map_event(
                &key_event(9, "v", "v", mods(false, false, false, false)),
                &config
            ),
            MappedEvent::Char('v')
        );
        assert_eq!(
            map_event(
                &key_event(9, "V", "V", mods(false, false, true, false)),
                &config
            ),
            MappedEvent::Char('V')
        );
        assert_eq!(
            map_event(
                &key_event(49, " ", " ", mods(false, false, false, false)),
                &config
            ),
            MappedEvent::Char(' ')
        );
        assert_eq!(
            map_event(
                &key_event(51, "", "", mods(false, false, false, false)),
                &config
            ),
            MappedEvent::Backspace
        );
    }

    #[test]
    fn navigation_and_shortcut_keys_are_host_commands() {
        let config = AppConfig::default();
        assert_eq!(
            map_event(
                &key_event(36, "\r", "\r", mods(false, false, false, false)),
                &config
            ),
            MappedEvent::HostCommand {
                kind: HostCommandKind::Enter,
                host_cancel: false
            }
        );
        assert_eq!(
            map_event(
                &key_event(48, "\t", "\t", mods(false, false, false, false)),
                &config
            ),
            MappedEvent::HostCommand {
                kind: HostCommandKind::Tab,
                host_cancel: false
            }
        );
        assert_eq!(
            map_event(
                &key_event(53, "\u{1b}", "\u{1b}", mods(false, false, false, false)),
                &config
            ),
            MappedEvent::HostCommand {
                kind: HostCommandKind::Escape,
                host_cancel: false
            }
        );
        assert_eq!(
            map_event(
                &key_event(123, "", "", mods(false, false, false, false)),
                &config
            ),
            MappedEvent::HostCommand {
                kind: HostCommandKind::ArrowLeft,
                host_cancel: false
            }
        );
        assert_eq!(
            map_event(
                &key_event(8, "c", "c", mods(true, false, false, false)),
                &config
            ),
            MappedEvent::HostCommand {
                kind: HostCommandKind::Shortcut,
                host_cancel: false
            }
        );
    }

    #[test]
    fn paste_does_not_enter_vietnamese_conversion() {
        let config = AppConfig::default();
        assert_eq!(
            map_event(
                &key_event(9, "v", "v", mods(false, false, false, true)),
                &config
            ),
            MappedEvent::Paste
        );
        assert_eq!(
            map_event(
                &key_event(9, "v", "v", mods(true, false, true, true)),
                &config
            ),
            MappedEvent::Paste
        );
    }

    #[test]
    fn enabled_shortcut_toggles_mode_and_skips_repeat_toggle() {
        let config = AppConfig::default();
        assert_eq!(
            map_event(
                &key_event(9, "v", "v", mods(true, true, false, false)),
                &config
            ),
            MappedEvent::ModeToggle {
                viet_key: false,
                auto_repeat: false
            }
        );
        let mut repeat = key_event(9, "v", "v", mods(true, true, false, false));
        repeat.is_repeat = true;
        assert_eq!(
            map_event(&repeat, &config),
            MappedEvent::ModeToggle {
                viet_key: false,
                auto_repeat: true
            }
        );
        let direct = AppConfig {
            mode: InputMode::Direct,
            ..AppConfig::default()
        };
        assert_eq!(
            map_event(
                &key_event(9, "v", "v", mods(true, true, false, false)),
                &direct
            ),
            MappedEvent::ModeToggle {
                viet_key: true,
                auto_repeat: false
            }
        );
    }

    #[test]
    fn disabled_or_rebound_shortcut_keeps_original_command() {
        let mut config = AppConfig::default();
        config.shortcut.enabled = false;
        assert_eq!(
            map_event(
                &key_event(9, "v", "v", mods(true, true, false, false)),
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
                &key_event(9, "v", "v", mods(true, true, false, false)),
                &config
            ),
            MappedEvent::HostCommand {
                kind: HostCommandKind::Shortcut,
                host_cancel: false
            }
        );
        assert_eq!(
            map_event(
                &key_event(14, "e", "e", mods(true, true, false, false)),
                &config
            ),
            MappedEvent::ModeToggle {
                viet_key: false,
                auto_repeat: false
            }
        );
    }

    #[test]
    fn mouse_flags_dead_key_and_multi_scalar_pass_through() {
        let config = AppConfig::default();
        let mut flags = key_event(55, "", "", mods(false, false, false, false));
        flags.kind = KeyEventKind::FlagsChanged;
        assert_eq!(map_event(&flags, &config), MappedEvent::PassThrough);
        let mut mouse = key_event(0, "", "", mods(false, false, false, false));
        mouse.kind = KeyEventKind::Other;
        assert_eq!(map_event(&mouse, &config), MappedEvent::PassThrough);
        assert_eq!(
            map_event(
                &key_event(0, "", "", mods(false, false, false, false)),
                &config
            ),
            MappedEvent::PassThrough
        );
        assert_eq!(
            map_event(
                &key_event(0, "ab", "ab", mods(false, false, false, false)),
                &config
            ),
            MappedEvent::PassThrough
        );
    }
}
