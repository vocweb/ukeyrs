//! M1 コアの入力設定と検証です。
//! Cấu hình gõ và kiểm tra hợp lệ cho lõi M1.

use crate::types::{Charset, TypingMethod};

/// C ABI と共有する現行の設定スキーマバージョンです。
/// Phiên bản lược đồ cấu hình hiện tại dùng chung với C ABI.
pub const CONFIG_SCHEMA_VERSION: u32 = 1;

/// 設定が拒否された理由です。
/// Lý do cấu hình bị từ chối.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConfigError {
    /// このビルドでは入力方式の値が未対応です。
    /// Giá trị kiểu gõ không được bản dựng này hỗ trợ.
    UnsupportedMethod,
    /// このビルドでは出力文字集合の値が未対応です。
    /// Giá trị bảng mã đầu ra không được bản dựng này hỗ trợ.
    UnsupportedCharset,
    /// 制限値が 0 または固定内部容量を超えています。
    /// Giá trị giới hạn bằng không hoặc vượt dung lượng cố định nội bộ.
    InvalidLimit,
}

/// セッションが所有する不変の入力オプションです。既定値は固定された M0 参照設定と一致します。Telex、新声調配置、自由な字形入力、スペルチェック有効、自動復元無効、ベトナム語モード有効、UTF-8 NFC 出力。
/// Các tùy chọn gõ bất biến do một phiên sở hữu. Giá trị mặc định khớp cấu hình tham chiếu M0 đã ghim: Telex, đặt thanh kiểu mới, gõ dấu linh hoạt, bật kiểm chính tả, tắt tự khôi phục, bật chế độ Việt, đầu ra UTF-8 NFC.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TypingConfig {
    /// Telex または VNI。
    /// Telex hoặc VNI.
    pub method: TypingMethod,
    /// 開音節の声調を新式（`oà`, `uý`）にするか旧式（`òa`, `úy`）にするか。
    /// Cách đặt thanh kiểu mới (`oà`, `uý`) hoặc kiểu cũ (`òa`, `úy`).
    pub modern_style: bool,
    /// 基本母音または末尾子音の後でも字形・声調キーを許可します。
    /// Cho phép phím dấu hình và dấu thanh sau nguyên âm gốc hoặc âm cuối.
    pub free_marking: bool,
    /// 修飾キーを適用する前にベトナム語音節構造を検証します。
    /// Kiểm tra cấu trúc âm tiết tiếng Việt trước khi áp dụng phím dấu.
    pub spell_check: bool,
    /// 単語終了時に元の英語入力を復元します。M1 ではフラグを保持し、完全な復元動作は M4 で実装します。
    /// Khôi phục chữ tiếng Anh gốc khi hết từ. M1 chỉ lưu cờ; hành vi đầy đủ thuộc M4.
    pub auto_restore: bool,
    /// ベトナム語入力モード。無効時はキーをそのまま通します。
    /// Chế độ soạn tiếng Việt; tắt nghĩa là chuyển phím nguyên trạng.
    pub viet_key: bool,
    /// 出力文字集合です。
    /// Bảng mã đầu ra.
    pub charset: Charset,
}

impl Default for TypingConfig {
    fn default() -> Self {
        Self {
            method: TypingMethod::Telex,
            modern_style: true,
            free_marking: true,
            spell_check: true,
            auto_restore: false,
            viet_key: true,
            charset: Charset::Utf8Nfc,
        }
    }
}

impl TypingConfig {
    /// 設定に含まれる列挙相当の値をすべて検証します。
    /// Kiểm tra mọi giá trị dạng liệt kê trong cấu hình.
    pub const fn validate(&self) -> Result<(), ConfigError> {
        // 列挙型が有効な値のみを保証しますが、将来の M4 入力方式とABI 検証呼び出し元のためにこの関数を残します。
        // Các enum đã bảo đảm biến hợp lệ; phương thức vẫn giữ cho kiểu M4 sau này và ABI.
        match self.charset {
            Charset::Utf8Nfc => Ok(()),
        }
    }

    /// ABI 整数フィールドから設定を構築して検証します。
    /// Tạo và kiểm tra cấu hình từ các trường số nguyên ABI.
    pub const fn from_abi(
        method: u32,
        modern_style: bool,
        free_marking: bool,
        spell_check: bool,
        auto_restore: bool,
        viet_key: bool,
        charset: u32,
    ) -> Result<Self, ConfigError> {
        let method = match TypingMethod::from_abi(method) {
            Some(value) => value,
            None => return Err(ConfigError::UnsupportedMethod),
        };
        let charset = match Charset::from_abi(charset) {
            Some(value) => value,
            None => return Err(ConfigError::UnsupportedCharset),
        };
        Ok(Self {
            method,
            modern_style,
            free_marking,
            spell_check,
            auto_restore,
            viet_key,
            charset,
        })
    }
}
