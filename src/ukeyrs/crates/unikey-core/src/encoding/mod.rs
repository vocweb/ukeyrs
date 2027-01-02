//! 出力文字集合への符号化と復号です。
//! Mã hóa và giải mã theo bảng mã đầu ra.

mod table;

use std::collections::HashMap;
use std::sync::LazyLock;

use table::{ROWS, Row};

use crate::engine::chars::encode_utf8;
use crate::types::Charset;

const fn glyph(row: &Row, charset: Charset) -> Option<&'static str> {
    match charset {
        Charset::Utf8Nfc | Charset::Utf8Nfd => None,
        Charset::Tcvn3Abc => Some(row.tcvn3),
        Charset::VniWindows => Some(row.vni),
        Charset::Viqr => Some(row.viqr),
    }
}

/// NFC の 1 文字を出力文字集合の文字列へ展開します。表現できない文字は元のまま渡し、`false` を返します。
/// Chuyển một ký tự NFC sang dãy ký tự của bảng mã đích. Ký tự không biểu diễn được giữ nguyên và trả về `false`.
pub(crate) fn encode_char(ch: char, charset: Charset, mut emit: impl FnMut(char)) -> bool {
    match charset {
        Charset::Utf8Nfc => emit(ch),
        Charset::Utf8Nfd => unicode_normalization::char::decompose_canonical(ch, emit),
        _ if ch.is_ascii() => emit(ch),
        _ => {
            let found = ROWS
                .binary_search_by_key(&ch, |row| row.unicode)
                .ok()
                .and_then(|index| glyph(&ROWS[index], charset));
            let Some(text) = found else {
                emit(ch);
                return false;
            };
            text.chars().for_each(emit);
        }
    }
    true
}

/// 固定バッファへ文字列全体を符号化します。入り切らない場合は途中で切らず `None` を返します。
/// Mã hóa trọn chuỗi vào bộ đệm cố định. Nếu không đủ chỗ thì trả `None` thay vì cắt giữa chừng.
pub(crate) fn encode_into(text: &str, charset: Charset, buf: &mut [u8]) -> Option<usize> {
    let mut offset = 0;
    let mut fits = true;
    for ch in text.chars() {
        encode_char(ch, charset, |unit| {
            let written = encode_utf8(unit, buf, offset);
            fits &= written != 0;
            offset += written;
        });
    }
    fits.then_some(offset)
}

/// 旧文字コードの 1 文字は最大 3 スカラーです（VIQR の `a^'`）。
/// Một ký tự trong bảng mã cũ dài tối đa 3 điểm mã (`a^'` của VIQR).
const MAX_GLYPH_CHARS: usize = 3;

type DecodeMap = HashMap<&'static str, char>;

fn decode_map(charset: Charset) -> Option<&'static DecodeMap> {
    fn build(charset: Charset) -> DecodeMap {
        ROWS.iter()
            .filter_map(|row| Some((glyph(row, charset)?, row.unicode)))
            .collect()
    }
    static TCVN3: LazyLock<DecodeMap> = LazyLock::new(|| build(Charset::Tcvn3Abc));
    static VNI: LazyLock<DecodeMap> = LazyLock::new(|| build(Charset::VniWindows));
    static VIQR: LazyLock<DecodeMap> = LazyLock::new(|| build(Charset::Viqr));
    match charset {
        Charset::Utf8Nfc | Charset::Utf8Nfd => None,
        Charset::Tcvn3Abc => Some(&TCVN3),
        Charset::VniWindows => Some(&VNI),
        Charset::Viqr => Some(&VIQR),
    }
}

/// 旧文字コードの文字列を最長一致で Unicode へ戻します。
/// Giải mã chuỗi bảng mã cũ về Unicode theo quy tắc khớp dài nhất.
pub(crate) fn decode(input: &str, charset: Charset) -> String {
    let Some(map) = decode_map(charset) else {
        return input.to_owned();
    };
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(first) = rest.chars().next() {
        if charset == Charset::Viqr && first == '\\' {
            let escaped = rest[1..].chars().next();
            // `\\d` は `d` の直後だけ意味を持つため、パスなどの `\\d` は残します。
            // `\\d` chỉ có nghĩa ngay sau `d`, nên giữ nguyên `\\d` trong đường dẫn.
            if let Some(ch) = escaped.filter(|ch| match ch {
                'd' | 'D' => out.ends_with(['d', 'D']),
                _ => "\\'`?~.^(+*".contains(*ch),
            }) {
                out.push(ch);
                rest = &rest[2..];
                continue;
            }
        }
        let mut matched = (first, first.len_utf8());
        for (index, ch) in rest.char_indices().take(MAX_GLYPH_CHARS) {
            let end = index + ch.len_utf8();
            if let Some(unicode) = map.get(&rest[..end]) {
                matched = (*unicode, end);
            }
        }
        out.push(matched.0);
        rest = &rest[matched.1..];
    }
    out
}

/// 直前の出力 `glyph` に続けて書くと記号として読まれる文字か、VIQR の前置記号かどうか。
/// Ký tự có bị đọc thành dấu khi viết ngay sau `glyph`, hoặc có phải ký tự thoát của VIQR hay không.
pub(crate) fn needs_viqr_escape(glyph: &str, ch: char) -> bool {
    if ch == '\\' {
        return true;
    }
    let mut buf = [0_u8; 8];
    let Some(len) = encode_into(glyph, Charset::Utf8Nfc, &mut buf) else {
        return false;
    };
    let end = len + encode_utf8(ch, &mut buf, len);
    core::str::from_utf8(&buf[..end])
        .ok()
        .filter(|joined| joined.len() > glyph.len())
        .is_some_and(|joined| decode_map(Charset::Viqr).is_some_and(|map| map.contains_key(joined)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_sorted_and_glyphs_are_unambiguous() {
        assert!(
            ROWS.windows(2)
                .all(|pair| pair[0].unicode < pair[1].unicode)
        );
        for charset in [Charset::Tcvn3Abc, Charset::VniWindows, Charset::Viqr] {
            assert_eq!(decode_map(charset).map(HashMap::len), Some(ROWS.len()));
            for row in &ROWS {
                let text = glyph(row, charset).unwrap_or_default();
                assert!((1..=MAX_GLYPH_CHARS).contains(&text.chars().count()));
                let mut buf = [0_u8; 16];
                let len = encode_into(&row.unicode.to_string(), charset, &mut buf);
                assert_eq!(len.map(|len| &buf[..len]), Some(text.as_bytes()));
                assert_eq!(decode(text, charset), row.unicode.to_string());
            }
        }
    }
}
