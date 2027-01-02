#![deny(missing_docs)]
#![forbid(unsafe_op_in_unsafe_fn)]

//! OS ブリッジが安全にリンクできる C ABI の出口です。
//! Điểm xuất C ABI để cầu nối hệ điều hành liên kết an toàn.

mod buffer;
mod config;
mod config_store;
mod error;
mod handle;
mod menu_ffi;
mod user_data;

use std::panic::{AssertUnwindSafe, catch_unwind};

use unikey_core::{
    CONFIG_SCHEMA_VERSION, CoreOutput, HostCommand, HostEvent, KeyInput, LimitReason, Session,
    TypingConfig,
};

pub use buffer::UnikeyBuffer;
pub use config::{UnikeyConfig, UnikeyConfigSnapshot};
pub use config_store::UnikeyConfigStoreHandle;
use error::Status;
pub use handle::UnikeySessionHandle;
pub use menu_ffi::{UnikeyMenuSnapshot, UnikeyMenuSnapshotEntry};
pub use user_data::UnikeyMacro;

const OUTCOME_FLAG_CONSUMED: u32 = 1 << 0;
const OUTCOME_FLAG_FINALIZE: u32 = 1 << 1;
const OUTCOME_FLAG_CANCEL: u32 = 1 << 2;
const OUTCOME_FLAG_PASS_THROUGH: u32 = 1 << 3;
const OUTCOME_FLAG_MODE_VIET: u32 = 1 << 4;
const OUTCOME_FLAG_COMPOSING: u32 = 1 << 5;
const OUTCOME_FLAG_LIMIT: u32 = 1 << 6;

const EVENT_KIND_SENSITIVE_FIELD: u32 = 1;
const EVENT_KIND_OWNERSHIP_LOST: u32 = 2;
const EVENT_KIND_OWNERSHIP_ACQUIRED: u32 = 3;
const EVENT_KIND_FOCUS_WILL_CHANGE: u32 = 4;
const EVENT_KIND_MODE_TOGGLE: u32 = 5;
const EVENT_KIND_COMPOSITION_REJECTED: u32 = 6;
const EVENT_KIND_COMMAND: u32 = 7;
const EVENT_KIND_PASTE: u32 = 8;
const EVENT_KIND_OTHER: u32 = 9;
const EVENT_KIND_RESTORE_KEYS: u32 = 10;

const EVENT_FLAG_ALLOWS_COMMIT: u32 = 1 << 0;
const EVENT_FLAG_AUTO_REPEAT: u32 = 1 << 1;
const EVENT_FLAG_HOST_CANCEL: u32 = 1 << 2;
const EVENT_FLAG_ACTIVE: u32 = 1 << 3;
const EVENT_FLAG_VIET_KEY: u32 = 1 << 4;

/// 処理結果を C 呼び出し元へ返すレイアウトです。
/// Bố cục kết quả xử lý trả về cho nơi gọi C.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnikeyOutcome {
    pub(crate) outcome: u32,
    pub(crate) flags: u32,
    pub(crate) limit_reason: u32,
    pub(crate) reserved: u32,
}

/// ホストイベントを C 呼び出し元から受け取るレイアウトです。
/// Bố cục sự kiện chủ phiên nhận từ nơi gọi C.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnikeyEvent {
    pub(crate) struct_size: u32,
    pub(crate) kind: u32,
    pub(crate) flags: u32,
    pub(crate) command: u32,
    pub(crate) accepted_scalars: u32,
    pub(crate) reserved: u32,
}

const EVENT_SIZE: u32 = core::mem::size_of::<UnikeyEvent>() as u32;

fn status_from_result(result: Result<(), Status>) -> i32 {
    match result {
        Ok(()) => Status::Ok.code(),
        Err(status) => status.code(),
    }
}

fn ffi_call(call: impl FnOnce() -> Result<(), Status>) -> i32 {
    match catch_unwind(AssertUnwindSafe(call)) {
        Ok(result) => status_from_result(result),
        Err(_) => Status::InternalPanic.code(),
    }
}

fn read_event(ptr: *const UnikeyEvent) -> Result<HostEvent, Status> {
    if ptr.is_null() {
        return Err(Status::NullPointer);
    }
    // 安全性: 呼び出し元が有効な UnikeyEvent 領域を渡します。
    // An toàn: nơi gọi truyền vùng UnikeyEvent hợp lệ.
    let raw = unsafe { ptr.read() };
    if raw.struct_size != EVENT_SIZE || raw.reserved != 0 {
        return Err(Status::InvalidArgument);
    }
    match raw.kind {
        EVENT_KIND_SENSITIVE_FIELD => Ok(HostEvent::SensitiveField {
            active: raw.flags & EVENT_FLAG_ACTIVE != 0,
        }),
        EVENT_KIND_OWNERSHIP_LOST => Ok(HostEvent::OwnershipLost),
        EVENT_KIND_OWNERSHIP_ACQUIRED => Ok(HostEvent::OwnershipAcquired),
        EVENT_KIND_FOCUS_WILL_CHANGE => Ok(HostEvent::FocusWillChange {
            host_allows_commit: raw.flags & EVENT_FLAG_ALLOWS_COMMIT != 0,
        }),
        EVENT_KIND_MODE_TOGGLE => Ok(HostEvent::ModeToggle {
            viet_key: raw.flags & EVENT_FLAG_VIET_KEY != 0,
            auto_repeat: raw.flags & EVENT_FLAG_AUTO_REPEAT != 0,
        }),
        EVENT_KIND_COMPOSITION_REJECTED => Ok(HostEvent::CompositionRejected {
            host_accepted_scalars: raw.accepted_scalars as usize,
        }),
        EVENT_KIND_COMMAND => Ok(HostEvent::Command {
            kind: HostCommand::from_abi(raw.command),
            host_cancel: raw.flags & EVENT_FLAG_HOST_CANCEL != 0,
        }),
        EVENT_KIND_PASTE => Ok(HostEvent::Paste),
        EVENT_KIND_OTHER => Ok(HostEvent::Other),
        EVENT_KIND_RESTORE_KEYS => Ok(HostEvent::RestoreKeys),
        _ => Err(Status::InvalidArgument),
    }
}

fn write_outcome(ptr: *mut UnikeyOutcome, output: CoreOutput<'_>) -> Result<(), Status> {
    if ptr.is_null() {
        return Ok(());
    }
    let mut flags = 0_u32;
    if output.consumed {
        flags |= OUTCOME_FLAG_CONSUMED;
    }
    if output.finalize {
        flags |= OUTCOME_FLAG_FINALIZE;
    }
    if output.cancel {
        flags |= OUTCOME_FLAG_CANCEL;
    }
    if output.pass_through {
        flags |= OUTCOME_FLAG_PASS_THROUGH;
    }
    if output.mode_viet {
        flags |= OUTCOME_FLAG_MODE_VIET;
    }
    if output.composing {
        flags |= OUTCOME_FLAG_COMPOSING;
    }
    if output.limit.is_some() {
        flags |= OUTCOME_FLAG_LIMIT;
    }
    let outcome = UnikeyOutcome {
        outcome: output.outcome.code(),
        flags,
        limit_reason: output.limit.map_or(0, LimitReason::as_abi),
        reserved: 0,
    };
    // 安全性: 呼び出し元が書き込み可能な UnikeyOutcome 領域を渡します。
    // An toàn: nơi gọi cung cấp vùng UnikeyOutcome có thể ghi.
    unsafe {
        ptr.write(outcome);
    }
    Ok(())
}

fn write_handle(ptr: *mut UnikeySessionHandle, handle: UnikeySessionHandle) -> Result<(), Status> {
    if ptr.is_null() {
        return Err(Status::NullPointer);
    }
    if handle.opaque == 0 {
        return Err(Status::InternalPanic);
    }
    // 安全性: 呼び出し元が書き込み可能なハンドル領域を渡します。
    // An toàn: nơi gọi cung cấp vùng handle có thể ghi.
    unsafe {
        ptr.write(handle);
    }
    Ok(())
}

fn config_from_pointer(ptr: *const UnikeyConfig) -> Result<TypingConfig, Status> {
    let raw = config::read_config(ptr)?;
    raw.to_core()
}

/// リンクされたコアが実装する ABI バージョンを返します。
/// Trả về phiên bản ABI mà lõi được liên kết đang triển khai.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_abi_version() -> u32 {
    unikey_core::ABI_VERSION
}

/// ブリッジ向け FFI ABI バージョンを返します。
/// Trả về phiên bản ABI FFI dành cho cầu nối.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_ffi_abi_version() -> u32 {
    unikey_core::ABI_VERSION
}

/// 設定スキーマバージョンを返します。
/// Trả về phiên bản lược đồ cấu hình.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_config_schema_version() -> u32 {
    CONFIG_SCHEMA_VERSION
}

/// 設定レイアウトと値を検証します。
/// Kiểm tra bố cục và giá trị cấu hình.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_config_validate(config_ptr: *const UnikeyConfig) -> i32 {
    ffi_call(|| {
        let _ = config::read_config(config_ptr)?;
        Ok(())
    })
}

/// 検証済み設定のスナップショットを書き出します。
/// Ghi ảnh chụp cấu hình đã kiểm tra.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_config_snapshot(
    config_ptr: *const UnikeyConfig,
    generation: u32,
    out_snapshot: *mut UnikeyConfigSnapshot,
) -> i32 {
    ffi_call(|| {
        let raw = config::read_config(config_ptr)?;
        let core = raw.to_core()?;
        let canonical = UnikeyConfig::from_core(core, raw.revision);
        let snapshot = UnikeyConfigSnapshot::from_config(canonical, generation);
        config::write_snapshot(out_snapshot, snapshot)
    })
}

/// 新しいセッションを作成し、世代付きハンドルを返します。
/// Tạo phiên mới và trả về handle có thế hệ.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_session_create(
    config_ptr: *const UnikeyConfig,
    out_handle: *mut UnikeySessionHandle,
) -> i32 {
    ffi_call(|| {
        if out_handle.is_null() {
            return Err(Status::NullPointer);
        }
        let core_config = config_from_pointer(config_ptr)?;
        let session = Session::new(core_config);
        let handle = handle::create_session(session)?;
        write_handle(out_handle, handle)
    })
}

/// セッションを破棄し、古いハンドルを無効化します。
/// Hủy phiên và vô hiệu hóa handle cũ.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_session_destroy(handle: UnikeySessionHandle) -> i32 {
    ffi_call(|| handle::destroy_session(handle))
}

/// セッションの一時状態を設定とモードを保ったまま初期化します。
/// Đặt lại trạng thái tạm thời của phiên trong khi giữ cấu hình và chế độ.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_session_reset(handle: UnikeySessionHandle) -> i32 {
    ffi_call(|| {
        handle::with_session(handle, |session| {
            session.reset();
            Ok(())
        })
    })
}

/// セッションの設定を再作成なしで更新します。
/// Cập nhật cấu hình phiên mà không cần tạo lại phiên.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_session_update_config(
    handle: UnikeySessionHandle,
    config_ptr: *const UnikeyConfig,
    out_revision: *mut u32,
) -> i32 {
    ffi_call(|| {
        let core_config = config_from_pointer(config_ptr)?;
        handle::with_session(handle, |session| {
            let revision = session
                .update_config(core_config)
                .map_err(|_| Status::InvalidConfig)?;
            if !out_revision.is_null() {
                config::write_u32(out_revision, revision)?;
            }
            Ok(())
        })
    })
}

/// 利用者定義方式のキーを設定します。10 個の欄を改行で区切った UTF-8 です。不正な場合は以前のキーを保ちます。
/// Đặt phím cho kiểu gõ tự định nghĩa: mười ô UTF-8 cách nhau bằng ký tự xuống dòng. Nếu không hợp lệ thì giữ bảng phím cũ.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_session_set_custom_keys(
    handle: UnikeySessionHandle,
    keys_utf8: *const u8,
    keys_len: usize,
) -> i32 {
    ffi_call(|| {
        let custom = user_data::read_custom_keys(keys_utf8, keys_len)?;
        handle::with_session(handle, |session| {
            session.set_custom_method(custom);
            Ok(())
        })
    })
}

/// 省略入力表を差し替えます。`count` が 0 なら消去します。不正な場合は以前の表を保ちます。
/// Thay bảng gõ tắt. `count` bằng 0 thì xóa bảng. Nếu không hợp lệ thì giữ bảng cũ.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_session_set_macros(
    handle: UnikeySessionHandle,
    items: *const UnikeyMacro,
    count: usize,
) -> i32 {
    ffi_call(|| {
        let macros = user_data::read_macros(items, count)?;
        handle::with_session(handle, |session| {
            session.set_macros(macros);
            Ok(())
        })
    })
}

/// 生存中のセッションの設定リビジョンを返します。
/// Trả về phiên bản cấu hình của phiên đang sống.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_session_config_revision(
    handle: UnikeySessionHandle,
    out_revision: *mut u32,
) -> i32 {
    ffi_call(|| {
        if out_revision.is_null() {
            return Err(Status::NullPointer);
        }
        handle::with_session(handle, |session| {
            config::write_u32(out_revision, session.config_revision())
        })
    })
}

/// Unicode スカラーを 1 文字処理します。
/// Xử lý một điểm mã Unicode như một phím ký tự.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_session_process_char(
    handle: UnikeySessionHandle,
    codepoint: u32,
    out_outcome: *mut UnikeyOutcome,
) -> i32 {
    ffi_call(|| {
        let Some(ch) = char::from_u32(codepoint) else {
            return Err(Status::InvalidUnicode);
        };
        handle::with_session(handle, |session| {
            let output = session.process_key(KeyInput::Char(ch));
            write_outcome(out_outcome, output)
        })
    })
}

/// Backspace を 1 回処理します。
/// Xử lý một lần phím Backspace.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_session_process_backspace(
    handle: UnikeySessionHandle,
    out_outcome: *mut UnikeyOutcome,
) -> i32 {
    ffi_call(|| {
        handle::with_session(handle, |session| {
            let output = session.process_key(KeyInput::Backspace);
            write_outcome(out_outcome, output)
        })
    })
}

/// ホストイベントを 1 件処理します。
/// Xử lý một sự kiện chủ phiên.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_session_process_event(
    handle: UnikeySessionHandle,
    event_ptr: *const UnikeyEvent,
    out_outcome: *mut UnikeyOutcome,
) -> i32 {
    ffi_call(|| {
        let event = read_event(event_ptr)?;
        handle::with_session(handle, |session| {
            let output = session.process_event(event);
            write_outcome(out_outcome, output)
        })
    })
}

/// 現在の所有テキストの UTF-8 バイト長を返します。
/// Trả về độ dài byte UTF-8 của văn bản đang sở hữu hiện tại.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_session_output_len(
    handle: UnikeySessionHandle,
    out_len: *mut usize,
) -> i32 {
    ffi_call(|| {
        if out_len.is_null() {
            return Err(Status::NullPointer);
        }
        handle::with_session(handle, |session| {
            buffer::write_usize(out_len, session.output().len())
        })
    })
}

/// 所有テキストを呼び出し元バッファへコピーします。
/// Sao chép văn bản đang sở hữu vào bộ đệm của nơi gọi.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_session_output_copy(
    handle: UnikeySessionHandle,
    buf: *mut u8,
    cap: usize,
    out_len: *mut usize,
) -> i32 {
    ffi_call(|| {
        if out_len.is_null() {
            return Err(Status::NullPointer);
        }
        handle::with_session(handle, |session| {
            buffer::copy_output(buf, cap, session.output().as_bytes(), out_len)
        })
    })
}

/// Rust 所有の出力バッファを新たに割り当てて返します。
/// Cấp phát mới và trả về bộ đệm đầu ra do Rust sở hữu.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_session_output_buffer(
    handle: UnikeySessionHandle,
    out_buffer: *mut UnikeyBuffer,
) -> i32 {
    ffi_call(|| {
        if out_buffer.is_null() {
            return Err(Status::NullPointer);
        }
        handle::with_session(handle, |session| {
            let buffer = buffer::allocate_output(session.output().as_bytes());
            buffer::write_buffer(out_buffer, buffer)
        })
    })
}

/// Rust 所有の出力バッファをゼロ化して解放します。
/// Xóa bộ nhớ rồi giải phóng bộ đệm đầu ra do Rust sở hữu.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_buffer_free(buffer_ptr: *mut UnikeyBuffer) -> i32 {
    ffi_call(|| buffer::free_buffer(buffer_ptr))
}

/// バッファ内容を解放せずにゼロ化します。
/// Xóa nội dung bộ đệm mà không giải phóng.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_buffer_zeroize(buffer_ptr: *mut UnikeyBuffer) -> i32 {
    ffi_call(|| buffer::zeroize_buffer(buffer_ptr))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abi_version_matches_core() {
        assert_eq!(unikey_abi_version(), unikey_core::ABI_VERSION);
        assert_eq!(unikey_ffi_abi_version(), unikey_core::ABI_VERSION);
        assert_eq!(unikey_config_schema_version(), CONFIG_SCHEMA_VERSION);
    }

    #[test]
    fn layout_sizes_match_c_header_contract() {
        assert_eq!(core::mem::size_of::<UnikeyOutcome>(), 16);
        assert_eq!(core::mem::size_of::<UnikeyEvent>(), 24);
        assert_eq!(core::mem::size_of::<UnikeyConfig>(), 40);
        assert_eq!(core::mem::size_of::<UnikeyConfigSnapshot>(), 52);
        assert_eq!(core::mem::size_of::<UnikeySessionHandle>(), 8);
        assert_eq!(EVENT_SIZE, 24);
    }
}
