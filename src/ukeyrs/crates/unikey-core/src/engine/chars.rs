//! 割り当てなしで NFC 合成済み文字を構成します。
//! Dựng ký tự NFC dựng sẵn không cấp phát.

use crate::types::{Shape, Tone};

/// 基本文字・字形・声調からベトナム語の大文字または小文字を 1 文字構成します。
/// Dựng một ký tự tiếng Việt hoa hoặc thường từ chữ gốc, dấu hình và dấu thanh.
#[must_use]
pub(crate) const fn compose(base: u8, shape: Shape, tone: Option<Tone>, upper: bool) -> char {
    let index = match tone {
        None => 0,
        Some(value) => value.index(),
    };
    let base = base.to_ascii_lowercase();
    // 字形記号のない子音はそのまま表示し、đ だけ専用表項目が必要です。
    // Phụ âm không có dấu hình hiển thị chính nó; chỉ đ cần bảng riêng.
    if matches!(shape, Shape::None) && !matches!(base, b'a' | b'e' | b'i' | b'o' | b'u' | b'y') {
        return if upper {
            base.to_ascii_uppercase() as char
        } else {
            base as char
        };
    }
    let table: [char; 6] = if upper {
        match (base, shape) {
            (b'a', Shape::None) => ['A', 'Á', 'À', 'Ả', 'Ã', 'Ạ'],
            (b'a', Shape::Breve) => ['Ă', 'Ắ', 'Ằ', 'Ẳ', 'Ẵ', 'Ặ'],
            (b'a', Shape::Circ) => ['Â', 'Ấ', 'Ầ', 'Ẩ', 'Ẫ', 'Ậ'],
            (b'e', Shape::None) => ['E', 'É', 'È', 'Ẻ', 'Ẽ', 'Ẹ'],
            (b'e', Shape::Circ) => ['Ê', 'Ế', 'Ề', 'Ể', 'Ễ', 'Ệ'],
            (b'i', Shape::None) => ['I', 'Í', 'Ì', 'Ỉ', 'Ĩ', 'Ị'],
            (b'o', Shape::None) => ['O', 'Ó', 'Ò', 'Ỏ', 'Õ', 'Ọ'],
            (b'o', Shape::Circ) => ['Ô', 'Ố', 'Ồ', 'Ổ', 'Ỗ', 'Ộ'],
            (b'o', Shape::Horn) => ['Ơ', 'Ớ', 'Ờ', 'Ở', 'Ỡ', 'Ợ'],
            (b'u', Shape::None) => ['U', 'Ú', 'Ù', 'Ủ', 'Ũ', 'Ụ'],
            (b'u', Shape::Horn) => ['Ư', 'Ứ', 'Ừ', 'Ử', 'Ữ', 'Ự'],
            (b'y', Shape::None) => ['Y', 'Ý', 'Ỳ', 'Ỷ', 'Ỹ', 'Ỵ'],
            (b'd', Shape::Stroke) => ['Đ', 'Đ', 'Đ', 'Đ', 'Đ', 'Đ'],
            _ => ['A', 'A', 'A', 'A', 'A', 'A'],
        }
    } else {
        match (base, shape) {
            (b'a', Shape::None) => ['a', 'á', 'à', 'ả', 'ã', 'ạ'],
            (b'a', Shape::Breve) => ['ă', 'ắ', 'ằ', 'ẳ', 'ẵ', 'ặ'],
            (b'a', Shape::Circ) => ['â', 'ấ', 'ầ', 'ẩ', 'ẫ', 'ậ'],
            (b'e', Shape::None) => ['e', 'é', 'è', 'ẻ', 'ẽ', 'ẹ'],
            (b'e', Shape::Circ) => ['ê', 'ế', 'ề', 'ể', 'ễ', 'ệ'],
            (b'i', Shape::None) => ['i', 'í', 'ì', 'ỉ', 'ĩ', 'ị'],
            (b'o', Shape::None) => ['o', 'ó', 'ò', 'ỏ', 'õ', 'ọ'],
            (b'o', Shape::Circ) => ['ô', 'ố', 'ồ', 'ổ', 'ỗ', 'ộ'],
            (b'o', Shape::Horn) => ['ơ', 'ớ', 'ờ', 'ở', 'ỡ', 'ợ'],
            (b'u', Shape::None) => ['u', 'ú', 'ù', 'ủ', 'ũ', 'ụ'],
            (b'u', Shape::Horn) => ['ư', 'ứ', 'ừ', 'ử', 'ữ', 'ự'],
            (b'y', Shape::None) => ['y', 'ý', 'ỳ', 'ỷ', 'ỹ', 'ỵ'],
            (b'd', Shape::Stroke) => ['đ', 'đ', 'đ', 'đ', 'đ', 'đ'],
            _ => ['a', 'a', 'a', 'a', 'a', 'a'],
        }
    };
    table[index]
}

/// 母音署名に使う字形表示記号です。
/// Ký hiệu hiển thị dấu hình dùng cho chữ ký nguyên âm.
#[must_use]
pub(crate) fn vowel_symbol(base: u8, shape: Shape) -> Option<u8> {
    let sym = match (base, shape) {
        (b'a', Shape::None) => 1,
        (b'a', Shape::Breve) => 2,
        (b'a', Shape::Circ) => 3,
        (b'e', Shape::None) => 4,
        (b'e', Shape::Circ) => 5,
        (b'i', Shape::None) => 6,
        (b'o', Shape::None) => 7,
        (b'o', Shape::Circ) => 8,
        (b'o', Shape::Horn) => 9,
        (b'u', Shape::None) => 10,
        (b'u', Shape::Horn) => 11,
        (b'y', Shape::None) => 12,
        _ => return None,
    };
    Some(sym)
}

/// 有効表で使う小さな整数へ母音記号を詰めます。
/// Đóng gói ký hiệu nguyên âm thành số nhỏ dùng cho bảng hợp lệ.
#[must_use]
pub(crate) const fn pack_vowels(codes: &[u8]) -> u32 {
    let mut packed = 0_u32;
    let mut i = 0;
    while i < codes.len() && i < 4 {
        packed |= (codes[i] as u32) << (4 * i);
        i += 1;
    }
    packed
}

/// 文字を UTF-8 として固定バッファへ書き、書いたバイト数を返します。
/// Ghi một ký tự dạng UTF-8 vào bộ đệm cố định và trả số byte đã ghi.
pub(crate) fn encode_utf8(ch: char, buf: &mut [u8], offset: usize) -> usize {
    let mut tmp = [0_u8; 4];
    let encoded = ch.encode_utf8(&mut tmp);
    let bytes = encoded.as_bytes();
    let end = offset.saturating_add(bytes.len());
    if end > buf.len() {
        return 0;
    }
    buf[offset..end].copy_from_slice(bytes);
    bytes.len()
}
