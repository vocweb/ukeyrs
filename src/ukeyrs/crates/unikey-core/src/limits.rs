//! 公開されたセッション制限とその単位です。
//! Giới hạn phiên được công bố và đơn vị của chúng.

/// 1 つの入力中単語に受け付ける生キーイベントの最大数です。これは溢れ方針適用前の 200 キー参照コーパスを網羅します。
/// Số sự kiện phím gốc tối đa được nhận vào một từ đang soạn. Giới hạn này bao phủ bộ chuẩn tham chiếu 200 phím trước khi áp dụng chính sách tràn.
pub const MAX_RAW_KEYS: usize = 256;
/// 所有する一時文字列の Unicode スカラー最大数です。
/// Số điểm mã Unicode tối đa trong chuỗi tạm đang sở hữu.
pub const MAX_TEMP_SCALARS: usize = 256;
/// 所有する一時文字列の UTF-16 コード単位最大数です。
/// Số đơn vị mã UTF-16 tối đa trong chuỗi tạm đang sở hữu.
pub const MAX_TEMP_UTF16_UNITS: usize = 256;
/// 所有する一時文字列の UTF-8 バイト最大数です。
/// Số byte UTF-8 tối đa trong chuỗi tạm đang sở hữu.
pub const MAX_TEMP_UTF8_BYTES: usize = 768;
/// 所有する一時文字列の表示書記素クラスタ最大数です。
/// Số cụm ký tự hiển thị tối đa trong chuỗi tạm đang sở hữu.
pub const MAX_TEMP_GRAPHEMES: usize = 256;

/// 内部の固定スロット容量です。公開スカラー制限と等しく、有効な状態が固定配列を超えることはありません。
/// Dung lượng ô cố định nội bộ. Bằng giới hạn điểm mã công bố để không trạng thái hợp lệ nào vượt mảng cố định.
pub(crate) const MAX_SLOTS: usize = MAX_TEMP_SCALARS;

/// 内部固定出力バッファの UTF-8 バイト容量です。省略入力の置換内容（256 文字、NFD で 1 文字最大 5 バイト）と単語末尾の記号（最大 256 個）が収まります。
/// Dung lượng bộ đệm đầu ra cố định nội bộ tính theo byte UTF-8, đủ cho nội dung gõ tắt 256 ký tự, mỗi ký tự NFD tối đa 5 byte, cùng tối đa 256 dấu câu ở cuối từ.
pub(crate) const OUTPUT_BUF_CAP: usize = MAX_OUTPUT_BYTES;
/// セッションが 1 回に返す UTF-8 バイト数の上限です。
/// Số byte UTF-8 tối đa phiên trả về trong một lần.
pub const MAX_OUTPUT_BYTES: usize = 1536;

/// 所有テキストのスナップショットを測る単位です。
/// Đơn vị dùng khi đo ảnh chụp văn bản đang sở hữu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LimitUnit {
    /// 生キーイベント。
    /// Sự kiện phím gốc.
    RawKeys,
    /// UTF-8 バイト。
    /// Đơn vị byte UTF-8.
    Utf8Bytes,
    /// UTF-16 コード単位。
    /// Đơn vị mã UTF-16.
    Utf16Units,
    /// Unicode スカラー値。
    /// Giá trị điểm mã Unicode.
    Scalars,
    /// 表示書記素クラスタ。
    /// Cụm ký tự hiển thị.
    Graphemes,
}

/// セッションが現在の単語の入力受付を止めた理由です。
/// Lý do phiên ngừng nhận đầu vào cho từ hiện tại.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum LimitReason {
    /// 生キー数が公開制限を超える場合。
    /// Số phím gốc sẽ vượt giới hạn công bố.
    RawKeys = 1,
    /// 一時 UTF-8 バイト数が公開制限を超える場合。
    /// Byte UTF-8 của chuỗi tạm sẽ vượt giới hạn công bố.
    TempUtf8Bytes = 2,
    /// 一時 UTF-16 単位が公開制限を超える場合。
    /// Đơn vị UTF-16 của chuỗi tạm sẽ vượt giới hạn công bố.
    TempUtf16Units = 3,
    /// 一時 Unicode スカラー数が公開制限を超える場合。
    /// Điểm mã Unicode của chuỗi tạm sẽ vượt giới hạn công bố.
    TempScalars = 4,
    /// 一時書記素クラスタ数が公開制限を超える場合。
    /// Cụm ký tự hiển thị của chuỗi tạm sẽ vượt giới hạn công bố.
    TempGraphemes = 5,
    /// ホストが途中で入力を拒否した場合。
    /// Chủ phiên từ chối vùng soạn giữa chừng.
    CompositionRejected = 6,
}

impl LimitReason {
    /// この理由の安定した ABI 整数です。
    /// Số nguyên ABI ổn định cho lý do này.
    #[must_use]
    pub const fn as_abi(self) -> u32 {
        self as u32
    }
}

/// 公開単位ごとに表したセッション制限です。
/// Giới hạn phiên biểu diễn theo từng đơn vị công bố.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// 単語あたりの生キーイベント最大数です。
    /// Số sự kiện phím gốc tối đa mỗi từ.
    pub max_raw_keys: usize,
    /// 一時テキストの UTF-8 バイト最大数です。
    /// Số byte UTF-8 tối đa trong chuỗi tạm.
    pub max_temp_utf8_bytes: usize,
    /// 一時テキストの UTF-16 コード単位最大数です。
    /// Số đơn vị mã UTF-16 tối đa trong chuỗi tạm.
    pub max_temp_utf16_units: usize,
    /// 一時テキストの Unicode スカラー最大数です。
    /// Số điểm mã Unicode tối đa trong chuỗi tạm.
    pub max_temp_scalars: usize,
    /// 一時テキストの表示書記素クラスタ最大数です。
    /// Số cụm ký tự hiển thị tối đa trong chuỗi tạm.
    pub max_temp_graphemes: usize,
}

impl Limits {
    /// 公開された既定制限です。
    /// Giới hạn mặc định đã công bố.
    pub const DEFAULT: Self = Self {
        max_raw_keys: MAX_RAW_KEYS,
        max_temp_utf8_bytes: MAX_TEMP_UTF8_BYTES,
        max_temp_utf16_units: MAX_TEMP_UTF16_UNITS,
        max_temp_scalars: MAX_TEMP_SCALARS,
        max_temp_graphemes: MAX_TEMP_GRAPHEMES,
    };

    /// すべての制限が正で内部容量内にあることを検証します。
    /// Kiểm tra mọi giới hạn khác không và nằm trong dung lượng nội bộ.
    pub const fn validate(&self) -> Result<(), crate::config::ConfigError> {
        if self.max_raw_keys == 0
            || self.max_raw_keys > MAX_RAW_KEYS
            || self.max_temp_utf8_bytes == 0
            || self.max_temp_utf8_bytes > OUTPUT_BUF_CAP
            || self.max_temp_utf16_units == 0
            || self.max_temp_utf16_units > MAX_TEMP_SCALARS
            || self.max_temp_scalars == 0
            || self.max_temp_scalars > MAX_SLOTS
            || self.max_temp_graphemes == 0
            || self.max_temp_graphemes > MAX_TEMP_SCALARS
        {
            return Err(crate::config::ConfigError::InvalidLimit);
        }
        Ok(())
    }

    /// 描画済み一時文字列で最初に超えた制限を返します。
    /// Trả về giới hạn đầu tiên bị vượt bởi chuỗi tạm đã dựng.
    #[must_use]
    pub const fn check(
        &self,
        raw_keys: usize,
        utf8_bytes: usize,
        utf16_units: usize,
        scalars: usize,
        graphemes: usize,
    ) -> Option<LimitReason> {
        if raw_keys > self.max_raw_keys {
            Some(LimitReason::RawKeys)
        } else if utf8_bytes > self.max_temp_utf8_bytes {
            Some(LimitReason::TempUtf8Bytes)
        } else if utf16_units > self.max_temp_utf16_units {
            Some(LimitReason::TempUtf16Units)
        } else if scalars > self.max_temp_scalars {
            Some(LimitReason::TempScalars)
        } else if graphemes > self.max_temp_graphemes {
            Some(LimitReason::TempGraphemes)
        } else {
            None
        }
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self::DEFAULT
    }
}

/// 所有一時文字列の各公開単位での計測値です。
/// Số đo chuỗi tạm đang sở hữu theo mọi đơn vị công bố.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TextMetrics {
    /// UTF-8 バイト長。
    /// Độ dài byte UTF-8.
    pub utf8_bytes: usize,
    /// UTF-16 コード単位長。
    /// Độ dài đơn vị mã UTF-16.
    pub utf16_units: usize,
    /// Unicode スカラー数。
    /// Số điểm mã Unicode.
    pub scalars: usize,
    /// 表示書記素クラスタ数。
    /// Số cụm ký tự hiển thị.
    pub graphemes: usize,
}

impl TextMetrics {
    /// UTF-8 文字列を測ります。コア出力は NFC 合成済みベトナム語なので各スカラーが 1 表示書記素です。所有領域外の結合入力はコアが保存・分断しません。
    /// Đo chuỗi UTF-8. Đầu ra lõi là tiếng Việt dựng sẵn NFC, nên mỗi điểm mã là một cụm hiển thị; chuỗi tổ hợp ngoài vùng sở hữu không lưu hoặc cắt.
    #[must_use]
    pub fn measure(text: &str) -> Self {
        Self {
            utf8_bytes: text.len(),
            utf16_units: text.encode_utf16().count(),
            scalars: text.chars().count(),
            graphemes: text.chars().count(),
        }
    }
}
