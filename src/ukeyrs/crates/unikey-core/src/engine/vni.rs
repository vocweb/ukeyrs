//! VNI キーの分類です。
//! Phân loại phím VNI.

use crate::types::Tone;

/// ベトナム語モードでの VNI 数字キーの意味です。
/// Ý nghĩa của một phím số VNI trong chế độ tiếng Việt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum VniAction {
    /// 声調数字 1～5。
    /// Phím số dấu thanh 1-5.
    Tone(Tone),
    /// 有効な声調を外します（0）。
    /// Bỏ dấu thanh đang có (0).
    RemoveTone,
    /// サーカムフレックス字形キー（6）。
    /// Phím dấu mũ (6).
    Circumflex,
    /// ホーン字形キー（7）。
    /// Phím dấu móc (7).
    Horn,
    /// ブリーフ字形キー（8）。
    /// Phím dấu trăng (8).
    Breve,
    /// d ストロークキー（9）。
    /// Phím gạch chữ d (9).
    StrokeD,
    /// 通常どおり追加すべき文字キーです。
    /// Phím chữ cái cần nối bình thường.
    Letter,
}

/// VNI キーを分類します。
/// Phân loại một phím VNI.
#[must_use]
pub(crate) fn classify(key: char) -> VniAction {
    match key {
        '1' => VniAction::Tone(Tone::Acute),
        '2' => VniAction::Tone(Tone::Grave),
        '3' => VniAction::Tone(Tone::Hook),
        '4' => VniAction::Tone(Tone::Tilde),
        '5' => VniAction::Tone(Tone::Dot),
        '0' => VniAction::RemoveTone,
        '6' => VniAction::Circumflex,
        '7' => VniAction::Horn,
        '8' => VniAction::Breve,
        '9' => VniAction::StrokeD,
        _ => VniAction::Letter,
    }
}
