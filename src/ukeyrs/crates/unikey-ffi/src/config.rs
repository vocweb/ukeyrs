//! C ABI のバージョン付き設定レイアウトと検証です。
//! Bố cục và kiểm tra cấu hình có phiên bản cho C ABI.

use unikey_core::{CONFIG_SCHEMA_VERSION, TypingConfig};

use crate::error::Status;

/// C ABI 設定的なレイアウトで、C ヘッダーと共有します。
/// Bố cục cấu hình C ABI dùng chung với header C.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnikeyConfig {
    pub(crate) struct_size: u32,
    pub(crate) schema_version: u32,
    pub(crate) method: u32,
    pub(crate) modern_style: u32,
    pub(crate) free_marking: u32,
    pub(crate) spell_check: u32,
    pub(crate) auto_restore: u32,
    pub(crate) viet_key: u32,
    pub(crate) charset: u32,
    pub(crate) revision: u32,
}

/// 呼び出し元世代タグ付きのバージョン付き設定スナップショットです。
/// Ảnh chụp cấu hình có phiên bản kèm thẻ thế hệ của nơi gọi.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnikeyConfigSnapshot {
    pub(crate) struct_size: u32,
    pub(crate) schema_version: u32,
    pub(crate) generation: u32,
    pub(crate) config: UnikeyConfig,
}

/// `UnikeyConfig` の期待レイアウトサイズ（バイト）です。
/// Kích thước bố cục mong đợi của `UnikeyConfig` tính bằng byte.
pub(crate) const CONFIG_SIZE: u32 = core::mem::size_of::<UnikeyConfig>() as u32;
/// `UnikeyConfigSnapshot` の期待レイアウトサイズ（バイト）です。
/// Kích thước bố cục mong đợi của `UnikeyConfigSnapshot` tính bằng byte.
pub(crate) const CONFIG_SNAPSHOT_SIZE: u32 = core::mem::size_of::<UnikeyConfigSnapshot>() as u32;

impl UnikeyConfig {
    /// コア設定から正規の ABI 設定を構築します。
    /// Tạo cấu hình ABI chuẩn từ cấu hình lõi.
    #[must_use]
    pub(crate) fn from_core(config: TypingConfig, revision: u32) -> Self {
        Self {
            struct_size: CONFIG_SIZE,
            schema_version: CONFIG_SCHEMA_VERSION,
            method: config.method.as_abi(),
            modern_style: u32::from(config.modern_style),
            free_marking: u32::from(config.free_marking),
            spell_check: u32::from(config.spell_check),
            auto_restore: u32::from(config.auto_restore),
            viet_key: u32::from(config.viet_key),
            charset: config.charset.as_abi(),
            revision,
        }
    }

    /// レイアウトと値域を検証してコア設定へ変換します。
    /// Kiểm tra bố cục và miền giá trị rồi chuyển sang cấu hình lõi.
    pub(crate) fn to_core(self) -> Result<TypingConfig, Status> {
        if self.schema_version != CONFIG_SCHEMA_VERSION {
            return Err(Status::UnsupportedSchema);
        }
        if self.struct_size != CONFIG_SIZE {
            return Err(Status::InvalidArgument);
        }
        if self.modern_style > 1
            || self.free_marking > 1
            || self.spell_check > 1
            || self.auto_restore > 1
            || self.viet_key > 1
        {
            return Err(Status::InvalidConfig);
        }
        TypingConfig::from_abi(
            self.method,
            self.modern_style != 0,
            self.free_marking != 0,
            self.spell_check != 0,
            self.auto_restore != 0,
            self.viet_key != 0,
            self.charset,
        )
        .map_err(|_| Status::InvalidConfig)
    }
}

impl UnikeyConfigSnapshot {
    /// 検証済み設定からスナップショットを構築します。
    /// Tạo ảnh chụp từ cấu hình đã kiểm tra.
    #[must_use]
    pub(crate) fn from_config(config: UnikeyConfig, generation: u32) -> Self {
        Self {
            struct_size: CONFIG_SNAPSHOT_SIZE,
            schema_version: CONFIG_SCHEMA_VERSION,
            generation,
            config,
        }
    }
}

/// 呼び出し元の生ポインタから `UnikeyConfig` を読み取ります。
/// Đọc `UnikeyConfig` từ con trỏ thô của nơi gọi.
pub(crate) fn read_config(ptr: *const UnikeyConfig) -> Result<UnikeyConfig, Status> {
    if ptr.is_null() {
        return Err(Status::NullPointer);
    }
    // 安全性: 呼び出し元がこの C ABI の有効な設定ポインタを渡します。
    // An toàn: nơi gọi truyền con trỏ cấu hình hợp lệ của C ABI này.
    let value = unsafe { ptr.read() };
    value.to_core()?;
    Ok(value)
}

/// 呼び出し元の生ポインタへスナップショットを書き込みます。
/// Ghi ảnh chụp vào con trỏ thô của nơi gọi.
pub(crate) fn write_snapshot(
    ptr: *mut UnikeyConfigSnapshot,
    snapshot: UnikeyConfigSnapshot,
) -> Result<(), Status> {
    if ptr.is_null() {
        return Err(Status::NullPointer);
    }
    // 安全性: 呼び出し元が書き込み可能なスナップショット領域を渡します。
    // An toàn: nơi gọi cung cấp vùng ảnh chụp có thể ghi.
    unsafe {
        ptr.write(snapshot);
    }
    Ok(())
}

/// 非 null なら `u32` 出力引数を 1 つ書き込みます。
/// Ghi một tham số đầu ra `u32` khi con trỏ khác null.
pub(crate) fn write_u32(ptr: *mut u32, value: u32) -> Result<(), Status> {
    if ptr.is_null() {
        return Err(Status::NullPointer);
    }
    // 安全性: 呼び出し元が書き込み可能な u32 領域を渡します。
    // An toàn: nơi gọi cung cấp vùng u32 có thể ghi.
    unsafe {
        ptr.write(value);
    }
    Ok(())
}
