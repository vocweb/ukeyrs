//! 利用者が明示的に実行する文字コード変換です。入力は保存しません。
//! Chuyển mã văn bản do người dùng chủ động gọi; không lưu lại văn bản.

use std::ops::Range;

use unicode_normalization::UnicodeNormalization as _;

use crate::encoding::{decode, encode_char, needs_viqr_escape};
use crate::types::Charset;

/// 変換オプションです。
/// Tùy chọn chuyển mã.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConvertOptions {
    /// 声調と字形記号を取り除きます。
    /// Bỏ dấu thanh và dấu hình.
    pub strip_marks: bool,
    /// 変換前に NFC へ正規化します。
    /// Chuẩn hóa NFC trước khi chuyển.
    pub normalize_nfc: bool,
}

/// 変換結果と、表現できなかった文字の位置です。
/// Kết quả chuyển mã và vị trí ký tự không biểu diễn được.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conversion {
    /// 変換後のテキスト。表現できない文字は `?` です。
    /// Văn bản sau khi chuyển; ký tự không biểu diễn được thành `?`.
    pub text: String,
    /// `text` 内の `?` のバイト範囲。
    /// Các khoảng byte của dấu `?` thay thế trong `text`.
    pub lost: Vec<Range<usize>>,
}

fn strip_marks(input: &str) -> String {
    input
        .nfd()
        .filter(|ch| !('\u{0300}'..='\u{036F}').contains(ch))
        .map(|ch| match ch {
            'đ' => 'd',
            'Đ' => 'D',
            other => other,
        })
        .nfc()
        .collect()
}

/// テキストを文字集合間で変換します。
/// Chuyển văn bản giữa các bảng mã.
#[must_use]
pub fn convert(input: &str, from: Charset, to: Charset, options: ConvertOptions) -> Conversion {
    let mut source = decode(input, from);
    if options.strip_marks {
        source = strip_marks(&source);
    } else if options.normalize_nfc || from == Charset::Utf8Nfd {
        source = source.nfc().collect();
    }
    match to {
        Charset::Utf8Nfc => {
            return Conversion {
                text: source.nfc().collect(),
                lost: Vec::new(),
            };
        }
        Charset::Utf8Nfd => {
            return Conversion {
                text: source.nfd().collect(),
                lost: Vec::new(),
            };
        }
        Charset::Tcvn3Abc | Charset::VniWindows | Charset::Viqr => {}
    }
    let mut text = String::with_capacity(source.len());
    let mut lost = Vec::new();
    let mut glyph = 0;
    let mut escaped = false;
    for ch in source.chars() {
        // VIQR では `d` の直後の `đ` を書き分けられないため、損失として報告します。
        // VIQR không phân biệt được `đ` đứng ngay sau `d` nên báo là mất mát.
        let unwritable = to == Charset::Viqr
            && !escaped
            && matches!((&text[glyph..], ch), ("d", 'đ') | ("D", 'Đ'));
        let lossy = unwritable || !encode_char(ch, to, |_| ());
        // 記号を外した結果は普通の文章なので、読み戻し用の `\\` を入れません。
        // Văn bản đã bỏ dấu là chữ thường nên không thêm `\\` dùng để đọc ngược lại.
        escaped = to == Charset::Viqr
            && !options.strip_marks
            && (lossy || ch.is_ascii())
            && needs_viqr_escape(&text[glyph..], if lossy { '?' } else { ch });
        if escaped {
            text.push('\\');
        }
        let start = text.len();
        glyph = start;
        if lossy {
            text.push('?');
            lost.push(start..text.len());
        } else {
            encode_char(ch, to, |unit| text.push(unit));
        }
    }
    Conversion { text, lost }
}
