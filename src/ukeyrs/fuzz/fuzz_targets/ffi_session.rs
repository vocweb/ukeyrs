//! ffi_session 向けのハンドル・長さ・UTF-8 境界ファジングです。
//! Fuzzing biên handle, độ dài và UTF-8 cho target ffi_session.

#![no_main]

use std::hint::black_box;

use libfuzzer_sys::fuzz_target;

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FfiConfig {
    struct_size: u32,
    schema_version: u32,
    method: u32,
    modern_style: u32,
    free_marking: u32,
    spell_check: u32,
    auto_restore: u32,
    viet_key: u32,
    charset: u32,
    revision: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FfiSnapshot {
    struct_size: u32,
    schema_version: u32,
    generation: u32,
    config: FfiConfig,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FfiHandle {
    opaque: u64,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FfiBuffer {
    ptr: *mut u8,
    len: usize,
    cap: usize,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FfiOutcome {
    outcome: u32,
    flags: u32,
    limit_reason: u32,
    reserved: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct FfiEvent {
    struct_size: u32,
    kind: u32,
    flags: u32,
    command: u32,
    accepted_scalars: u32,
    reserved: u32,
}

// 安全性: シンボルは unikey-ffi が C ABI v1 として公開し、未定義動作を避けるため無効なハンドルや長さはすべて境界側で検証されます。
// An toàn: ký hiệu do unikey-ffi xuất theo C ABI v1; mọi handle và độ dài không hợp lệ được kiểm tra tại biên để tránh hành vi không xác định.
unsafe extern "C" {
    safe fn unikey_config_validate(config: *const FfiConfig) -> i32;
    safe fn unikey_config_snapshot(
        config: *const FfiConfig,
        generation: u32,
        out_snapshot: *mut FfiSnapshot,
    ) -> i32;
    safe fn unikey_session_create(config: *const FfiConfig, out_handle: *mut FfiHandle) -> i32;
    safe fn unikey_session_destroy(handle: FfiHandle) -> i32;
    safe fn unikey_session_reset(handle: FfiHandle) -> i32;
    safe fn unikey_session_update_config(
        handle: FfiHandle,
        config: *const FfiConfig,
        out_revision: *mut u32,
    ) -> i32;
    safe fn unikey_session_process_char(
        handle: FfiHandle,
        codepoint: u32,
        out_outcome: *mut FfiOutcome,
    ) -> i32;
    safe fn unikey_session_process_backspace(
        handle: FfiHandle,
        out_outcome: *mut FfiOutcome,
    ) -> i32;
    safe fn unikey_session_process_event(
        handle: FfiHandle,
        event: *const FfiEvent,
        out_outcome: *mut FfiOutcome,
    ) -> i32;
    safe fn unikey_session_output_len(handle: FfiHandle, out_len: *mut usize) -> i32;
    safe fn unikey_session_output_copy(
        handle: FfiHandle,
        buf: *mut u8,
        cap: usize,
        out_len: *mut usize,
    ) -> i32;
    safe fn unikey_session_output_buffer(handle: FfiHandle, out_buffer: *mut FfiBuffer) -> i32;
    safe fn unikey_buffer_free(buffer: *mut FfiBuffer) -> i32;
    safe fn unikey_buffer_zeroize(buffer: *mut FfiBuffer) -> i32;
}

fn byte_at(data: &[u8], index: usize) -> u8 {
    data.get(index).copied().unwrap_or(0)
}

fuzz_target!(|data: &[u8]| {
    if data.len() < 8 {
        return;
    }
    // unikey-ffi クレートをリンクし、C ABI シンボルを解決可能にします。
    // Liên kết crate unikey-ffi để phân giải các ký hiệu C ABI.
    let _ = black_box(unikey_ffi::unikey_abi_version());
    let mut config = FfiConfig {
        struct_size: core::mem::size_of::<FfiConfig>() as u32,
        schema_version: 1,
        method: 1 + u32::from(byte_at(data, 0) % 5),
        modern_style: u32::from(byte_at(data, 1) % 2),
        free_marking: u32::from(byte_at(data, 2) % 2),
        spell_check: u32::from(byte_at(data, 3) % 2),
        auto_restore: u32::from(byte_at(data, 4) % 2),
        viet_key: u32::from(byte_at(data, 5) % 2),
        charset: 1 + u32::from((byte_at(data, 0) / 5) % 5),
        revision: 1,
    };
    if byte_at(data, 6) & 1 == 1 {
        config.method = byte_at(data, 6) as u32;
    }
    if byte_at(data, 7) & 1 == 1 {
        config.schema_version = byte_at(data, 7) as u32;
    }
    let mut snapshot = FfiSnapshot::default();
    let _ = unikey_config_snapshot(&config, u32::from(byte_at(data, 7)), &mut snapshot);
    let _ = unikey_config_validate(&config);

    let mut handle = FfiHandle::default();
    let create_status = unikey_session_create(&config, &mut handle);
    if create_status != 0 {
        // 無効設定でも未初期化ハンドルや偽ハンドルへの操作が安全であることを確認します。
        // Cấu hình không hợp lệ vẫn kiểm tra thao tác trên handle rỗng/giả an toàn.
        let fake = FfiHandle {
            opaque: u64::from_le_bytes([
                byte_at(data, 0),
                byte_at(data, 1),
                byte_at(data, 2),
                byte_at(data, 3),
                byte_at(data, 4),
                byte_at(data, 5),
                byte_at(data, 6),
                byte_at(data, 7),
            ]),
        };
        let _ = unikey_session_reset(fake);
        let _ = unikey_session_destroy(fake);
        let mut outcome = FfiOutcome::default();
        let _ = unikey_session_process_char(fake, 0, &mut outcome);
        return;
    }
    let mut outcome = FfiOutcome::default();
    let limit = data.len().min(1024);
    let mut index = 8_usize;
    while index < limit {
        let byte = data[index];
        match byte % 9 {
            0 | 1 | 2 => {
                let codepoint = if byte & 8 == 0 {
                    u32::from(byte_at(data, index + 1))
                } else {
                    char::from_u32(u32::from(byte_at(data, index + 1)) << 8 | u32::from(byte))
                        .unwrap_or('\u{fffd}') as u32
                };
                let _ = unikey_session_process_char(handle, codepoint, &mut outcome);
            }
            3 => {
                let _ = unikey_session_process_backspace(handle, &mut outcome);
            }
            4 => {
                let mut event = FfiEvent {
                    struct_size: core::mem::size_of::<FfiEvent>() as u32,
                    kind: 1 + u32::from(byte_at(data, index + 1) % 9),
                    flags: u32::from(byte_at(data, index + 2)),
                    command: u32::from(byte_at(data, index + 3) % 9),
                    accepted_scalars: u32::from(byte_at(data, index + 4)),
                    reserved: 0,
                };
                if byte & 16 != 0 {
                    event.struct_size = byte as u32;
                }
                let _ = unikey_session_process_event(handle, &event, &mut outcome);
            }
            5 => {
                let mut revision = 0_u32;
                let _ = unikey_session_update_config(handle, &config, &mut revision);
            }
            6 => {
                let mut length = 0_usize;
                let _ = unikey_session_output_len(handle, &mut length);
                let cap = usize::from(byte_at(data, index + 1)) % 256;
                let mut stack = [0_u8; 256];
                let _ = unikey_session_output_copy(
                    handle,
                    stack.as_mut_ptr(),
                    cap.min(stack.len()),
                    &mut length,
                );
            }
            7 => {
                let mut buffer = FfiBuffer::default();
                let status = unikey_session_output_buffer(handle, &mut buffer);
                if status == 0 {
                    let _ = unikey_buffer_zeroize(&mut buffer);
                    let _ = unikey_buffer_free(&mut buffer);
                    // 二重解放と空記述子の安全な処理を確認します。
                    // Kiểm tra giải phóng hai lần và xử lý mô tả rỗng an toàn.
                    let _ = unikey_buffer_free(&mut buffer);
                }
            }
            _ => {
                let _ = unikey_session_reset(handle);
            }
        }
        index += 1 + usize::from(byte & 1);
    }
    let _ = unikey_session_destroy(handle);
    // 破棄後の古いハンドル呼び出しが拒否されることを確認します。
    // Xác nhận lời gọi handle cũ sau khi hủy bị từ chối.
    let _ = unikey_session_process_char(handle, 'a' as u32, &mut outcome);
    let _ = unikey_session_destroy(handle);
});
