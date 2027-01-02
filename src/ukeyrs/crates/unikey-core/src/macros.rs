//! 利用者が宣言した省略入力の表です。ファイルは読まず、入力から学習もしません。
//! Bảng gõ tắt do người dùng khai báo. Không đọc tệp và không học từ nội dung đã gõ.

use unicode_normalization::UnicodeNormalization as _;
use zeroize::Zeroizing;

/// 1 つの表に登録できる項目数の上限です。
/// Số mục tối đa trong một bảng.
pub const MAX_MACROS: usize = 256;
/// 略語の最大文字数です。
/// Số ký tự tối đa của chuỗi viết tắt.
pub const MAX_MACRO_KEY_CHARS: usize = 32;
/// 置換内容の最大文字数です。
/// Số ký tự tối đa của nội dung thay thế.
pub const MAX_MACRO_TEXT_CHARS: usize = 256;

/// 省略入力表が拒否された理由です。
/// Lý do bảng gõ tắt bị từ chối.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacroError {
    /// 項目数が上限を超えています。
    /// Số mục vượt giới hạn.
    TooMany,
    /// 略語が空、長すぎる、または制御文字を含みます。
    /// Chuỗi viết tắt rỗng, quá dài hoặc chứa ký tự điều khiển.
    InvalidKey {
        /// 項目番号。
        /// Chỉ số mục.
        index: usize,
    },
    /// 置換内容が長すぎるか、制御文字を含みます。
    /// Nội dung thay thế quá dài hoặc chứa ký tự điều khiển.
    InvalidText {
        /// 項目番号。
        /// Chỉ số mục.
        index: usize,
    },
}

/// 設定スキーマと同じ規則です。保存できた項目が表全体を無効にしないようにします。
/// Cùng quy tắc với lược đồ cấu hình, để mục đã lưu được không làm hỏng cả bảng.
fn has_forbidden_control(text: &str) -> bool {
    text.chars()
        .any(|ch| ch.is_control() && !matches!(ch, '\t' | '\n' | '\r'))
}

struct Entry {
    key: Zeroizing<String>,
    text: Zeroizing<String>,
}

/// 検証済みの省略入力表です。破棄時に内容を消去します。
/// Bảng gõ tắt đã kiểm tra. Nội dung được xóa khi bảng bị hủy.
#[derive(Default)]
pub struct MacroTable {
    entries: Vec<Entry>,
}

impl MacroTable {
    /// `(略語, 置換内容)` の並びから表を作ります。
    /// Tạo bảng từ dãy `(viết tắt, nội dung thay thế)`.
    pub fn new<'a>(
        items: impl IntoIterator<Item = (&'a str, &'a str)>,
    ) -> Result<Self, MacroError> {
        let mut entries = Vec::new();
        for (index, (key, text)) in items.into_iter().enumerate() {
            if index >= MAX_MACROS {
                return Err(MacroError::TooMany);
            }
            if key.is_empty()
                || key.chars().count() > MAX_MACRO_KEY_CHARS
                || has_forbidden_control(key)
            {
                return Err(MacroError::InvalidKey { index });
            }
            if text.chars().count() > MAX_MACRO_TEXT_CHARS || has_forbidden_control(text) {
                return Err(MacroError::InvalidText { index });
            }
            // 単語エンジンの出力は NFC なので、照合前に表記を揃えます。
            // Đầu ra của bộ máy từ là NFC nên đưa bảng về cùng dạng trước khi so.
            entries.push(Entry {
                key: Zeroizing::new(key.nfc().collect()),
                text: Zeroizing::new(text.nfc().collect()),
            });
        }
        Ok(Self { entries })
    }

    /// 表が空かどうか。
    /// Bảng có rỗng hay không.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// 完全一致を優先し、なければ大文字小文字を無視して探します。キー処理中に割り当てません。
    /// Ưu tiên khớp nguyên văn, sau đó khớp không phân biệt hoa thường. Không cấp phát khi đang gõ.
    pub(crate) fn find(&self, word: impl Iterator<Item = char> + Clone) -> Option<&str> {
        let fold = |ch: char| ch.to_lowercase();
        self.entries
            .iter()
            .find(|entry| entry.key.chars().eq(word.clone()))
            .or_else(|| {
                self.entries.iter().find(|entry| {
                    entry
                        .key
                        .chars()
                        .flat_map(fold)
                        .eq(word.clone().flat_map(fold))
                })
            })
            .map(|entry| entry.text.as_str())
    }
}
