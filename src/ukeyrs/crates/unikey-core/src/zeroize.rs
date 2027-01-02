//! コア所有バッファを安全に消去する補助関数です。`unikey-core` は `unsafe` を禁止しているため、揮発性消去は`zeroize` クレートへ委譲します。スロット配列は安全に上書きし、`black_box` で最適化による消去破棄を防ぎます。
//! Các hàm xóa bộ nhớ an toàn cho các bộ đệm do lõi sở hữu. `unikey-core` cấm `unsafe`, nên việc xóa volatile được giao cho crate `zeroize`; mảng ô được ghi đè an toàn rồi giữ bằng `black_box` để trình tối ưu không bỏ mất thao tác xóa.

use core::hint::black_box;

use crate::history::{RawKey, Slot};

/// バイトスライスをゼロで上書きします。
/// Ghi đè một lát byte bằng số không.
pub(crate) fn clear_bytes(buf: &mut [u8]) {
    use ::zeroize::Zeroize as _;

    buf.zeroize();
}

/// UTF-8 文字列バッファと長さ標識を消去します。
/// Xóa bộ đệm chuỗi UTF-8 và bộ đếm độ dài của nó.
pub(crate) fn reset_byte_buffer(buf: &mut [u8], len: &mut usize) {
    if *len < buf.len() {
        clear_bytes(&mut buf[..*len]);
    } else {
        clear_bytes(buf);
    }
    *len = 0;
}

/// すべてのスロットを空の番兵値で上書きします。
/// Ghi đè mọi ô bằng giá trị rỗng.
pub(crate) fn clear_slots(slots: &mut [Slot], len: usize) {
    let used = len.min(slots.len());
    for slot in &mut slots[..used] {
        *slot = Slot::EMPTY;
    }
    // 消去を最適化器に観測可能なまま残します。
    // Giữ thao tác xóa để trình tối ưu không loại bỏ.
    black_box(&slots[..used]);
}

/// 保持した生キーを空の値で上書きします。
/// Ghi đè các phím gốc đã giữ bằng giá trị rỗng.
pub(crate) fn clear_raw_keys(keys: &mut [RawKey]) {
    keys.fill(RawKey::EMPTY);
    black_box(&*keys);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zeroize_clears_bytes_and_slots() {
        let mut bytes = [0xAB_u8; 8];
        clear_bytes(&mut bytes);
        assert_eq!(bytes, [0_u8; 8]);

        let mut slots = [Slot::EMPTY; 4];
        slots[0] = Slot::literal('a');
        slots[1] = Slot::literal('b');
        clear_slots(&mut slots, 2);
        assert!(slots.iter().all(|slot| *slot == Slot::EMPTY));
    }
}
