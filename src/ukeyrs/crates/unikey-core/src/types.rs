//! コアエンジンが共有する基本入力型です。
//! Các kiểu đầu vào nguyên thủy dùng chung cho bộ máy lõi.

/// OS ブリッジからセッションへ渡される入力です。
/// Đầu vào do cầu nối hệ điều hành chuyển tới phiên.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyInput {
    /// キー入力またはテキスト入力経路が生成する Unicode スカラーです。
    /// Một ký tự Unicode do phím hoặc đường nhập văn bản tạo ra.
    Char(char),
    /// ブリッジが物理キーを対応付けた後の Backspace キーです。
    /// Phím Backspace sau khi cầu nối đã ánh xạ phím vật lý.
    Backspace,
}

/// エンジンが対応する入力方式です。
/// Kiểu gõ được bộ máy hỗ trợ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TypingMethod {
    /// Telex の規則です。
    /// Quy tắc Telex.
    Telex = 1,
    /// VNI の数字規則です。
    /// Quy tắc số VNI.
    Vni = 2,
    /// 単独の `w` を `ư` にしない Telex です。
    /// Telex không đổi `w` đứng riêng thành `ư`.
    SimpleTelex = 3,
    /// RFC 1456 の記号キーです。
    /// Các phím dấu theo RFC 1456.
    Viqr = 4,
    /// 利用者が割り当てた記号キーです。
    /// Các phím dấu do người dùng tự gán.
    Custom = 5,
}

impl TypingMethod {
    /// ABI 整数を対応する入力方式へ変換します。
    /// Chuyển số nguyên ABI thành kiểu gõ được hỗ trợ.
    #[must_use]
    pub const fn from_abi(value: u32) -> Option<Self> {
        match value {
            1 => Some(Self::Telex),
            2 => Some(Self::Vni),
            3 => Some(Self::SimpleTelex),
            4 => Some(Self::Viqr),
            5 => Some(Self::Custom),
            _ => None,
        }
    }

    /// この入力方式の安定した ABI 整数を返します。
    /// Trả về số nguyên ABI ổn định cho kiểu gõ này.
    #[must_use]
    pub const fn as_abi(self) -> u32 {
        self as u32
    }
}

/// 設定で選択される出力文字集合です。
/// Bảng mã đầu ra được chọn trong cấu hình.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Charset {
    /// NFC で合成済みのベトナム語文字を使う UTF-8 です。
    /// UTF-8 dùng ký tự tiếng Việt dựng sẵn NFC.
    Utf8Nfc = 1,
    /// 基本文字と結合記号に分解する NFD です。
    /// NFD tách chữ gốc và dấu tổ hợp.
    Utf8Nfd = 2,
    /// TCVN3 (ABC)。
    /// TCVN3 (ABC).
    Tcvn3Abc = 3,
    /// VNI Windows。入力方式の VNI とは別物です。
    /// VNI Windows, không phải kiểu gõ VNI.
    VniWindows = 4,
    /// ASCII 記号で表す VIQR です。
    /// VIQR biểu diễn dấu bằng ký hiệu ASCII.
    Viqr = 5,
}

impl Charset {
    /// ABI 整数を対応する文字集合へ変換します。
    /// Chuyển số nguyên ABI thành bảng mã được hỗ trợ.
    #[must_use]
    pub const fn from_abi(value: u32) -> Option<Self> {
        match value {
            1 => Some(Self::Utf8Nfc),
            2 => Some(Self::Utf8Nfd),
            3 => Some(Self::Tcvn3Abc),
            4 => Some(Self::VniWindows),
            5 => Some(Self::Viqr),
            _ => None,
        }
    }

    /// この文字集合の安定した ABI 整数を返します。
    /// Trả về số nguyên ABI ổn định cho bảng mã này.
    #[must_use]
    pub const fn as_abi(self) -> u32 {
        self as u32
    }
}

/// 音節エンジンが使う内部の声調記号です。
/// Dấu thanh nội bộ dùng bởi bộ máy âm tiết.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub(crate) enum Tone {
    /// 鋭声（sắc）。
    /// Dấu sắc.
    Acute = 1,
    /// 重声（huyền）。
    /// Dấu huyền.
    Grave = 2,
    /// 問声（hỏi）。
    /// Dấu hỏi.
    Hook = 3,
    /// 波浪声（ngã）。
    /// Dấu ngã.
    Tilde = 4,
    /// 下点声（nặng）。
    /// Dấu nặng.
    Dot = 5,
}

impl Tone {
    /// この声調の表示表インデックスを返します（0 は無声調）。
    /// Trả về chỉ số bảng hiển thị của dấu thanh này (0 nghĩa là không dấu).
    #[must_use]
    pub(crate) const fn index(self) -> usize {
        self as usize
    }
}

/// 音節エンジンが使う内部の字形記号です。
/// Dấu hình chữ nội bộ dùng bởi bộ máy âm tiết.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub(crate) enum Shape {
    /// 字形記号なし。
    /// Không có dấu hình.
    #[default]
    None = 0,
    /// サーカムフレックス（mũ）。
    /// Dấu mũ.
    Circ = 1,
    /// ブリーフ（trăng）。
    /// Dấu trăng.
    Breve = 2,
    /// ホーン（móc）。
    /// Dấu móc.
    Horn = 3,
    /// d のストローク（đ）。
    /// Dấu gạch trên d (đ).
    Stroke = 4,
}
