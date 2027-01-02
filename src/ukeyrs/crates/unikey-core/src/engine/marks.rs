//! VIQR と利用者定義方式が共有する「キー → 記号」の対応表です。
//! Bảng ánh xạ phím sang dấu dùng chung cho VIQR và kiểu gõ tự định nghĩa.

use crate::types::{Shape, Tone};

/// 利用者定義方式が割り当てる記号の数です。
/// Số dấu mà kiểu gõ tự định nghĩa phải gán.
pub const CUSTOM_MARKS: usize = 10;

const MAX_BINDINGS: usize = 32;

/// 1 つのキーが要求する操作です。
/// Thao tác mà một phím yêu cầu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    Tone(Tone),
    Shape(Shape),
    Clear,
}

/// 設定欄と同じ順序です。
/// Cùng thứ tự với các ô trong cửa sổ cấu hình.
const MARKS: [Mark; CUSTOM_MARKS] = [
    Mark::Tone(Tone::Acute),
    Mark::Tone(Tone::Grave),
    Mark::Tone(Tone::Hook),
    Mark::Tone(Tone::Tilde),
    Mark::Tone(Tone::Dot),
    Mark::Shape(Shape::Circ),
    Mark::Shape(Shape::Horn),
    Mark::Shape(Shape::Breve),
    Mark::Shape(Shape::Stroke),
    Mark::Clear,
];

/// 利用者定義方式が拒否された理由です。
/// Lý do kiểu gõ tự định nghĩa bị từ chối.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomMethodError {
    /// 記号の数が `CUSTOM_MARKS` と一致しません。
    /// Số dấu không bằng `CUSTOM_MARKS`.
    WrongCount,
    /// キー表記が不正です。
    /// Cách ghi phím không hợp lệ.
    InvalidKey {
        /// 記号の番号。
        /// Chỉ số dấu.
        index: usize,
    },
    /// 同じキーが別の記号に割り当て済みです。
    /// Phím đã được gán cho dấu khác.
    Conflict {
        /// 後から割り当てた記号の番号。
        /// Chỉ số dấu được gán sau.
        index: usize,
    },
}

/// `aa` のように直前の文字を指定する割り当ては `base` を持ちます。
/// Cách gán kèm chữ gốc như `aa` có trường `base`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Binding {
    key: u8,
    base: Option<u8>,
    mark: Mark,
}

/// 検証済みの利用者定義入力方式です。
/// Kiểu gõ tự định nghĩa đã kiểm tra.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CustomMethod {
    bindings: [Option<Binding>; MAX_BINDINGS],
}

impl CustomMethod {
    /// 10 個のキー欄を解析します。各欄は空白区切りで、`w` のような 1 キーか `aa` のような「文字＋キー」です。空欄は未割り当てです。
    /// Phân tích mười ô phím. Mỗi ô gồm các mục cách nhau bằng khoảng trắng: một phím như `w` hoặc chữ gốc kèm phím như `aa`. Ô rỗng nghĩa là không gán.
    pub fn parse<'a>(fields: impl IntoIterator<Item = &'a str>) -> Result<Self, CustomMethodError> {
        let mut bindings: [Option<Binding>; MAX_BINDINGS] = [None; MAX_BINDINGS];
        let mut len = 0;
        let mut count = 0;
        for (index, field) in fields.into_iter().enumerate() {
            let Some(mark) = MARKS.get(index).copied() else {
                return Err(CustomMethodError::WrongCount);
            };
            count += 1;
            for token in field.split_whitespace() {
                let invalid = CustomMethodError::InvalidKey { index };
                let binding = parse_token(token, mark).ok_or(invalid)?;
                for other in bindings.iter().flatten() {
                    if *other == binding {
                        return Err(invalid);
                    }
                    if other.key == binding.key
                        && other.base == binding.base
                        && !may_share(other.mark, mark)
                    {
                        return Err(CustomMethodError::Conflict { index });
                    }
                }
                *bindings.get_mut(len).ok_or(invalid)? = Some(binding);
                len += 1;
            }
        }
        if count != CUSTOM_MARKS {
            return Err(CustomMethodError::WrongCount);
        }
        Ok(Self { bindings })
    }

    /// VIQR（RFC 1456）の記号です。
    /// Các dấu của VIQR (RFC 1456).
    pub(crate) const VIQR: Self = {
        let mut bindings = [None; MAX_BINDINGS];
        let keys = [
            (b'\'', Mark::Tone(Tone::Acute)),
            (b'`', Mark::Tone(Tone::Grave)),
            (b'?', Mark::Tone(Tone::Hook)),
            (b'~', Mark::Tone(Tone::Tilde)),
            (b'.', Mark::Tone(Tone::Dot)),
            (b'^', Mark::Shape(Shape::Circ)),
            (b'+', Mark::Shape(Shape::Horn)),
            (b'*', Mark::Shape(Shape::Horn)),
            (b'(', Mark::Shape(Shape::Breve)),
            (b'd', Mark::Shape(Shape::Stroke)),
        ];
        let mut index = 0;
        while index < keys.len() {
            bindings[index] = Some(Binding {
                key: keys[index].0,
                base: None,
                mark: keys[index].1,
            });
            index += 1;
        }
        Self { bindings }
    };

    /// キーに対応する記号を、文字指定付きの割り当てから順に返します。
    /// Trả các dấu ứng với phím, ưu tiên cách gán có chỉ định chữ gốc.
    pub(crate) fn marks(&self, key: u8) -> impl Iterator<Item = (Mark, Option<u8>)> + '_ {
        let of = move |specific: bool| {
            self.bindings
                .iter()
                .flatten()
                .filter(move |b| b.key == key && b.base.is_some() == specific)
                .map(|b| (b.mark, b.base))
        };
        of(true).chain(of(false))
    }
}

impl Default for CustomMethod {
    /// 設定がまだ渡されていない間は記号を割り当てません。
    /// Chưa nhận cấu hình thì không gán dấu nào.
    fn default() -> Self {
        Self {
            bindings: [None; MAX_BINDINGS],
        }
    }
}

/// ホーンとブリーフは対象の母音が異なるため、同じキーを共有できます。
/// Móc và trăng áp vào nguyên âm khác nhau nên được dùng chung phím.
const fn may_share(a: Mark, b: Mark) -> bool {
    matches!(
        (a, b),
        (Mark::Shape(Shape::Horn), Mark::Shape(Shape::Breve))
            | (Mark::Shape(Shape::Breve), Mark::Shape(Shape::Horn))
    )
}

fn parse_token(token: &str, mark: Mark) -> Option<Binding> {
    let (base, key) = match *token.as_bytes() {
        [key] => (None, key),
        [base, key] => (Some(base.to_ascii_lowercase()), key),
        _ => return None,
    };
    if !key.is_ascii_graphic() {
        return None;
    }
    if let Some(base) = base {
        let allowed: &[u8] = match mark {
            Mark::Shape(Shape::Circ) => b"aeo",
            Mark::Shape(Shape::Horn) => b"ou",
            Mark::Shape(Shape::Breve) => b"a",
            Mark::Shape(Shape::Stroke) => b"d",
            _ => b"",
        };
        if !allowed.contains(&base) {
            return None;
        }
    }
    Some(Binding {
        key: key.to_ascii_lowercase(),
        base,
        mark,
    })
}
