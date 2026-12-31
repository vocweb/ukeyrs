//! Chuyển mã văn bản giữa Unicode và các bảng mã tiếng Việt cũ.
//! Unicode と旧ベトナム文字コード間のテキスト変換です。
//!
//! Bảng ánh xạ ký tự chuẩn của TCVN3 (ABC), VNI Windows và VIQR được chép sang
//! `assets/charset-mapping.tsv` (cột: Unicode, VNI, TCVN3, VIQR), đối chiếu theo
//! bảng công bố tại vietunicode.sourceforge.net/charset. Không chép mã nguồn hay
//! bảng dữ liệu của UniKey/X-UniKey/fcitx5-unikey.
use std::sync::LazyLock;

use unicode_normalization::UnicodeNormalization;

type CharsetRow = (&'static str, &'static str, &'static str, &'static str);

static ROWS: LazyLock<Vec<CharsetRow>> = LazyLock::new(|| {
    include_str!("../assets/charset-mapping.tsv")
        .lines()
        .filter_map(|line| {
            let mut columns = line.split('\t');
            Some((
                columns.next()?,
                columns.next()?,
                columns.next()?,
                columns.next()?,
            ))
        })
        .collect()
});

fn rows() -> &'static [CharsetRow] {
    &ROWS
}

fn glyph(row: &CharsetRow, charset: usize) -> &'static str {
    match charset {
        2 => row.2,
        3 => row.1,
        _ => row.3,
    }
}

fn encode_char(ch: char, charset: usize) -> Option<&'static str> {
    rows()
        .iter()
        .find(|row| row.0.starts_with(ch))
        .map(|row| glyph(row, charset))
}

fn decode(input: &str, charset: usize) -> String {
    let mut out = String::with_capacity(input.len());
    let mut offset = 0;
    while offset < input.len() {
        let mut best: Option<(&str, &str)> = None;
        for row in rows() {
            let found = glyph(row, charset);
            if !found.is_empty()
                && input[offset..].starts_with(found)
                && best.is_none_or(|(_, previous)| found.len() > previous.len())
            {
                best = Some((row.0, found));
            }
        }
        if let Some((unicode, found)) = best {
            out.push_str(unicode);
            offset += found.len();
        } else {
            let ch = input[offset..].chars().next().unwrap_or_default();
            out.push(ch);
            offset += ch.len_utf8();
        }
    }
    out
}

fn strip_diacritics(input: &str) -> String {
    input
        .nfd()
        .filter(|ch| !('\u{0300}'..='\u{036F}').contains(ch))
        .map(|ch| match ch {
            '\u{0111}' => 'd',
            '\u{0110}' => 'D',
            other => other,
        })
        .collect::<String>()
        .nfc()
        .collect()
}

/// Kết quả chuyển mã cùng các đoạn đầu ra không biểu diễn được.
/// 変換結果と表現できなかった出力範囲です。
pub struct Conversion {
    /// Văn bản đã chuyển mã.
    /// 変換後のテキスト。
    pub text: String,
    /// Các đoạn byte đầu ra không biểu diễn được.
    /// 表現できなかった出力バイト範囲。
    pub lost: Vec<std::ops::Range<usize>>,
}

/// Chuyển văn bản giữa các mã 0..4 theo thứ tự `CHARSETS`.
/// `CHARSETS` の順（0..4）でテキストを変換します。
pub fn convert(input: &str, from: usize, to: usize, strip: bool, nfc: bool) -> Conversion {
    let decoded = match from {
        2..=4 => decode(input, from),
        _ => input.to_string(),
    };
    let normalized = if nfc {
        decoded.nfc().collect::<String>()
    } else {
        decoded
    };
    if strip {
        return Conversion {
            text: strip_diacritics(&normalized),
            lost: Vec::new(),
        };
    }
    if to == 0 {
        return Conversion {
            text: normalized.nfc().collect(),
            lost: Vec::new(),
        };
    }
    if to == 1 {
        return Conversion {
            text: normalized.nfd().collect(),
            lost: Vec::new(),
        };
    }
    let mut text = String::with_capacity(normalized.len());
    let mut lost = Vec::new();
    for ch in normalized.chars() {
        if let Some(found) = encode_char(ch, to) {
            text.push_str(found);
        } else if ch.is_ascii() || matches!(ch, '\n' | '\r' | '\t') {
            text.push(ch);
        } else {
            let start = text.len();
            text.push('?');
            lost.push(start..text.len());
        }
    }
    Conversion { text, lost }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{LOSSY_RESULT, LOSSY_SOURCE, SAMPLE, SAMPLE_PLAIN, SAMPLE_VIQR};

    #[test]
    fn fixture_lossy_tcvn3_matches_design() {
        let result = convert(LOSSY_SOURCE, 0, 2, false, true);
        assert_eq!(result.text, LOSSY_RESULT);
        assert_eq!(result.lost.len(), 2);
    }

    #[test]
    fn fixture_sample_to_viqr_and_back() {
        let result = convert(SAMPLE, 0, 4, false, true);
        assert_eq!(result.text, SAMPLE_VIQR);
        assert!(result.lost.is_empty());
        assert_eq!(convert(SAMPLE_VIQR, 4, 0, false, true).text, SAMPLE);
    }

    #[test]
    fn strip_removes_vietnamese_marks() {
        assert_eq!(convert(SAMPLE, 0, 4, true, true).text, SAMPLE_PLAIN);
        assert_eq!(convert(SAMPLE_VIQR, 4, 0, true, true).text, SAMPLE_PLAIN);
    }

    #[test]
    fn nfc_target_composes_even_without_pre_normalize() {
        let nfd = convert(SAMPLE, 0, 1, false, true);
        assert_ne!(nfd.text, SAMPLE);
        assert_eq!(convert(&nfd.text, 0, 0, false, false).text, SAMPLE);
    }

    #[test]
    fn legacy_tables_roundtrip_every_vietnamese_character() {
        for charset in 2..=4 {
            for &row in rows() {
                let encoded = convert(row.0, 0, charset, false, true);
                assert_eq!(encoded.text, glyph(&row, charset), "{} in {charset}", row.0);
                let decoded = convert(&encoded.text, charset, 0, false, true);
                assert_eq!(decoded.text, row.0, "{} from {charset}", row.0);
            }
        }
    }
}
