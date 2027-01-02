//! 利用者が宣言したキー割り当てと省略入力を C 呼び出し元から読み取ります。
//! Đọc bảng phím và danh sách gõ tắt do người dùng khai báo từ nơi gọi C.

use unikey_core::{CustomMethod, MAX_MACROS, MacroTable};

use crate::error::Status;

/// 10 個の欄それぞれに 32 文字まで許す設定スキーマが収まる上限です。
/// Giới hạn đủ cho mười ô, mỗi ô tối đa 32 ký tự theo lược đồ cấu hình.
const MAX_CUSTOM_KEYS_BYTES: usize = 2048;
/// 1 項目の文字列の最大バイト数です。文字数の上限はコアが検証します。
/// Số byte tối đa của một chuỗi; lõi kiểm tra giới hạn số ký tự.
const MAX_MACRO_BYTES: usize = 1024;

/// 省略入力 1 件です。文字列は呼び出し中だけ参照されます。
/// Một mục gõ tắt. Chuỗi chỉ được đọc trong lúc gọi hàm.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct UnikeyMacro {
    pub(crate) abbreviation: *const u8,
    pub(crate) abbreviation_len: usize,
    pub(crate) replacement: *const u8,
    pub(crate) replacement_len: usize,
}

fn read_text<'a>(ptr: *const u8, len: usize, max: usize) -> Result<&'a str, Status> {
    if len == 0 {
        return Ok("");
    }
    if ptr.is_null() {
        return Err(Status::NullPointer);
    }
    if len > max {
        return Err(Status::InvalidArgument);
    }
    // 安全性: 呼び出し元がこの呼び出しの間有効な len バイトの領域を渡します。
    // An toàn: nơi gọi truyền vùng dài len byte còn hợp lệ trong suốt lần gọi này.
    let bytes = unsafe { core::slice::from_raw_parts(ptr, len) };
    core::str::from_utf8(bytes).map_err(|_| Status::InvalidUnicode)
}

pub(crate) fn read_custom_keys(ptr: *const u8, len: usize) -> Result<CustomMethod, Status> {
    let text = read_text(ptr, len, MAX_CUSTOM_KEYS_BYTES)?;
    CustomMethod::parse(text.split('\n')).map_err(|_| Status::InvalidConfig)
}

pub(crate) fn read_macros(ptr: *const UnikeyMacro, count: usize) -> Result<MacroTable, Status> {
    if count == 0 {
        return Ok(MacroTable::default());
    }
    if ptr.is_null() {
        return Err(Status::NullPointer);
    }
    if count > MAX_MACROS {
        return Err(Status::InvalidConfig);
    }
    // 安全性: 呼び出し元が count 個の初期化済み UnikeyMacro を渡します。
    // An toàn: nơi gọi truyền count phần tử UnikeyMacro đã khởi tạo.
    let raw = unsafe { core::slice::from_raw_parts(ptr, count) };
    let items = raw
        .iter()
        .map(|item| {
            Ok((
                read_text(item.abbreviation, item.abbreviation_len, MAX_MACRO_BYTES)?,
                read_text(item.replacement, item.replacement_len, MAX_MACRO_BYTES)?,
            ))
        })
        .collect::<Result<Vec<_>, Status>>()?;
    MacroTable::new(items).map_err(|_| Status::InvalidConfig)
}
