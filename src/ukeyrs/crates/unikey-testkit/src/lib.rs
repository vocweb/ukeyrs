#![forbid(unsafe_code)]
#![deny(missing_docs)]

//! M1 のテストと計測で共有するコーパス読み込み、ホスト模擬、レポート型です。
//! Bộ nạp bộ chuẩn, mô phỏng chủ phiên và kiểu báo cáo dùng chung cho kiểm thử và đo M1.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde_json::Value;
use sha2::{Digest, Sha256};
use unikey_core::{Charset, KeyInput, Session, TypingConfig, TypingMethod};

/// 生成器が記録した固定 M0 コーパスの入力ハッシュです。
/// Mã băm đầu vào bộ chuẩn M0 đã ghim do bộ sinh ghi.
pub const M0_CORPUS_INPUT_SHA256: &str =
    "b70994577d0fd90c652bc1d6bdf839415e1765f24d36d1665df9a22f20d167f7";
/// 生成器が記録した固定 M0 コーパスの期待出力ハッシュです。
/// Mã băm đầu ra mong đợi bộ chuẩn M0 đã ghim do bộ sinh ghi.
pub const M0_CORPUS_EXPECTED_SHA256: &str =
    "d4e505b70fc594bd05632408c8e23c86110851d1af819c02b005d6e5333a46df";
/// 固定 M0 の異なりケース総数です。
/// Tổng số ca phân biệt M0 đã ghim.
pub const M0_TOTAL_CASES: usize = 1779;
/// 固定 M0 の互換ケース数です。
/// Số ca tương thích M0 đã ghim.
pub const M0_COMPAT_COUNT: usize = 1779;
/// 固定 M0 の意図的差分ケース数です。
/// Số ca khác biệt chủ đích M0 đã ghim.
pub const M0_INTENTIONAL_COUNT: usize = 0;

/// コーパス manifest が要求する固定 M0 のグループ別ケース数です。
/// Số ca từng nhóm M0 đã ghim theo manifest bộ chuẩn.
pub const M0_GROUPS: &[(&str, usize)] = &[
    ("backspace", 20),
    ("case_variants", 60),
    ("coda_sweep", 340),
    ("config_variants", 48),
    ("english_mode", 30),
    ("limits", 28),
    ("matrix_core_telex", 50),
    ("matrix_core_vni", 25),
    ("onset_sweep", 536),
    ("qu_gi_sweep", 120),
    ("repeat_change_remove_tone", 93),
    ("tone_placement_style", 28),
    ("vowel_cluster_sweep", 361),
    ("word_boundary_punctuation", 40),
];

/// ケース実行前に固定されるコーパス分類です。
/// Phân loại bộ chuẩn được cố định trước khi chạy ca.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Classification {
    /// 固定参照オラクルと 100% 一致する必要があります。
    /// Phải khớp bản tham chiếu đã ghim 100%.
    Compat,
    /// 承認済み製品期待と 100% 一致する必要があります。
    /// Phải khớp kỳ vọng sản phẩm đã duyệt 100%.
    Intentional,
}

impl Classification {
    /// レポートと正規ハッシュに使う安定したテキスト名です。
    /// Tên văn bản ổn định dùng trong báo cáo và mã băm chuẩn.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Compat => "compat",
            Self::Intentional => "intentional",
        }
    }
}

/// fixture ケース 1 件から解析した設定です。
/// Các tùy chọn đã phân tích của một ca trong fixture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CaseOptions {
    /// Telex または VNI。
    /// Telex hoặc VNI.
    pub method: TypingMethod,
    /// 新式または旧式の声調配置です。
    /// Đặt thanh kiểu mới hoặc cũ.
    pub modern_style: bool,
    /// 自由な字形入力の有効／無効です。
    /// Bật/tắt gõ dấu linh hoạt.
    pub free_marking: bool,
    /// スペルチェックの有効／無効です。
    /// Bật/tắt kiểm chính tả.
    pub spell_check: bool,
    /// 自動復元フラグです。
    /// Cờ tự khôi phục.
    pub auto_restore: bool,
    /// ベトナム語モードフラグです。
    /// Cờ chế độ Việt.
    pub viet_key: bool,
    /// 出力文字集合です。
    /// Bảng mã đầu ra.
    pub charset: Charset,
}

impl CaseOptions {
    fn to_config(self) -> TypingConfig {
        TypingConfig {
            method: self.method,
            modern_style: self.modern_style,
            free_marking: self.free_marking,
            spell_check: self.spell_check,
            auto_restore: self.auto_restore,
            viet_key: self.viet_key,
            charset: self.charset,
        }
    }
}

/// コーパスケース内のキー 1 トークンです。
/// Một phím trong ca bộ chuẩn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyToken {
    /// 文字キーです。
    /// Phím ký tự.
    Char(char),
    /// Backspace キーです。
    /// Phím Backspace.
    Backspace,
}

/// 手順と最終期待値を持つ fixture ケース 1 件です。
/// Một ca fixture kèm các bước và kết quả cuối mong đợi.
#[derive(Debug, Clone)]
pub struct CorpusCase {
    /// 安定したケース識別子です。
    /// Định danh ổn định của ca.
    pub id: String,
    /// 生成器のグループ名です。
    /// Tên nhóm do bộ sinh tạo.
    pub group: String,
    /// 正規ハッシュに使う入力方式文字列です。
    /// Chuỗi kiểu gõ dùng khi băm chuẩn.
    pub method_text: String,
    /// 解析済み設定です。
    /// Tùy chọn đã phân tích.
    pub options: CaseOptions,
    /// キートークン列です。
    /// Danh sách phím.
    pub keys: Vec<KeyToken>,
    /// 実行前に固定された分類です。
    /// Phân loại đã cố định trước khi chạy.
    pub classification: Classification,
    /// 期待される最終 NFC テキストです。
    /// Văn bản NFC cuối mong đợi.
    pub expected: String,
    /// 期待される空でない手順スナップショットです。
    /// Các ảnh chụp bước khác rỗng mong đợi.
    pub steps: Vec<String>,
}

/// 宣言済みと計算済みハッシュを持つ読み込み済みコーパスです。
/// Bộ chuẩn đã nạp kèm mã băm khai báo và mã băm tính được.
#[derive(Debug, Clone)]
pub struct Corpus {
    /// fixture のスキーマバージョンです。
    /// Phiên bản lược đồ từ fixture.
    pub schema_version: u32,
    /// 宣言されたケース数です。
    /// Số ca khai báo.
    pub total_cases: usize,
    /// 宣言された互換ケース数です。
    /// Số ca tương thích khai báo.
    pub compat_count: usize,
    /// 宣言された意図的差分ケース数です。
    /// Số ca khác biệt chủ đích khai báo.
    pub intentional_count: usize,
    /// 宣言された入力ハッシュです。
    /// Mã băm đầu vào khai báo.
    pub input_sha256: String,
    /// 宣言された期待ハッシュです。
    /// Mã băm kết quả mong đợi khai báo.
    pub expected_sha256: String,
    /// 解析済みの全ケースです。
    /// Toàn bộ ca đã phân tích.
    pub cases: Vec<CorpusCase>,
    /// グループ名別の件数です。
    /// Số ca theo tên nhóm.
    pub by_group: BTreeMap<String, usize>,
    /// 入力方式名別の件数です。
    /// Số ca theo tên kiểu gõ.
    pub by_method: BTreeMap<String, usize>,
}

/// 失敗ケース 1 件の説明です。
/// Giải thích một ca thất bại.
#[derive(Debug, Clone)]
pub struct FailedCase {
    /// ケース識別子です。
    /// Định danh ca.
    pub id: String,
    /// 分類です。
    /// Phân loại.
    pub classification: Classification,
    /// 期待される最終テキストです。
    /// Văn bản cuối mong đợi.
    pub expected: String,
    /// 実際の最終テキストです。
    /// Văn bản cuối thực tế.
    pub actual: String,
    /// 最初に不一致になった手順インデックス（存在する場合）。
    /// Chỉ số bước sai đầu tiên, nếu có.
    pub step_index: Option<usize>,
    /// そのインデックスの期待手順テキストです。
    /// Văn bản bước mong đợi tại chỉ số đó.
    pub expected_step: Option<String>,
    /// そのインデックスの実手順テキストです。
    /// Văn bản bước thực tế tại chỉ số đó.
    pub actual_step: Option<String>,
}

/// 互換と意図的差分の二集合の合格数です。
/// Số ca đạt cho hai tập tương thích và khác biệt chủ đích.
#[derive(Debug, Clone, Copy, Default)]
pub struct SetReport {
    /// この集合の分母です。
    /// Mẫu số của tập này.
    pub total: usize,
    /// 合格ケース数です。
    /// Số ca đạt.
    pub passed: usize,
    /// 失敗ケース数です。
    /// Số ca không đạt.
    pub failed: usize,
    /// 合格率。分母が 0 の場合は `None` です。
    /// Tỷ lệ đạt; `None` khi mẫu số bằng không.
    pub ratio: Option<f64>,
}

/// グループ別統計です。
/// Thống kê theo từng nhóm.
#[derive(Debug, Clone, Copy, Default)]
pub struct GroupReport {
    /// グループ内の総ケース数です。
    /// Tổng số ca trong nhóm.
    pub total: usize,
    /// グループ内の合格ケース数です。
    /// Số ca đạt trong nhóm.
    pub passed: usize,
    /// グループ内の互換ケース数です。
    /// Số ca tương thích trong nhóm.
    pub compat: usize,
    /// グループ内の互換合格ケース数です。
    /// Số ca tương thích đạt trong nhóm.
    pub compat_passed: usize,
    /// グループ内の意図的差分ケース数です。
    /// Số ca khác biệt chủ đích trong nhóm.
    pub intentional: usize,
    /// グループ内の意図的差分合格ケース数です。
    /// Số ca khác biệt chủ đích đạt trong nhóm.
    pub intentional_passed: usize,
}

/// コーパス全体の golden レポートです。
/// Báo cáo đối chiếu đầy đủ trên một bộ chuẩn.
#[derive(Debug, Clone)]
pub struct GoldenReport {
    /// 実際に計算したコーパス入力ハッシュです。
    /// Mã băm đầu vào bộ chuẩn thực tế đã tính.
    pub corpus_input_sha256: String,
    /// 実際に計算したコーパス期待ハッシュです。
    /// Mã băm kết quả mong đợi thực tế đã tính.
    pub corpus_expected_sha256: String,
    /// 異なりケース総数です。
    /// Tổng số ca phân biệt.
    pub total_cases: usize,
    /// 互換集合レポートです。
    /// Báo cáo tập tương thích.
    pub compat: SetReport,
    /// 意図的差分集合レポートです。
    /// Báo cáo tập khác biệt chủ đích.
    pub intentional: SetReport,
    /// グループ別内訳です。
    /// Phân rã theo nhóm.
    pub by_group: BTreeMap<String, GroupReport>,
    /// 入力方式別件数です。
    /// Số ca theo kiểu gõ.
    pub by_method: BTreeMap<String, usize>,
    /// 比較した手順スナップショット数です。
    /// Số ảnh chụp bước đã so.
    pub steps_checked: usize,
    /// 実行したキーイベント数です。
    /// Số sự kiện phím đã chạy.
    pub keys_executed: usize,
    /// 失敗ケース（全合格時は空）。
    /// Các ca thất bại (rỗng khi đạt toàn bộ).
    pub failed_cases: Vec<FailedCase>,
}

impl GoldenReport {
    /// 両集合が 100% 一致し失敗ケースがないか。
    /// Hai tập có khớp 100% và không ca nào lỗi không.
    #[must_use]
    pub fn is_success(&self) -> bool {
        self.compat.failed == 0 && self.intentional.failed == 0
    }
}

/// 新しいセッションと決定論的ホスト模擬でキー列を実行します。
/// Chạy chuỗi phím qua phiên mới kèm mô phỏng chủ phiên tất định.
#[must_use]
pub fn run_tokens(config: TypingConfig, keys: &[KeyToken]) -> (Vec<String>, String) {
    let mut session = Session::new(config);
    let mut committed = String::new();
    let mut steps = Vec::new();
    let mut visible = String::new();
    for key in keys {
        match key {
            KeyToken::Backspace => {
                let outcome = session.process_key(KeyInput::Backspace);
                if outcome.consumed {
                    visible.clear();
                    visible.push_str(&committed);
                    visible.push_str(outcome.text);
                } else {
                    let _ = committed.pop();
                    visible.clear();
                    visible.push_str(&committed);
                }
            }
            KeyToken::Char(ch) => {
                let outcome = session.process_key(KeyInput::Char(*ch));
                if outcome.finalize {
                    if outcome.consumed {
                        committed.push_str(outcome.text);
                    } else {
                        committed.push_str(outcome.text);
                        if outcome.pass_through && !matches!(ch, '\n' | '\r') {
                            committed.push(*ch);
                        }
                    }
                    visible.clear();
                    visible.push_str(&committed);
                } else if outcome.consumed {
                    visible.clear();
                    visible.push_str(&committed);
                    visible.push_str(outcome.text);
                } else if outcome.pass_through {
                    if !matches!(ch, '\n' | '\r') {
                        committed.push(*ch);
                    }
                    visible.clear();
                    visible.push_str(&committed);
                } else {
                    visible.clear();
                    visible.push_str(&committed);
                    visible.push_str(outcome.text);
                }
            }
        }
        // 固定参照出力は空スナップショットを除外します（t+BS の後など）。
        // Bản xuất tham chiếu đã đóng băng lọc ảnh chụp rỗng (ví dụ sau t+BS).
        if !visible.is_empty() {
            steps.push(visible.clone());
        }
    }
    (steps, visible)
}

/// コーパスケース 1 件をホスト模擬付きコアセッションで実行します。
/// Chạy một ca bộ chuẩn qua phiên lõi kèm mô phỏng chủ phiên.
#[must_use]
pub fn run_case(case: &CorpusCase) -> (Vec<String>, String) {
    run_tokens(case.options.to_config(), &case.keys)
}

/// 全ケースを実行して二集合 golden レポートを作ります。
/// Chạy toàn bộ ca và tạo báo cáo đối chiếu hai tập.
#[must_use]
pub fn run_corpus(corpus: &Corpus) -> GoldenReport {
    let mut compat = SetReport::default();
    let mut intentional = SetReport::default();
    let mut by_group: BTreeMap<String, GroupReport> = BTreeMap::new();
    let mut failed_cases = Vec::new();
    let mut steps_checked = 0_usize;
    let mut keys_executed = 0_usize;
    for case in &corpus.cases {
        let (steps, actual) = run_case(case);
        keys_executed += case.keys.len();
        let group = by_group.entry(case.group.clone()).or_default();
        group.total += 1;
        match case.classification {
            Classification::Compat => {
                compat.total += 1;
                group.compat += 1;
            }
            Classification::Intentional => {
                intentional.total += 1;
                group.intentional += 1;
            }
        }
        let mut step_mismatch = None;
        for (index, expected_step) in case.steps.iter().enumerate() {
            steps_checked += 1;
            let actual_step = steps.get(index);
            if actual_step != Some(expected_step) {
                step_mismatch = Some((index, expected_step.clone(), actual_step.cloned()));
                break;
            }
        }
        if step_mismatch.is_none() && steps.len() != case.steps.len() {
            let index = case.steps.len().min(steps.len());
            step_mismatch = Some((
                index,
                case.steps.get(index).cloned().unwrap_or_default(),
                steps.get(index).cloned(),
            ));
        }
        let passed = step_mismatch.is_none() && actual == case.expected;
        if passed {
            group.passed += 1;
            match case.classification {
                Classification::Compat => {
                    compat.passed += 1;
                    group.compat_passed += 1;
                }
                Classification::Intentional => {
                    intentional.passed += 1;
                    group.intentional_passed += 1;
                }
            }
        } else {
            match case.classification {
                Classification::Compat => compat.failed += 1,
                Classification::Intentional => intentional.failed += 1,
            }
            failed_cases.push(FailedCase {
                id: case.id.clone(),
                classification: case.classification,
                expected: case.expected.clone(),
                actual,
                step_index: step_mismatch.as_ref().map(|item| item.0),
                expected_step: step_mismatch.as_ref().map(|item| item.1.clone()),
                actual_step: step_mismatch.and_then(|item| item.2),
            });
        }
    }
    compat.ratio = if compat.total == 0 {
        None
    } else {
        Some(compat.passed as f64 / compat.total as f64)
    };
    intentional.ratio = if intentional.total == 0 {
        None
    } else {
        Some(intentional.passed as f64 / intentional.total as f64)
    };
    GoldenReport {
        corpus_input_sha256: compute_input_hash(&corpus.cases),
        corpus_expected_sha256: compute_expected_hash(&corpus.cases),
        total_cases: corpus.cases.len(),
        compat,
        intentional,
        by_group,
        by_method: corpus.by_method.clone(),
        steps_checked,
        keys_executed,
        failed_cases,
    }
}

fn sha256_hex(text: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(text.as_bytes());
    let digest = hasher.finalize();
    let mut out = String::with_capacity(64);
    for byte in digest {
        use core::fmt::Write as _;
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

fn push_json_string(out: &mut String, value: &str) {
    out.push('"');
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => {
                use core::fmt::Write as _;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

/// 生成器と同じく正規 M0 入力ハッシュを計算します。
/// Tính mã băm chuẩn đầu vào M0 đúng như bộ sinh thực hiện.
#[must_use]
pub fn compute_input_hash(cases: &[CorpusCase]) -> String {
    let mut out = String::from("[");
    for (index, case) in cases.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str("{\"classification\":");
        push_json_string(&mut out, case.classification.as_str());
        out.push_str(",\"group\":");
        push_json_string(&mut out, &case.group);
        out.push_str(",\"id\":");
        push_json_string(&mut out, &case.id);
        out.push_str(",\"keys\":[");
        for (key_index, key) in case.keys.iter().enumerate() {
            if key_index > 0 {
                out.push(',');
            }
            match key {
                KeyToken::Backspace => push_json_string(&mut out, "BS"),
                KeyToken::Char(ch) => {
                    let mut buf = [0_u8; 4];
                    push_json_string(&mut out, ch.encode_utf8(&mut buf));
                }
            }
        }
        out.push_str("],\"method\":");
        push_json_string(&mut out, &case.method_text);
        out.push_str(",\"options\":{\"auto_restore\":");
        out.push_str(if case.options.auto_restore {
            "true"
        } else {
            "false"
        });
        out.push_str(",\"charset\":\"utf8\",\"free_marking\":");
        out.push_str(if case.options.free_marking {
            "true"
        } else {
            "false"
        });
        out.push_str(",\"modern_style\":");
        out.push_str(if case.options.modern_style {
            "true"
        } else {
            "false"
        });
        out.push_str(",\"spell_check\":");
        out.push_str(if case.options.spell_check {
            "true"
        } else {
            "false"
        });
        out.push_str(",\"viet_key\":");
        out.push_str(if case.options.viet_key {
            "true"
        } else {
            "false"
        });
        out.push_str("}}");
    }
    out.push(']');
    sha256_hex(&out)
}

/// 生成器と同じく正規 M0 期待／手順ハッシュを計算します。
/// Tính mã băm chuẩn kết quả/bước M0 đúng như bộ sinh thực hiện.
#[must_use]
pub fn compute_expected_hash(cases: &[CorpusCase]) -> String {
    let mut out = String::from("[");
    for (index, case) in cases.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str("{\"expected\":");
        push_json_string(&mut out, &case.expected);
        out.push_str(",\"id\":");
        push_json_string(&mut out, &case.id);
        out.push_str(",\"steps\":[");
        for (step_index, step) in case.steps.iter().enumerate() {
            if step_index > 0 {
                out.push(',');
            }
            push_json_string(&mut out, step);
        }
        out.push_str("]}");
    }
    out.push(']');
    sha256_hex(&out)
}

fn get_u64(value: &Value, key: &str) -> Result<u64, String> {
    value
        .get(key)
        .and_then(Value::as_u64)
        .ok_or_else(|| format!("missing or invalid integer field `{key}`"))
}

fn get_str<'a>(value: &'a Value, key: &str) -> Result<&'a str, String> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing or invalid string field `{key}`"))
}

fn get_bool(value: &Value, key: &str) -> Result<bool, String> {
    value
        .get(key)
        .and_then(Value::as_bool)
        .ok_or_else(|| format!("missing or invalid bool field `{key}`"))
}

/// fixture JSON を読み込み、宣言された manifest ハッシュ／件数を検証します。
/// Nạp tệp fixture JSON và kiểm tra manifest mã băm/số ca đã khai báo.
pub fn load_fixture(path: &Path) -> Result<Corpus, String> {
    let text = fs::read_to_string(path).map_err(|err| format!("read {}: {err}", path.display()))?;
    let root: Value =
        serde_json::from_str(&text).map_err(|err| format!("parse {}: {err}", path.display()))?;
    let schema_version = u32::try_from(get_u64(&root, "schema_version")?)
        .map_err(|_| "schema_version out of range".to_string())?;
    let cases_value = root
        .get("cases")
        .and_then(Value::as_array)
        .ok_or_else(|| "fixture missing cases array".to_string())?;
    let mut cases = Vec::with_capacity(cases_value.len());
    let mut by_group: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_method: BTreeMap<String, usize> = BTreeMap::new();
    for (index, item) in cases_value.iter().enumerate() {
        let id = get_str(item, "id")?.to_string();
        let group = get_str(item, "group")?.to_string();
        let method_text = get_str(item, "method")?.to_string();
        let method = match method_text.as_str() {
            "telex" => TypingMethod::Telex,
            "vni" => TypingMethod::Vni,
            other => return Err(format!("case {index} `{id}` has unknown method `{other}`")),
        };
        let options_value = item
            .get("options")
            .ok_or_else(|| format!("case {index} `{id}` missing options"))?;
        let charset_text = get_str(options_value, "charset")?;
        if charset_text != "utf8" {
            return Err(format!(
                "case {index} `{id}` has unsupported charset `{charset_text}`"
            ));
        }
        let options = CaseOptions {
            method,
            modern_style: get_bool(options_value, "modern_style")?,
            free_marking: get_bool(options_value, "free_marking")?,
            spell_check: get_bool(options_value, "spell_check")?,
            auto_restore: get_bool(options_value, "auto_restore")?,
            viet_key: get_bool(options_value, "viet_key")?,
            charset: Charset::Utf8Nfc,
        };
        let keys_value = item
            .get("keys")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("case {index} `{id}` missing keys"))?;
        let mut keys = Vec::with_capacity(keys_value.len());
        for key_value in keys_value {
            let key_str = key_value
                .as_str()
                .ok_or_else(|| format!("case `{id}` key is not a string"))?;
            if key_str == "BS" {
                keys.push(KeyToken::Backspace);
            } else {
                let mut chars = key_str.chars();
                let Some(ch) = chars.next() else {
                    return Err(format!("case `{id}` has empty key token"));
                };
                if chars.next().is_some() {
                    return Err(format!("case `{id}` key token `{key_str}` is not one char"));
                }
                keys.push(KeyToken::Char(ch));
            }
        }
        let classification_text = item
            .get("classification")
            .or_else(|| item.get("set"))
            .and_then(Value::as_str)
            .ok_or_else(|| format!("case `{id}` missing classification/set"))?;
        let classification = match classification_text {
            "compat" => Classification::Compat,
            "intentional" => Classification::Intentional,
            other => {
                return Err(format!("case `{id}` has unknown classification `{other}`"));
            }
        };
        let expected = item
            .get("expected")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("case `{id}` missing expected text"))?
            .to_string();
        let steps_value = item
            .get("steps")
            .and_then(Value::as_array)
            .ok_or_else(|| format!("case `{id}` missing steps"))?;
        let mut steps = Vec::with_capacity(steps_value.len());
        for step in steps_value {
            let step_str = step
                .as_str()
                .ok_or_else(|| format!("case `{id}` step is not a string"))?;
            steps.push(step_str.to_string());
        }
        *by_group.entry(group.clone()).or_insert(0) += 1;
        *by_method.entry(method_text.clone()).or_insert(0) += 1;
        cases.push(CorpusCase {
            id,
            group,
            method_text,
            options,
            keys,
            classification,
            expected,
            steps,
        });
    }
    let total_cases = usize::try_from(get_u64(&root, "total_cases").unwrap_or(cases.len() as u64))
        .unwrap_or(cases.len());
    let compat_count = usize::try_from(get_u64(&root, "compat_count")?)
        .map_err(|_| "compat_count out of range".to_string())?;
    let intentional_count = usize::try_from(get_u64(&root, "intentional_count")?)
        .map_err(|_| "intentional_count out of range".to_string())?;
    let input_sha256 = root
        .get("corpus_input_sha256")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let expected_sha256 = root
        .get("corpus_expected_sha256")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let corpus = Corpus {
        schema_version,
        total_cases,
        compat_count,
        intentional_count,
        input_sha256,
        expected_sha256,
        cases,
        by_group,
        by_method,
    };
    validate_corpus(&corpus)?;
    Ok(corpus)
}

/// 最小規模、異なり性、分類、宣言ハッシュを検証します。
/// Kiểm tra kích thước tối thiểu, tính phân biệt, phân loại và mã băm khai báo.
pub fn validate_corpus(corpus: &Corpus) -> Result<(), String> {
    if corpus.schema_version != 1 {
        return Err(format!(
            "unsupported corpus schema version {}",
            corpus.schema_version
        ));
    }
    if corpus.cases.len() < 1000 {
        return Err(format!(
            "corpus has {} cases; at least 1000 distinct cases are required",
            corpus.cases.len()
        ));
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut compat = 0_usize;
    let mut intentional = 0_usize;
    for case in &corpus.cases {
        if !seen.insert(&case.id) {
            return Err(format!("duplicate case id `{}`", case.id));
        }
        match case.classification {
            Classification::Compat => compat += 1,
            Classification::Intentional => intentional += 1,
        }
    }
    if corpus.total_cases != corpus.cases.len() {
        return Err(format!(
            "declared total_cases {} != parsed {}",
            corpus.total_cases,
            corpus.cases.len()
        ));
    }
    if corpus.compat_count != compat || corpus.intentional_count != intentional {
        return Err(format!(
            "declared classification counts ({}/{}) != parsed ({}/{})",
            corpus.compat_count, corpus.intentional_count, compat, intentional
        ));
    }
    let input_hash = compute_input_hash(&corpus.cases);
    if corpus.input_sha256 != input_hash {
        return Err(format!(
            "corpus_input_sha256 mismatch: declared {} computed {}",
            corpus.input_sha256, input_hash
        ));
    }
    let expected_hash = compute_expected_hash(&corpus.cases);
    if corpus.expected_sha256 != expected_hash {
        return Err(format!(
            "corpus_expected_sha256 mismatch: declared {} computed {}",
            corpus.expected_sha256, expected_hash
        ));
    }
    Ok(())
}

/// 読み込み済みコーパスに対し固定 M0 manifest（件数、グループ、ハッシュ）を検証します。
/// Kiểm tra manifest M0 đã ghim (số ca, nhóm, mã băm) với bộ chuẩn đã nạp.
pub fn verify_m0_manifest(corpus: &Corpus) -> Result<(), String> {
    validate_corpus(corpus)?;
    if corpus.cases.len() != M0_TOTAL_CASES {
        return Err(format!(
            "M0 total cases {} != pinned {}",
            corpus.cases.len(),
            M0_TOTAL_CASES
        ));
    }
    if corpus.compat_count != M0_COMPAT_COUNT || corpus.intentional_count != M0_INTENTIONAL_COUNT {
        return Err(format!(
            "M0 classification counts {} / {} != pinned {} / {}",
            corpus.compat_count, corpus.intentional_count, M0_COMPAT_COUNT, M0_INTENTIONAL_COUNT
        ));
    }
    if corpus.input_sha256 != M0_CORPUS_INPUT_SHA256 {
        return Err("M0 input hash does not match pinned manifest".to_string());
    }
    if corpus.expected_sha256 != M0_CORPUS_EXPECTED_SHA256 {
        return Err("M0 expected hash does not match pinned manifest".to_string());
    }
    for (group, expected) in M0_GROUPS {
        let actual = corpus.by_group.get(*group).copied().unwrap_or(0);
        if actual != *expected {
            return Err(format!(
                "M0 group `{group}` has {actual} cases; pinned manifest expects {expected}"
            ));
        }
    }
    if corpus.by_group.len() != M0_GROUPS.len() {
        return Err("M0 corpus has unexpected extra groups".to_string());
    }
    Ok(())
}

/// ディレクトリ内で最上位に cases 配列を持つ fixture JSON をすべて読み込みます。
/// Nạp mọi tệp fixture JSON trong thư mục có mảng cases trong gốc.
pub fn load_fixtures_dir(dir: &Path) -> Result<Vec<Corpus>, String> {
    let entries = fs::read_dir(dir).map_err(|err| format!("read dir {}: {err}", dir.display()))?;
    let mut files = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|err| format!("read dir entry: {err}"))?;
        let path = entry.path();
        if path.is_file() && path.extension().and_then(|ext| ext.to_str()) == Some("json") {
            files.push(path);
        }
    }
    files.sort();
    let mut corpora = Vec::new();
    for path in files {
        let text =
            fs::read_to_string(&path).map_err(|err| format!("read {}: {err}", path.display()))?;
        let value: Value = serde_json::from_str(&text)
            .map_err(|err| format!("parse {}: {err}", path.display()))?;
        if value.get("cases").and_then(Value::as_array).is_some() {
            corpora.push(load_fixture(&path)?);
        }
    }
    if corpora.is_empty() {
        return Err(format!(
            "no corpus fixture files with cases found in {}",
            dir.display()
        ));
    }
    Ok(corpora)
}

/// 証跡ファイル用に golden レポートを JSON へ直列化します。
/// Chuyển báo cáo đối chiếu thành JSON cho tệp bằng chứng.
#[must_use]
pub fn report_to_json(report: &GoldenReport) -> Value {
    let ratio_value = |ratio: Option<f64>| match ratio {
        Some(value) => Value::from(value),
        None => Value::Null,
    };
    let mut groups = serde_json::Map::new();
    for (name, group) in &report.by_group {
        groups.insert(
            name.clone(),
            serde_json::json!({
                "total": group.total,
                "passed": group.passed,
                "compat": group.compat,
                "compat_passed": group.compat_passed,
                "intentional": group.intentional,
                "intentional_passed": group.intentional_passed,
            }),
        );
    }
    let methods: serde_json::Map<String, Value> = report
        .by_method
        .iter()
        .map(|(name, count)| (name.clone(), Value::from(*count)))
        .collect();
    let failed: Vec<Value> = report
        .failed_cases
        .iter()
        .map(|item| {
            serde_json::json!({
                "id": item.id,
                "classification": item.classification.as_str(),
                "expected": item.expected,
                "actual": item.actual,
                "step_index": item.step_index,
                "expected_step": item.expected_step,
                "actual_step": item.actual_step,
            })
        })
        .collect();
    serde_json::json!({
        "corpus_input_sha256": report.corpus_input_sha256,
        "corpus_expected_sha256": report.corpus_expected_sha256,
        "total_cases": report.total_cases,
        "compat": {
            "total": report.compat.total,
            "passed": report.compat.passed,
            "failed": report.compat.failed,
            "ratio": ratio_value(report.compat.ratio),
        },
        "intentional": {
            "total": report.intentional.total,
            "passed": report.intentional.passed,
            "failed": report.intentional.failed,
            "ratio": ratio_value(report.intentional.ratio),
        },
        "by_group": Value::Object(groups),
        "by_method": Value::Object(methods),
        "steps_checked": report.steps_checked,
        "keys_executed": report.keys_executed,
        "failed_cases": failed,
    })
}
