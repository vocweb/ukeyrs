//! Telex キーの分類です。
//! Phân loại phím Telex.

use crate::types::Tone;

/// ベトナム語モードでの Telex キーの意味です。
/// Ý nghĩa của một phím Telex trong chế độ tiếng Việt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TelexAction {
    /// 新しい声調または置換声調を要求する声調キーです。
    /// Phím dấu thanh yêu cầu đặt hoặc thay dấu thanh.
    Tone(Tone),
    /// 有効な声調を外します（z）。
    /// Bỏ dấu thanh đang có (z).
    RemoveTone,
    /// 字形キー a/e/o（サーカムフレックスの候補）。
    /// Phím dấu hình a/e/o (ứng viên dấu mũ).
    Circumflex(u8),
    /// 字形キー w（ブリーフ／ホーン）。
    /// Phím dấu hình w (trăng/móc).
    HornOrBreve,
    /// ストロークキー d（2 番目の d）。
    /// Phím gạch chữ d (d thứ hai).
    StrokeD,
    /// 追加する通常文字です。
    /// Chữ cái thường để nối vào.
    Letter,
}

/// 通常文字を保ちつつ Telex キーを大小文字無視で分類します。
/// Phân loại phím Telex không phân biệt hoa thường, giữ nguyên chữ thường.
#[must_use]
pub(crate) fn classify(key: char) -> TelexAction {
    let lower = key.to_ascii_lowercase();
    match lower {
        's' => TelexAction::Tone(Tone::Acute),
        'f' => TelexAction::Tone(Tone::Grave),
        'r' => TelexAction::Tone(Tone::Hook),
        'x' => TelexAction::Tone(Tone::Tilde),
        'j' => TelexAction::Tone(Tone::Dot),
        'z' => TelexAction::RemoveTone,
        'a' => TelexAction::Circumflex(b'a'),
        'e' => TelexAction::Circumflex(b'e'),
        'o' => TelexAction::Circumflex(b'o'),
        'w' => TelexAction::HornOrBreve,
        'd' => TelexAction::StrokeD,
        _ => TelexAction::Letter,
    }
}
