//! ベトナム語音節構造の解析器と音韻規則の有効判定です。
//! Bộ phân tích cấu trúc âm tiết tiếng Việt và quy tắc hợp lệ ngữ âm.

use crate::engine::chars::{pack_vowels, vowel_symbol};
use crate::history::Slot;
use crate::types::Shape;

/// 有効スロット配列内の解析済み音節位置です。
/// Vị trí các phần âm tiết trong mảng ô đang dùng.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ParseInfo {
    /// 母音核が始まるスロット位置です。
    /// Chỉ số ô nơi phần vần bắt đầu.
    pub onset_len: usize,
    /// 末尾子音が始まるスロット位置（母音核の終端）です。
    /// Chỉ số ô nơi phụ âm cuối bắt đầu (cũng là cuối vần).
    pub coda_start: usize,
    /// 末尾子音コード：0 空、1 c、2 ch、3 m、4 n、5 ng、6 nh、7 p、8 t。
    /// Mã phụ âm cuối: 0 rỗng, 1 c, 2 ch, 3 m, 4 n, 5 ng, 6 nh, 7 p, 8 t.
    pub coda: u8,
    /// 声調記号を受けるスロット位置です。
    /// Chỉ số ô nhận dấu thanh.
    pub target: usize,
}

/// 有効なベトナム語頭子音を ASCII バイトで表し、`0x80` は `đ` です。
/// Phụ âm đầu hợp lệ của tiếng Việt mã hóa thành byte ASCII; `0x80` đại diện cho `đ`.
const ONSETS: &[&[u8]] = &[
    b"", b"b", b"c", b"ch", b"d", b"\x80", b"g", b"gh", b"gi", b"h", b"k", b"kh", b"l", b"m", b"n",
    b"ng", b"ngh", b"nh", b"p", b"ph", b"qu", b"r", b"s", b"t", b"th", b"tr", b"v", b"x",
];

/// 詰め込んだ母音核の有効表：`(母音記号, 許可末尾子音ビットマスク)`。
/// Bảng hợp lệ vần đã đóng gói: `(ký hiệu nguyên âm, mặt nạ phụ âm cuối cho phép)`.
const NUCLEI: &[(u32, u16)] = &[
    (0x0001, 0x1FF),
    (0x0061, 0x1FF),
    (0x0071, 0x1FF),
    (0x00A1, 0x1FF),
    (0x00C1, 0x1FF),
    (0x0004, 0x1FF),
    (0x0074, 0x1FF),
    (0x00A4, 0x1FF),
    (0x0006, 0x1DF),
    (0x0016, 0x01),
    (0x0046, 0x1BB),
    (0x00A6, 0x1FF),
    (0x0056, 0x1BB),
    (0x0A56, 0x01),
    (0x0007, 0x1BB),
    (0x0017, 0x1FF),
    (0x0617, 0x01),
    (0x0C17, 0x01),
    (0x0047, 0x1FF),
    (0x0067, 0x1FF),
    (0x0027, 0x1FF),
    (0x000A, 0x1BB),
    (0x001A, 0x01),
    (0x0C1A, 0x01),
    (0x004A, 0x01),
    (0x006A, 0x1FF),
    (0x007A, 0x1BB),
    (0x067A, 0x01),
    (0x00CA, 0x1FF),
    (0x01CA, 0x01),
    (0x04CA, 0x01),
    (0x0ACA, 0x01),
    (0x003A, 0x1FF),
    (0x008A, 0x1BB),
    (0x068A, 0x01),
    (0x009A, 0x1FF),
    (0x000C, 0x01),
    (0x0A4C, 0x01),
    (0x0A5C, 0x01),
    (0x0003, 0x1BB),
    (0x00A3, 0x1FF),
    (0x00C3, 0x1FF),
    (0x0005, 0x1DD),
    (0x0008, 0x1BB),
    (0x0002, 0x1BB),
    (0x0009, 0x199),
    (0x000B, 0x13B),
    (0x001B, 0x01),
    (0x00AB, 0x1FF),
    (0x009B, 0x1BB),
    (0x0068, 0x001),
    (0x0069, 0x001),
    (0x006B, 0x001),
    (0x00A5, 0x001),
    (0x005A, 0x005),
    (0x005C, 0x139),
    (0x05CA, 0x111),
    (0x069B, 0x001),
    (0x0A9B, 0x001),
    (0x0C3A, 0x001),
    (0x0717, 0x001),
    (0x0747, 0x001),
];

/// 基本 ASCII 文字が母音かどうか。
/// Cho biết chữ cái ASCII cơ sở có phải nguyên âm không.
#[must_use]
pub(crate) const fn is_vowel(base: u8) -> bool {
    matches!(base, b'a' | b'e' | b'i' | b'o' | b'u' | b'y')
}

/// 詰め込み母音核記号の許可末尾子音マスクを引きます。
/// Tra mặt nạ phụ âm cuối cho phép theo ký hiệu vần đã đóng gói.
fn nucleus_mask(packed: u32) -> Option<u16> {
    NUCLEI
        .iter()
        .find(|(key, _)| *key == packed)
        .map(|(_, mask)| *mask)
}

/// 末尾子音バイトを簡潔な末尾子音コードへ対応付けます。
/// Ánh xạ byte phụ âm cuối sang mã phụ âm cuối gọn.
fn coda_code(bytes: &[u8]) -> Option<u8> {
    match bytes {
        b"" => Some(0),
        b"c" => Some(1),
        b"ch" => Some(2),
        b"m" => Some(3),
        b"n" => Some(4),
        b"ng" => Some(5),
        b"nh" => Some(6),
        b"p" => Some(7),
        b"t" => Some(8),
        _ => None,
    }
}

/// バイト列が既知の頭子音かどうか確認します。
/// Kiểm tra một chuỗi byte có phải phụ âm đầu đã biết không.
fn is_onset(bytes: &[u8]) -> bool {
    ONSETS.contains(&bytes)
}

/// 母音のない頭子音だけの単語かどうか。`đ` のような略記を復元対象から外すために使います。
/// Từ chỉ gồm phụ âm đầu hay không, dùng để không khôi phục nhầm cách viết như `đ`.
#[must_use]
pub(crate) fn is_bare_onset(slots: &[Slot]) -> bool {
    let mut onset = [0_u8; 3];
    let Some(onset) = onset.get_mut(..slots.len()) else {
        return false;
    };
    for (byte, slot) in onset.iter_mut().zip(slots) {
        *byte = match slot.shape {
            Shape::None => slot.base,
            Shape::Stroke => 0x80,
            _ => return false,
        };
    }
    is_onset(onset)
}

/// 構造が有効なら有効スロットを 1 つのベトナム語音節として解析します。
/// Phân tích các ô đang dùng thành một âm tiết tiếng Việt nếu cấu trúc hợp lệ.
#[must_use]
pub(crate) fn parse(slots: &[Slot], modern: bool) -> Option<ParseInfo> {
    let n = slots.len();
    if n == 0 {
        return None;
    }
    for slot in slots {
        if !slot.is_letter() {
            return None;
        }
    }
    let max_onset = n.min(3);
    // `gi`/`qu` が `g` より優先されるよう最長の頭子音から試します。
    // Thử phụ âm đầu dài nhất trước để `gi`/`qu` thắng `g` không mơ hồ.
    for onset_len in (0..=max_onset).rev() {
        let mut onset_buf = [0_u8; 3];
        let mut onset_ok = true;
        for (index, slot) in slots[..onset_len].iter().enumerate() {
            if slot.shape == Shape::Stroke {
                if slot.base == b'd' {
                    onset_buf[index] = 0x80;
                } else {
                    onset_ok = false;
                    break;
                }
            } else if slot.shape != Shape::None {
                onset_ok = false;
                break;
            } else {
                onset_buf[index] = slot.base;
            }
        }
        if !onset_ok {
            continue;
        }
        let onset = &onset_buf[..onset_len];
        if onset == b"q" {
            // q の後のホーン付き u は ưa などの母音核を形成できます（quưa）。
            // Một u có móc sau q có thể tạo vần như ưa (quưa).
            let horned_u =
                onset_len == 1 && n > 1 && slots[1].base == b'u' && slots[1].shape == Shape::Horn;
            if !horned_u {
                continue;
            }
        } else if !is_onset(onset) {
            continue;
        }
        if onset_len >= n {
            continue;
        }
        let mut nucleus_end = onset_len;
        while nucleus_end < n {
            let slot = slots[nucleus_end];
            if slot.literal.is_some() || !is_vowel(slot.base) {
                break;
            }
            nucleus_end += 1;
        }
        if nucleus_end == onset_len {
            continue;
        }
        let mut coda_bytes = [0_u8; 2];
        let mut coda_len = 0_usize;
        let mut coda_ok = true;
        for slot in &slots[nucleus_end..] {
            if slot.literal.is_some()
                || slot.shape != Shape::None
                || is_vowel(slot.base)
                || coda_len >= coda_bytes.len()
            {
                coda_ok = false;
                break;
            }
            coda_bytes[coda_len] = slot.base;
            coda_len += 1;
        }
        if !coda_ok {
            continue;
        }
        let Some(coda) = coda_code(&coda_bytes[..coda_len]) else {
            continue;
        };
        let first_nucleus = slots[onset_len];
        if onset == b"gi" && first_nucleus.base == b'i' {
            continue;
        }
        if onset == b"qu" && first_nucleus.base == b'u' && first_nucleus.shape == Shape::None {
            continue;
        }
        if onset == b"k" && !matches!(first_nucleus.base, b'e' | b'i' | b'y') {
            continue;
        }
        let mut symbols = [0_u8; 4];
        let mut symbol_len = 0_usize;
        let mut symbols_ok = true;
        for slot in &slots[onset_len..nucleus_end] {
            if symbol_len >= symbols.len() {
                symbols_ok = false;
                break;
            }
            let Some(symbol) = vowel_symbol(slot.base, slot.shape) else {
                symbols_ok = false;
                break;
            };
            symbols[symbol_len] = symbol;
            symbol_len += 1;
        }
        if !symbols_ok {
            continue;
        }
        let packed = pack_vowels(&symbols[..symbol_len]);
        let Some(mask) = nucleus_mask(packed) else {
            continue;
        };
        if (mask & (1_u16 << coda)) == 0 {
            continue;
        }
        let nucleus_len = nucleus_end - onset_len;
        let marked = slots[onset_len..nucleus_end]
            .iter()
            .enumerate()
            .filter(|(_, slot)| matches!(slot.shape, Shape::Circ | Shape::Breve | Shape::Horn))
            .map(|(index, _)| onset_len + index)
            .next_back();
        let target = if let Some(index) = marked {
            index
        } else if coda != 0 {
            nucleus_end - 1
        } else if nucleus_len >= 3 {
            onset_len + 1
        } else if nucleus_len == 2 {
            let pair = (slots[onset_len].base, slots[onset_len + 1].base);
            let modern_pair = matches!(pair, (b'o', b'a') | (b'o', b'e') | (b'u', b'y'));
            if modern_pair && modern {
                onset_len + 1
            } else {
                onset_len
            }
        } else {
            onset_len
        };
        return Some(ParseInfo {
            onset_len,
            coda_start: nucleus_end,
            coda,
            target,
        });
    }
    None
}
