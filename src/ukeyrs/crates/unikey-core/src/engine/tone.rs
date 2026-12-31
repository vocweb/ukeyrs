//! 声調配置と末尾子音互換性の方針です。
//! Chính sách đặt dấu thanh và tương thích phụ âm cuối.

use crate::engine::syllable::ParseInfo;
use crate::types::Tone;

/// 解析済み音節に声調が許可されるかどうか。固定参照動作では閉鎖末尾子音（c、ch、p、t）が鋭声と下点のみを受け付けます。他の末尾子音は 5 声調すべてを受け付けます。
/// Cho biết dấu thanh có được phép trên âm tiết đã phân tích không. Phụ âm cuối tắc (c, ch, p, t) chỉ nhận sắc và nặng theo hành vi tham chiếu đã ghim. Phụ âm cuối khác nhận cả năm dấu thanh.
#[must_use]
pub(crate) const fn tone_allowed(parsed: &ParseInfo, tone: Tone) -> bool {
    match parsed.coda {
        1 | 2 | 7 | 8 => matches!(tone, Tone::Acute | Tone::Dot),
        _ => true,
    }
}
