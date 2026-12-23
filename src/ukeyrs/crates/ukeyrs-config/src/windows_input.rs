use crate::schema::{
    AppConfig, Charset, InputMode, KeyCombo, Modifiers, NAMED_KEYS, ToneStyle, TypingMethod,
};

// 下位 18 ビットだけが入力設定で、上位 14 ビットはトレイが改訂番号に対応付ける。
// Chỉ 18 bit thấp chứa cấu hình gõ, khay ánh xạ 14 bit cao với revision.
const KEY_MASK: u32 = 255;

/// マクロや入力文字列を公開せず、検証済みの入力設定のみを送る。
/// Chỉ truyền cấu hình gõ đã kiểm tra, không gửi macro hoặc nội dung nhập.
pub fn encode(app: &AppConfig) -> Option<u32> {
    app.validate().ok()?;
    if app.charset != Charset::UnicodeNfc
        || !matches!(app.typing_method, TypingMethod::Telex | TypingMethod::Vni)
    {
        return None;
    }
    let mut bits = u32::from(app.mode.is_vietnamese())
        | (u32::from(app.typing_method == TypingMethod::Vni) << 1)
        | (u32::from(app.tone_style == ToneStyle::Modern) << 2)
        | (u32::from(app.flexible_marks) << 3)
        | (u32::from(app.repeat_key_removes_mark) << 4)
        | (u32::from(app.spell_check) << 5)
        | (u32::from(app.auto_restore) << 6);
    let combo = &app.shortcut.combo;
    if app.shortcut.enabled && !combo.reserved_on_windows() {
        let key = combo.key();
        let code = if key.len() == 1 {
            u32::from(key.as_bytes()[0])
        } else if let Some(n) = key.strip_prefix('f') {
            127 + n.parse::<u32>().ok()?
        } else {
            1 + u32::try_from(NAMED_KEYS.iter().position(|name| *name == key)?).ok()?
        };
        let m = combo.modifiers();
        bits |= (code << 7)
            | (u32::from(m.ctrl) << 15)
            | (u32::from(m.alt) << 16)
            | (u32::from(m.shift) << 17);
    }
    Some(bits)
}

/// 他の TSF クライアントが書いた不正な組み合わせを拒否する。
/// Từ chối tổ hợp không hợp lệ do client TSF khác ghi.
pub fn decode(word: u32) -> Option<AppConfig> {
    if word >> 18 == 0 {
        return None;
    }
    let flag = |n: u32| word & (1 << n) != 0;
    let mut app = AppConfig {
        mode: if flag(0) {
            InputMode::Vietnamese
        } else {
            InputMode::Direct
        },
        typing_method: if flag(1) {
            TypingMethod::Vni
        } else {
            TypingMethod::Telex
        },
        tone_style: if flag(2) {
            ToneStyle::Modern
        } else {
            ToneStyle::Classic
        },
        flexible_marks: flag(3),
        repeat_key_removes_mark: flag(4),
        spell_check: flag(5),
        auto_restore: flag(6),
        ..AppConfig::default()
    };
    let code = ((word >> 7) & KEY_MASK) as u8;
    app.shortcut.enabled = code != 0;
    if code != 0 {
        let key = match code {
            b'a'..=b'z' | b'0'..=b'9' => char::from(code).to_string(),
            128..=139 => format!("f{}", code - 127),
            _ => NAMED_KEYS.get(usize::from(code - 1))?.to_string(),
        };
        let modifiers = Modifiers {
            ctrl: flag(15),
            alt: flag(16),
            shift: flag(17),
            meta: false,
        };
        app.shortcut.combo = KeyCombo::new(modifiers, &key).ok()?;
    }
    (encode(&app)? == word & ((1 << 18) - 1)).then_some(app)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_forged_editing_commands_and_unknown_keys() {
        assert!(decode(0).is_none());
        for code in [b'v', b'x', 255] {
            assert!(decode((1 << 18) | (1 << 15) | (u32::from(code) << 7)).is_none());
        }
    }

    #[test]
    fn preserves_input_options_but_not_private_preferences() {
        let mut app = AppConfig {
            mode: InputMode::Direct,
            typing_method: TypingMethod::Vni,
            tone_style: ToneStyle::Classic,
            flexible_marks: false,
            auto_restore: true,
            ..AppConfig::default()
        };
        for key in ["ctrl+alt+v", "ctrl+shift+f12", "alt+period", "ctrl+9"] {
            app.shortcut.combo = KeyCombo::parse(key).unwrap();
            let bits = encode(&app).unwrap();
            assert_eq!(decode(bits | (1 << 18)), Some(app.clone()));
            app.onboarding_completed = true;
            assert_eq!(encode(&app), Some(bits));
            app.onboarding_completed = false;
        }
        app.shortcut.enabled = false;
        assert!(
            !decode(encode(&app).unwrap() | (1 << 18))
                .unwrap()
                .shortcut
                .enabled
        );
    }
}
