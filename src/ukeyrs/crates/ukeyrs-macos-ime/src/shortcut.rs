//! NSEvent の修飾キーとキー名を V/E ショートカット設定と照合します。
//! Đối chiếu phím bổ trợ và tên phím của NSEvent với cấu hình phím tắt V/E.

use ukeyrs_config::KeyCombo;

/// macOS の修飾キー状態です。
/// Trạng thái phím bổ trợ trên macOS.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ModifierFlags {
    /// Control（⌃）。
    /// Control (⌃).
    pub control: bool,
    /// Option/Alt（⌥）。
    /// Option/Alt (⌥).
    pub option: bool,
    /// Shift（⇧）。
    /// Shift (⇧).
    pub shift: bool,
    /// Command（⌘）。
    /// Command (⌘).
    pub command: bool,
    /// Function（fn）。
    /// Function (fn).
    pub function: bool,
    /// Caps Lock。
    /// Caps Lock.
    pub caps_lock: bool,
}

impl ModifierFlags {
    /// C ABI のビット表現から変換します。
    /// Chuyển từ biểu diễn bit C ABI.
    #[must_use]
    pub const fn from_bits(bits: u32) -> Self {
        Self {
            control: bits & (1 << 0) != 0,
            option: bits & (1 << 1) != 0,
            shift: bits & (1 << 2) != 0,
            command: bits & (1 << 3) != 0,
            function: bits & (1 << 4) != 0,
            caps_lock: bits & (1 << 5) != 0,
        }
    }

    /// アプリコマンドとして扱う修飾キーがあるか返します。
    /// Trả về có phím bổ trợ mang tính lệnh ứng dụng hay không.
    #[must_use]
    pub const fn has_command_modifier(self) -> bool {
        self.control || self.option || self.command
    }
}

/// keyCode から矢印・編集キー・修飾なしで名称が決まるキーを解決します。
/// Giải tên phím điều hướng/chỉnh sửa/cố định từ keyCode.
fn named_key_code(key_code: u16) -> Option<&'static str> {
    Some(match key_code {
        36 | 76 => "enter",
        48 => "tab",
        49 => "space",
        51 => "backspace",
        53 => "escape",
        117 => "delete",
        115 => "home",
        119 => "end",
        116 => "pageup",
        121 => "pagedown",
        123 => "left",
        124 => "right",
        125 => "down",
        126 => "up",
        27 => "minus",
        24 => "equal",
        43 => "comma",
        47 => "period",
        44 => "slash",
        41 => "semicolon",
        39 => "quote",
        33 => "bracketleft",
        30 => "bracketright",
        42 => "backslash",
        50 => "backquote",
        122 => "f1",
        120 => "f2",
        99 => "f3",
        118 => "f4",
        96 => "f5",
        97 => "f6",
        98 => "f7",
        100 => "f8",
        101 => "f9",
        109 => "f10",
        103 => "f11",
        111 => "f12",
        _ => return None,
    })
}

/// ANSI 配列の keyCode から英数字キー名を解決します（文字が得られない場合の予備）。
/// Giải tên phím chữ số từ keyCode ANSI (dự phòng khi không lấy được ký tự).
fn ansi_key_code(key_code: u16) -> Option<&'static str> {
    Some(match key_code {
        0 => "a",
        11 => "b",
        8 => "c",
        2 => "d",
        14 => "e",
        3 => "f",
        5 => "g",
        4 => "h",
        34 => "i",
        38 => "j",
        40 => "k",
        37 => "l",
        46 => "m",
        45 => "n",
        31 => "o",
        35 => "p",
        12 => "q",
        15 => "r",
        1 => "s",
        17 => "t",
        32 => "u",
        9 => "v",
        13 => "w",
        7 => "x",
        16 => "y",
        6 => "z",
        29 => "0",
        18 => "1",
        19 => "2",
        20 => "3",
        21 => "4",
        23 => "5",
        22 => "6",
        26 => "7",
        28 => "8",
        25 => "9",
        _ => return None,
    })
}

/// イベントのキー名を設定スキーマの正規名へ解決します。
/// Giải tên phím của sự kiện thành tên chuẩn của lược đồ cấu hình.
#[must_use]
pub fn normalize_event_key(key_code: u16, key_name: &str) -> Option<String> {
    if let Some(named) = named_key_code(key_code) {
        return Some(named.to_string());
    }
    let trimmed = key_name.trim_matches(|ch: char| ch.is_control());
    let lower = trimmed.to_ascii_lowercase();
    if lower.chars().count() == 1 && lower.as_bytes()[0].is_ascii_alphanumeric() {
        return Some(lower);
    }
    if lower == " " {
        return Some("space".to_string());
    }
    ansi_key_code(key_code).map(str::to_string)
}

/// イベントが V/E ショートカットと一致するか返します。
/// Trả về sự kiện có khớp phím tắt V/E hay không.
#[must_use]
pub fn matches_combo(
    combo: &KeyCombo,
    modifiers: ModifierFlags,
    key_code: u16,
    key_name: &str,
) -> bool {
    let expected = combo.modifiers();
    if expected.ctrl != modifiers.control
        || expected.alt != modifiers.option
        || expected.shift != modifiers.shift
        || expected.meta != modifiers.command
    {
        return false;
    }
    normalize_event_key(key_code, key_name).is_some_and(|key| key == combo.key())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn modifiers(ctrl: bool, alt: bool, shift: bool, command: bool) -> ModifierFlags {
        ModifierFlags {
            control: ctrl,
            option: alt,
            shift,
            command,
            function: false,
            caps_lock: false,
        }
    }

    #[test]
    fn default_combo_matches_ctrl_alt_v_and_ignores_caps_lock() {
        let combo = KeyCombo::parse("ctrl+alt+v").unwrap();
        assert!(matches_combo(
            &combo,
            modifiers(true, true, false, false),
            9,
            "V"
        ));
        let mut caps = modifiers(true, true, false, false);
        caps.caps_lock = true;
        assert!(matches_combo(&combo, caps, 9, "V"));
    }

    #[test]
    fn extra_or_missing_modifier_and_other_key_do_not_match() {
        let combo = KeyCombo::parse("ctrl+alt+v").unwrap();
        assert!(!matches_combo(
            &combo,
            modifiers(true, false, false, false),
            9,
            "v"
        ));
        assert!(!matches_combo(
            &combo,
            modifiers(true, true, true, false),
            9,
            "v"
        ));
        assert!(!matches_combo(
            &combo,
            modifiers(true, true, false, false),
            14,
            "e"
        ));
    }

    #[test]
    fn changed_combo_only_matches_new_combination() {
        let combo = KeyCombo::parse("ctrl+alt+e").unwrap();
        assert!(matches_combo(
            &combo,
            modifiers(true, true, false, false),
            14,
            "e"
        ));
        assert!(!matches_combo(
            &combo,
            modifiers(true, true, false, false),
            9,
            "v"
        ));
    }

    #[test]
    fn named_keys_resolve_from_key_code() {
        assert_eq!(normalize_event_key(53, ""), Some("escape".to_string()));
        assert_eq!(normalize_event_key(123, ""), Some("left".to_string()));
        assert_eq!(normalize_event_key(49, " "), Some("space".to_string()));
        assert_eq!(normalize_event_key(122, ""), Some("f1".to_string()));
    }
}
