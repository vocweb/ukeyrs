//! バージョン付き UKeyRs 設定スキーマ、既定値、検証、移行です。
//! Lược đồ cấu hình UKeyRs có phiên bản, giá trị mặc định, kiểm tra và di trú.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// 現行の設定スキーマバージョンです。
/// Phiên bản lược đồ cấu hình hiện hành.
pub const CONFIG_SCHEMA_VERSION: u32 = 1;

/// 設定ファイルと同期メッセージの最大バイト数です。
/// Số byte tối đa của tệp cấu hình và thông điệp đồng bộ.
pub const MAX_CONFIG_BYTES: usize = 64 * 1024;

/// マクロ項目の最大件数です。
/// Số mục macro tối đa.
pub const MAX_MACRO_ENTRIES: usize = 256;

/// マクロ略語の最大文字数です。
/// Số ký tự tối đa của viết tắt macro.
pub const MAX_MACRO_ABBREVIATION_CHARS: usize = 32;

/// マクロ置換文字列の最大文字数です。
/// Số ký tự tối đa của nội dung thay thế macro.
pub const MAX_MACRO_REPLACEMENT_CHARS: usize = 256;

/// V/E 切替の既定ショートカット表記です。
/// Biểu diễn tổ hợp phím chuyển V/E mặc định.
pub const DEFAULT_SHORTCUT_COMBO: &str = "ctrl+alt+v";

/// UI 言語の列挙です。
/// Liệt kê ngôn ngữ giao diện.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Language {
    /// ベトナム語。
    /// Tiếng Việt.
    #[default]
    Vi,
    /// 英語。
    /// Tiếng Anh.
    En,
}

impl Language {
    /// 保存・IPC 用の安定コードを返します。
    /// Trả về mã ổn định để lưu và gửi IPC.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Vi => "vi",
            Self::En => "en",
        }
    }

    /// 安定コードから言語へ変換します。
    /// Chuyển mã ổn định thành ngôn ngữ.
    #[must_use]
    pub fn from_code(code: &str) -> Option<Self> {
        match code {
            "vi" => Some(Self::Vi),
            "en" => Some(Self::En),
            _ => None,
        }
    }
}

/// 入力モード（V: ベトナム語、E: 直接入力）です。
/// Chế độ nhập (V: tiếng Việt, E: gõ trực tiếp).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InputMode {
    /// ベトナム語入力。
    /// Gõ tiếng Việt.
    #[default]
    Vietnamese,
    /// 直接入力（キーをそのまま通す）。
    /// Gõ trực tiếp, chuyển phím nguyên trạng.
    Direct,
}

impl InputMode {
    /// ベトナム語入力なら `true` です。
    /// Trả `true` khi đang ở chế độ gõ tiếng Việt.
    #[must_use]
    pub const fn is_vietnamese(self) -> bool {
        matches!(self, Self::Vietnamese)
    }
}

/// 入力方式の列挙です。M4 拡張方式もスキーマに含めます。
/// Liệt kê kiểu gõ. Các kiểu mở rộng M4 cũng có trong lược đồ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TypingMethod {
    /// Telex。
    /// Telex.
    #[default]
    Telex,
    /// VNI。
    /// VNI.
    Vni,
    /// Simple Telex（M4）。
    /// Simple Telex (M4).
    SimpleTelex,
    /// VIQR（M4）。
    /// VIQR (M4).
    Viqr,
    /// `custom_method` のキーを使う方式（M4）。
    /// Kiểu dùng các phím trong `custom_method` (M4).
    Custom,
}

/// 声調記号の位置スタイルです。
/// Kiểu đặt dấu thanh.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ToneStyle {
    /// 旧式（`òa`, `úy`）。
    /// Kiểu cũ (`òa`, `úy`).
    Classic,
    /// 新式（`oà`, `uý`）。
    /// Kiểu mới (`oà`, `uý`).
    #[default]
    Modern,
}

/// 出力文字集合の列挙です。
/// Liệt kê bảng mã đầu ra.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Charset {
    /// Unicode 合成済み（NFC）。
    /// Unicode dựng sẵn (NFC).
    #[default]
    UnicodeNfc,
    /// Unicode 結合文字（NFD）。
    /// Unicode tổ hợp (NFD).
    UnicodeNfd,
    /// TCVN3 (ABC)。
    /// TCVN3 (ABC).
    Tcvn3Abc,
    /// VNI Windows。
    /// VNI Windows.
    VniWindows,
    /// VIQR。
    /// VIQR.
    Viqr,
}

/// 修飾キー集合です。
/// Tập phím bổ trợ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Modifiers {
    /// Control（⌃）。
    /// Control (⌃).
    pub ctrl: bool,
    /// Option/Alt（⌥）。
    /// Option/Alt (⌥).
    pub alt: bool,
    /// Shift（⇧）。
    /// Shift (⇧).
    pub shift: bool,
    /// Command/Windows/Meta（⌘）。
    /// Command/Windows/Meta (⌘).
    pub meta: bool,
}

impl Modifiers {
    /// 修飾キーの個数を返します。
    /// Trả về số phím bổ trợ.
    #[must_use]
    pub const fn count(self) -> usize {
        self.ctrl as usize + self.alt as usize + self.shift as usize + self.meta as usize
    }

    /// 修飾キーが 1 つ以上あれば `true` です。
    /// Trả `true` khi có ít nhất một phím bổ trợ.
    #[must_use]
    pub const fn any(self) -> bool {
        self.count() > 0
    }
}

/// 少なくとも 1 つの修飾キーを要求する正規化済みキー組み合わせです。
/// Tổ hợp phím đã chuẩn hóa, bắt buộc có ít nhất một phím bổ trợ.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct KeyCombo {
    modifiers: Modifiers,
    key: String,
}

/// 修飾キーなしで使える名前付きキーの一覧です。
/// Danh sách phím có tên dùng được không cần phím bổ trợ khác.
pub(crate) const NAMED_KEYS: &[&str] = &[
    "space",
    "tab",
    "enter",
    "escape",
    "backspace",
    "delete",
    "insert",
    "home",
    "end",
    "pageup",
    "pagedown",
    "left",
    "right",
    "up",
    "down",
    "minus",
    "equal",
    "comma",
    "period",
    "slash",
    "semicolon",
    "quote",
    "bracketleft",
    "bracketright",
    "backslash",
    "backquote",
];

fn normalize_key(raw: &str) -> Result<String, SchemaError> {
    let key = raw.trim().to_ascii_lowercase();
    if key.is_empty() {
        return Err(SchemaError::InvalidShortcut("missing key".into()));
    }
    let chars = key.chars().count();
    if chars == 1 && key.as_bytes()[0].is_ascii_alphanumeric() {
        return Ok(key);
    }
    if let Some(rest) = key.strip_prefix('f')
        && let Ok(number) = rest.parse::<u8>()
        && (1..=12).contains(&number)
    {
        return Ok(format!("f{number}"));
    }
    if NAMED_KEYS.contains(&key.as_str()) {
        return Ok(key);
    }
    Err(SchemaError::InvalidShortcut(format!(
        "unsupported key {raw:?}"
    )))
}

impl KeyCombo {
    /// 修飾キーとキーから検証済みの組み合わせを作ります。
    /// Tạo tổ hợp đã xác thực từ phím bổ trợ và phím.
    pub fn new(modifiers: Modifiers, key: &str) -> Result<Self, SchemaError> {
        if !modifiers.any() {
            return Err(SchemaError::InvalidShortcut(
                "at least one modifier is required".into(),
            ));
        }
        Ok(Self {
            modifiers,
            key: normalize_key(key)?,
        })
    }

    /// 文字列表記（`ctrl+alt+v`）から組み合わせを解析します。
    /// Phân tích tổ hợp từ chuỗi (`ctrl+alt+v`).
    pub fn parse(input: &str) -> Result<Self, SchemaError> {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return Err(SchemaError::InvalidShortcut("empty combination".into()));
        }
        let parts: Vec<&str> = trimmed.split('+').map(str::trim).collect();
        if parts.iter().any(|part| part.is_empty()) {
            return Err(SchemaError::InvalidShortcut(format!(
                "empty part in {input:?}"
            )));
        }
        let (key_raw, modifier_parts) = parts
            .split_last()
            .ok_or_else(|| SchemaError::InvalidShortcut("empty combination".into()))?;
        let mut modifiers = Modifiers::default();
        for part in modifier_parts {
            let lower = part.to_ascii_lowercase();
            let flag = match lower.as_str() {
                "ctrl" | "control" => &mut modifiers.ctrl,
                "alt" | "option" | "opt" => &mut modifiers.alt,
                "shift" => &mut modifiers.shift,
                "meta" | "cmd" | "command" | "super" | "win" => &mut modifiers.meta,
                _ => {
                    return Err(SchemaError::InvalidShortcut(format!(
                        "unknown modifier {part:?}"
                    )));
                }
            };
            if *flag {
                return Err(SchemaError::InvalidShortcut(format!(
                    "duplicate modifier {part:?}"
                )));
            }
            *flag = true;
        }
        Self::new(modifiers, key_raw)
    }

    /// 修飾キー集合を返します。
    /// Trả về tập phím bổ trợ.
    #[must_use]
    pub const fn modifiers(&self) -> Modifiers {
        self.modifiers
    }

    /// 正規化されたキー名を返します。
    /// Trả về tên phím đã chuẩn hóa.
    #[must_use]
    pub fn key(&self) -> &str {
        &self.key
    }

    /// 手動で編集した設定でも OS と基本編集操作のキーを奪わない。
    /// Giữ phím hệ thống và lệnh soạn thảo cơ bản kể cả khi cấu hình được sửa bằng tay.
    #[must_use]
    pub fn reserved_on_windows(&self) -> bool {
        let m = self.modifiers();
        let key = self.key();
        m.meta
            || (m.alt && matches!(key, "tab" | "escape" | "f4" | "space"))
            || (m.ctrl && matches!(key, "escape" | "delete"))
            || (m.ctrl && !m.alt && !m.shift && matches!(key, "c" | "v" | "x" | "a" | "z" | "y"))
            || (m.shift && !m.ctrl && !m.alt && key == "insert")
    }

    /// 正規表記（`ctrl+alt+shift+meta+key` の順）を返します。
    /// Trả về biểu diễn chuẩn (thứ tự `ctrl+alt+shift+meta+key`).
    #[must_use]
    pub fn canonical(&self) -> String {
        let mut parts: Vec<&str> = Vec::with_capacity(5);
        if self.modifiers.ctrl {
            parts.push("ctrl");
        }
        if self.modifiers.alt {
            parts.push("alt");
        }
        if self.modifiers.shift {
            parts.push("shift");
        }
        if self.modifiers.meta {
            parts.push("meta");
        }
        parts.push(&self.key);
        parts.join("+")
    }
}

impl fmt::Display for KeyCombo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.canonical())
    }
}

impl FromStr for KeyCombo {
    type Err = SchemaError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::parse(s)
    }
}

impl TryFrom<String> for KeyCombo {
    type Error = SchemaError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::parse(&value)
    }
}

impl From<KeyCombo> for String {
    fn from(value: KeyCombo) -> Self {
        value.canonical()
    }
}

/// V/E 切替ショートカットの設定です。
/// Cấu hình tổ hợp phím chuyển V/E.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ShortcutConfig {
    /// ショートカットを有効にするか。
    /// Bật hay tắt tổ hợp phím.
    pub enabled: bool,
    /// 割り当てるキー組み合わせ。
    /// Tổ hợp phím được gán.
    pub combo: KeyCombo,
}

impl Default for ShortcutConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            combo: KeyCombo {
                modifiers: Modifiers {
                    ctrl: true,
                    alt: true,
                    shift: false,
                    meta: false,
                },
                key: "v".to_string(),
            },
        }
    }
}

/// ユーザー定義の省略入力 1 件です。
/// Một mục gõ tắt do người dùng khai báo.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MacroEntry {
    /// 入力する略語。
    /// Chuỗi viết tắt khi gõ.
    pub abbreviation: String,
    /// 置換する内容。
    /// Nội dung thay thế.
    pub replacement: String,
}

/// 省略入力の設定（M4 で UI を有効化）です。
/// Cấu hình gõ tắt (UI được mở khóa ở M4).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct MacroConfig {
    /// 省略入力を有効にするか。
    /// Bật hay tắt gõ tắt.
    pub enabled: bool,
    /// 保存済みの省略入力項目。
    /// Danh sách mục gõ tắt đã lưu.
    pub entries: Vec<MacroEntry>,
}

/// ユーザー定義の入力方式（M4）です。
/// Kiểu gõ tự định nghĩa (M4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CustomMethodConfig {
    /// 基準にする入力方式。
    /// Kiểu gõ dùng làm cơ sở.
    pub base: TypingMethod,
    /// 10 個の記号キー（Sắc, Huyền, Hỏi, Ngã, Nặng, Mũ, Móc, Trăng, Gạch, Bỏ dấu）。
    /// Mười phím dấu (Sắc, Huyền, Hỏi, Ngã, Nặng, Mũ, Móc, Trăng, Gạch, Bỏ dấu).
    pub keys: Vec<String>,
}

impl Default for CustomMethodConfig {
    fn default() -> Self {
        Self {
            base: TypingMethod::Telex,
            keys: ["s", "f", "r", "x", "j", "aa ee oo", "w", "w", "dd", "z"]
                .into_iter()
                .map(str::to_owned)
                .collect(),
        }
    }
}

/// 公開済みの UKeyRs 設定全体です。
/// Toàn bộ cấu hình UKeyRs đã công bố.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AppConfig {
    /// スキーマバージョン。
    /// Phiên bản lược đồ.
    pub schema_version: u32,
    /// 同時更新検出のための改訂番号。
    /// Số bản sửa đổi để phát hiện ghi đồng thời.
    pub revision: u64,
    /// UI 言語。
    /// Ngôn ngữ giao diện.
    pub ui_language: Language,
    /// 入力モード（V/E）。
    /// Chế độ nhập (V/E).
    pub mode: InputMode,
    /// 入力方式。
    /// Kiểu gõ.
    pub typing_method: TypingMethod,
    /// 声調記号の位置スタイル。
    /// Kiểu đặt dấu thanh.
    pub tone_style: ToneStyle,
    /// 自由な字形入力・声調位置を許可するか。
    /// Cho phép gõ dấu hình/thanh linh hoạt hay không.
    pub flexible_marks: bool,
    /// 繰り返しキーで記号を外すか。
    /// Gõ lặp phím dấu để bỏ dấu hay không.
    pub repeat_key_removes_mark: bool,
    /// ベトナム語音節の綴り検査（M4）。
    /// Kiểm tra chính tả tiếng Việt (M4).
    pub spell_check: bool,
    /// 無効な単語を元の入力へ復元する（M4）。
    /// Tự khôi phục từ không hợp lệ (M4).
    pub auto_restore: bool,
    /// 出力文字集合。
    /// Bảng mã đầu ra.
    pub charset: Charset,
    /// V/E 切替ショートカット。
    /// Tổ hợp phím chuyển V/E.
    pub shortcut: ShortcutConfig,
    /// 省略入力設定（M4）。
    /// Cấu hình gõ tắt (M4).
    pub macros: MacroConfig,
    /// ユーザー定義入力方式（M4）。
    /// Kiểu gõ tự định nghĩa (M4).
    pub custom_method: CustomMethodConfig,
    /// 初回オンボーディングを完了したか。
    /// Đã hoàn tất onboarding lần đầu hay chưa.
    pub onboarding_completed: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            schema_version: CONFIG_SCHEMA_VERSION,
            revision: 0,
            ui_language: Language::Vi,
            mode: InputMode::Vietnamese,
            typing_method: TypingMethod::Telex,
            tone_style: ToneStyle::Modern,
            flexible_marks: true,
            repeat_key_removes_mark: true,
            spell_check: true,
            auto_restore: false,
            charset: Charset::UnicodeNfc,
            shortcut: ShortcutConfig::default(),
            macros: MacroConfig::default(),
            custom_method: CustomMethodConfig::default(),
            onboarding_completed: false,
        }
    }
}

/// 設定の検証エラーです。
/// Lỗi kiểm tra hợp lệ cấu hình.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SchemaError {
    /// 未対応のスキーマバージョンです。
    /// Phiên bản lược đồ không được hỗ trợ.
    UnsupportedSchema {
        /// ファイル内のバージョン。
        /// Phiên bản trong tệp.
        found: u32,
        /// ビルドが対応するバージョン。
        /// Phiên bản bản dựng hỗ trợ.
        supported: u32,
    },
    /// ショートカット表記が不正です。
    /// Biểu diễn tổ hợp phím không hợp lệ.
    InvalidShortcut(String),
    /// マクロ件数が上限を超えています。
    /// Số mục macro vượt giới hạn.
    TooManyMacros {
        /// 実際の件数。
        /// Số lượng thực tế.
        count: usize,
        /// 上限件数。
        /// Giới hạn tối đa.
        max: usize,
    },
    /// マクロ略語が不正です。
    /// Viết tắt macro không hợp lệ.
    InvalidMacroAbbreviation {
        /// 項目インデックス。
        /// Chỉ số mục.
        index: usize,
    },
    /// マクロ置換文字列が不正です。
    /// Nội dung thay thế macro không hợp lệ.
    InvalidMacroReplacement {
        /// 項目インデックス。
        /// Chỉ số mục.
        index: usize,
    },
    /// ユーザー定義入力方式のキー設定が不正です。
    /// Cấu hình phím kiểu gõ tự định nghĩa không hợp lệ.
    InvalidCustomMethodKey {
        /// 項目インデックス。
        /// Chỉ số mục.
        index: usize,
    },
    /// JSON として解析できないか、フィールド型が不正です。
    /// Không phân tích được JSON hoặc kiểu trường không hợp lệ.
    InvalidJson(String),
    /// 設定バイト数が上限を超えています。
    /// Số byte cấu hình vượt giới hạn.
    TooLarge {
        /// 実際のバイト数。
        /// Số byte thực tế.
        bytes: usize,
        /// 上限バイト数。
        /// Giới hạn tối đa.
        max: usize,
    },
}

impl fmt::Display for SchemaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchema { found, supported } => {
                write!(
                    f,
                    "unsupported schema version {found}, supported {supported}"
                )
            }
            Self::InvalidShortcut(reason) => write!(f, "invalid shortcut: {reason}"),
            Self::TooManyMacros { count, max } => {
                write!(f, "too many macro entries: {count} > {max}")
            }
            Self::InvalidMacroAbbreviation { index } => {
                write!(f, "invalid macro abbreviation at index {index}")
            }
            Self::InvalidMacroReplacement { index } => {
                write!(f, "invalid macro replacement at index {index}")
            }
            Self::InvalidCustomMethodKey { index } => {
                write!(f, "invalid custom method key at index {index}")
            }
            Self::InvalidJson(reason) => write!(f, "invalid config JSON: {reason}"),
            Self::TooLarge { bytes, max } => {
                write!(f, "config too large: {bytes} bytes > {max}")
            }
        }
    }
}

impl std::error::Error for SchemaError {}

fn contains_forbidden_control(text: &str) -> bool {
    text.chars()
        .any(|ch| ch.is_control() && ch != '\t' && ch != '\n' && ch != '\r')
}

impl AppConfig {
    /// スキーマバージョン、ショートカット、マクロ項目を検証します。
    /// Kiểm tra phiên bản lược đồ, tổ hợp phím và các mục macro.
    pub fn validate(&self) -> Result<(), SchemaError> {
        if self.schema_version != CONFIG_SCHEMA_VERSION {
            return Err(SchemaError::UnsupportedSchema {
                found: self.schema_version,
                supported: CONFIG_SCHEMA_VERSION,
            });
        }
        // KeyCombo は構築時に検証済みですが、将来の逆シリアライズ経路でも再確認します。
        // KeyCombo đã được xác thực khi tạo, nhưng vẫn kiểm lại cho đường giải tuần tự hóa sau này.
        KeyCombo::new(self.shortcut.combo.modifiers(), self.shortcut.combo.key())?;
        if self.macros.entries.len() > MAX_MACRO_ENTRIES {
            return Err(SchemaError::TooManyMacros {
                count: self.macros.entries.len(),
                max: MAX_MACRO_ENTRIES,
            });
        }
        for (index, entry) in self.macros.entries.iter().enumerate() {
            let abbreviation_chars = entry.abbreviation.chars().count();
            if abbreviation_chars == 0
                || abbreviation_chars > MAX_MACRO_ABBREVIATION_CHARS
                || entry.abbreviation.trim().is_empty()
                || contains_forbidden_control(&entry.abbreviation)
            {
                return Err(SchemaError::InvalidMacroAbbreviation { index });
            }
            let replacement_chars = entry.replacement.chars().count();
            if replacement_chars > MAX_MACRO_REPLACEMENT_CHARS
                || contains_forbidden_control(&entry.replacement)
            {
                return Err(SchemaError::InvalidMacroReplacement { index });
            }
        }
        if self.custom_method.keys.len() != 10 {
            return Err(SchemaError::InvalidCustomMethodKey { index: 10 });
        }
        for (index, key) in self.custom_method.keys.iter().enumerate() {
            if key.chars().count() > 32 || contains_forbidden_control(key) {
                return Err(SchemaError::InvalidCustomMethodKey { index });
            }
        }
        Ok(())
    }
}
/// 設定解析の結果です。
/// Kết quả phân tích cấu hình.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedConfig {
    /// 解析・検証済みの設定。
    /// Cấu hình đã phân tích và xác thực.
    pub config: AppConfig,
    /// 移行元スキーマバージョン（移行なしなら `None`）。
    /// Phiên bản lược đồ nguồn nếu đã di trú (`None` nếu không).
    pub migrated_from: Option<u32>,
}

fn migrate_legacy_value(mut value: serde_json::Value) -> Result<serde_json::Value, SchemaError> {
    let object = value
        .as_object_mut()
        .ok_or_else(|| SchemaError::InvalidJson("root must be an object".into()))?;
    // v0 の旧フィールド名を現行キーへ移し替えてから既定値で補完します。
    // Đổi tên trường cũ v0 sang khóa hiện hành rồi bù giá trị mặc định.
    if let Some(legacy_lang) = object.remove("lang")
        && !object.contains_key("ui_language")
    {
        object.insert("ui_language".into(), legacy_lang);
    }
    if let Some(legacy_method) = object.remove("method")
        && !object.contains_key("typing_method")
    {
        object.insert("typing_method".into(), legacy_method);
    }
    if let Some(serde_json::Value::Object(mut onboarding)) = object.remove("onboarding")
        && let Some(completed) = onboarding.remove("completed")
        && !object.contains_key("onboarding_completed")
    {
        object.insert("onboarding_completed".into(), completed);
    }
    object.insert(
        "schema_version".into(),
        serde_json::Value::from(CONFIG_SCHEMA_VERSION),
    );
    Ok(value)
}

/// 設定バイト列を解析し、旧スキーマを移行して検証します。
/// Phân tích byte cấu hình, di trú lược đồ cũ và xác thực.
pub fn parse_config_bytes(bytes: &[u8]) -> Result<ParsedConfig, SchemaError> {
    if bytes.len() > MAX_CONFIG_BYTES {
        return Err(SchemaError::TooLarge {
            bytes: bytes.len(),
            max: MAX_CONFIG_BYTES,
        });
    }
    let value: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|error| SchemaError::InvalidJson(error.to_string()))?;
    let object = value
        .as_object()
        .ok_or_else(|| SchemaError::InvalidJson("root must be an object".into()))?;
    let version = match object.get("schema_version") {
        Some(serde_json::Value::Number(number)) => number
            .as_u64()
            .ok_or_else(|| SchemaError::InvalidJson("schema_version must be unsigned".into()))?,
        Some(_) => {
            return Err(SchemaError::InvalidJson(
                "schema_version must be a number".into(),
            ));
        }
        None => 0,
    };
    if version > u64::from(CONFIG_SCHEMA_VERSION) {
        let found = u32::try_from(version).unwrap_or(u32::MAX);
        return Err(SchemaError::UnsupportedSchema {
            found,
            supported: CONFIG_SCHEMA_VERSION,
        });
    }
    let (value, migrated_from) = if version == 0 {
        (migrate_legacy_value(value)?, Some(0))
    } else {
        (value, None)
    };
    let config: AppConfig = serde_json::from_value(value)
        .map_err(|error| SchemaError::InvalidJson(error.to_string()))?;
    config.validate()?;
    Ok(ParsedConfig {
        config,
        migrated_from,
    })
}

/// 設定を整形済み JSON バイト列へ変換します。
/// Chuyển cấu hình thành byte JSON đã định dạng và kiểm kích thước.
pub fn serialize_config(config: &AppConfig) -> Result<Vec<u8>, SchemaError> {
    config.validate()?;
    let mut bytes = serde_json::to_vec_pretty(config)
        .map_err(|error| SchemaError::InvalidJson(error.to_string()))?;
    bytes.push(b'\n');
    if bytes.len() > MAX_CONFIG_BYTES {
        return Err(SchemaError::TooLarge {
            bytes: bytes.len(),
            max: MAX_CONFIG_BYTES,
        });
    }
    Ok(bytes)
}
