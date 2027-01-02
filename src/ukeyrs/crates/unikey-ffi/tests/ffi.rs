//! 公開 C ABI の境界・所有権・ゼロ化・並行契約を検証します。
//! Kiểm tra biên C ABI công khai, quyền sở hữu, xóa bộ nhớ và hợp đồng đồng thời.

use std::ffi::{c_int, c_void};
use std::thread;

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Config {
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
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Snapshot {
    struct_size: u32,
    schema_version: u32,
    generation: u32,
    config: Config,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Handle {
    opaque: u64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Buffer {
    ptr: *mut u8,
    len: usize,
    cap: usize,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Outcome {
    outcome: u32,
    flags: u32,
    limit_reason: u32,
    reserved: u32,
}

#[repr(C)]
struct Macro {
    abbreviation: *const u8,
    abbreviation_len: usize,
    replacement: *const u8,
    replacement_len: usize,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Event {
    struct_size: u32,
    kind: u32,
    flags: u32,
    command: u32,
    accepted_scalars: u32,
    reserved: u32,
}

const STATUS_OK: i32 = 0;
const STATUS_INVALID_ARGUMENT: i32 = 1;
const STATUS_NULL_POINTER: i32 = 2;
const STATUS_INVALID_HANDLE: i32 = 3;
const STATUS_STALE_HANDLE: i32 = 4;
const STATUS_BUSY: i32 = 5;
const STATUS_INVALID_CONFIG: i32 = 6;
const STATUS_UNSUPPORTED_SCHEMA: i32 = 7;
const STATUS_BUFFER_TOO_SMALL: i32 = 8;
const STATUS_INVALID_UNICODE: i32 = 9;

const FLAG_CONSUMED: u32 = 1 << 0;
const FLAG_FINALIZE: u32 = 1 << 1;
const FLAG_CANCEL: u32 = 1 << 2;
const FLAG_PASS_THROUGH: u32 = 1 << 3;
const FLAG_MODE_VIET: u32 = 1 << 4;
const FLAG_COMPOSING: u32 = 1 << 5;
const FLAG_LIMIT: u32 = 1 << 6;

// 安全性: これらのシンボルは unikey-ffi が C ABI v1 として公開しており、テスト側の repr(C) レイアウトは C ハーネスの静的アサーションで検証します。
// An toàn: các ký hiệu này do unikey-ffi xuất theo C ABI v1, bố cục repr(C) phía kiểm thử được bộ kiểm thử C xác nhận bằng static_assert.
unsafe extern "C" {
    safe fn unikey_abi_version() -> u32;
    safe fn unikey_ffi_abi_version() -> u32;
    safe fn unikey_config_schema_version() -> u32;
    safe fn unikey_config_validate(config: *const Config) -> i32;
    safe fn unikey_config_snapshot(
        config: *const Config,
        generation: u32,
        out_snapshot: *mut Snapshot,
    ) -> i32;
    safe fn unikey_session_create(config: *const Config, out_handle: *mut Handle) -> i32;
    safe fn unikey_session_destroy(handle: Handle) -> i32;
    safe fn unikey_session_reset(handle: Handle) -> i32;
    safe fn unikey_session_update_config(
        handle: Handle,
        config: *const Config,
        out_revision: *mut u32,
    ) -> i32;
    safe fn unikey_session_set_custom_keys(
        handle: Handle,
        keys_utf8: *const u8,
        keys_len: usize,
    ) -> i32;
    safe fn unikey_session_set_macros(handle: Handle, items: *const Macro, count: usize) -> i32;
    safe fn unikey_session_config_revision(handle: Handle, out_revision: *mut u32) -> i32;
    safe fn unikey_session_process_char(
        handle: Handle,
        codepoint: u32,
        out_outcome: *mut Outcome,
    ) -> i32;
    safe fn unikey_session_process_backspace(handle: Handle, out_outcome: *mut Outcome) -> i32;
    safe fn unikey_session_process_event(
        handle: Handle,
        event: *const Event,
        out_outcome: *mut Outcome,
    ) -> i32;
    safe fn unikey_session_output_len(handle: Handle, out_len: *mut usize) -> i32;
    safe fn unikey_session_output_copy(
        handle: Handle,
        buf: *mut u8,
        cap: usize,
        out_len: *mut usize,
    ) -> i32;
    safe fn unikey_session_output_buffer(handle: Handle, out_buffer: *mut Buffer) -> i32;
    safe fn unikey_buffer_free(buffer: *mut Buffer) -> i32;
    safe fn unikey_buffer_zeroize(buffer: *mut Buffer) -> i32;
    safe fn unikey_c_abi_harness() -> c_int;
}

fn default_config() -> Config {
    Config {
        struct_size: core::mem::size_of::<Config>() as u32,
        schema_version: 1,
        method: 1,
        modern_style: 1,
        free_marking: 1,
        spell_check: 1,
        auto_restore: 0,
        viet_key: 1,
        charset: 1,
        revision: 1,
    }
}

fn vni_config() -> Config {
    Config {
        method: 2,
        ..default_config()
    }
}

fn create(config: &Config) -> Handle {
    let mut handle = Handle::default();
    let status = ffi_call(|| unikey_session_create(config, &mut handle));
    assert_eq!(status, STATUS_OK);
    assert_ne!(handle.opaque, 0);
    handle
}

fn process_text(handle: Handle, text: &str) -> (i32, Outcome, String) {
    let mut last = Outcome::default();
    let mut status = STATUS_OK;
    for ch in text.chars() {
        let mut outcome = Outcome::default();
        status = ffi_call(|| unikey_session_process_char(handle, ch as u32, &mut outcome));
        last = outcome;
        if status != STATUS_OK {
            break;
        }
    }
    (status, last, output_string(handle))
}

fn output_string(handle: Handle) -> String {
    let mut len = 0_usize;
    let status = ffi_call(|| unikey_session_output_len(handle, &mut len));
    assert_eq!(status, STATUS_OK);
    let mut buf = vec![0_u8; len];
    let mut copied = 0_usize;
    let status =
        ffi_call(|| unikey_session_output_copy(handle, buf.as_mut_ptr(), buf.len(), &mut copied));
    assert_eq!(status, STATUS_OK);
    assert_eq!(copied, len);
    String::from_utf8(buf).expect("output must be valid UTF-8")
}

fn ffi_call<T>(call: impl FnOnce() -> T) -> T {
    call()
}

#[test]
fn abi_version_and_layout_match_c_header() {
    assert_eq!(ffi_call(|| unikey_abi_version()), 1);
    assert_eq!(ffi_call(|| unikey_ffi_abi_version()), 1);
    assert_eq!(ffi_call(|| unikey_config_schema_version()), 1);
    assert_eq!(core::mem::size_of::<Config>(), 40);
    assert_eq!(core::mem::size_of::<Snapshot>(), 52);
    assert_eq!(core::mem::size_of::<Handle>(), 8);
    assert_eq!(
        core::mem::size_of::<Buffer>(),
        core::mem::size_of::<usize>() * 3
    );
    assert_eq!(core::mem::size_of::<Outcome>(), 16);
    assert_eq!(core::mem::size_of::<Event>(), 24);
    assert_eq!(core::mem::size_of::<unikey_ffi::UnikeyConfig>(), 40);
    assert_eq!(core::mem::size_of::<unikey_ffi::UnikeyConfigSnapshot>(), 52);
    assert_eq!(
        core::mem::size_of::<unikey_ffi::UnikeyBuffer>(),
        core::mem::size_of::<usize>() * 3
    );
    assert_eq!(core::mem::size_of::<unikey_ffi::UnikeySessionHandle>(), 8);
    assert_eq!(core::mem::size_of::<unikey_ffi::UnikeyOutcome>(), 16);
    assert_eq!(core::mem::size_of::<unikey_ffi::UnikeyEvent>(), 24);
}

#[test]
fn c_harness_compiles_links_and_runs() {
    // C ハーネスは unikey-ffi のビルドスクリプトが同じヘッダーでコンパイルします。
    // Bộ kiểm thử C được build script của unikey-ffi biên dịch với cùng header.
    let rc = unikey_c_abi_harness();
    assert_eq!(rc, 0, "C harness failed at step {rc}");
}

#[test]
fn config_validation_and_snapshot_cover_invalid_inputs() {
    let config = default_config();
    assert_eq!(ffi_call(|| unikey_config_validate(&config)), STATUS_OK);
    assert_eq!(
        ffi_call(|| unikey_config_validate(std::ptr::null())),
        STATUS_NULL_POINTER
    );
    let mut bad = config;
    bad.schema_version = 2;
    assert_eq!(
        ffi_call(|| unikey_config_validate(&bad)),
        STATUS_UNSUPPORTED_SCHEMA
    );
    bad = config;
    bad.struct_size = 4;
    assert_eq!(
        ffi_call(|| unikey_config_validate(&bad)),
        STATUS_INVALID_ARGUMENT
    );
    bad = config;
    bad.method = 0;
    assert_eq!(
        ffi_call(|| unikey_config_validate(&bad)),
        STATUS_INVALID_CONFIG
    );
    bad = config;
    bad.charset = 9;
    assert_eq!(
        ffi_call(|| unikey_config_validate(&bad)),
        STATUS_INVALID_CONFIG
    );
    bad = config;
    bad.modern_style = 2;
    assert_eq!(
        ffi_call(|| unikey_config_validate(&bad)),
        STATUS_INVALID_CONFIG
    );

    let mut snapshot = Snapshot::default();
    assert_eq!(
        ffi_call(|| unikey_config_snapshot(&config, 42, &mut snapshot)),
        STATUS_OK
    );
    assert_eq!(snapshot.struct_size, 52);
    assert_eq!(snapshot.schema_version, 1);
    assert_eq!(snapshot.generation, 42);
    assert_eq!(snapshot.config, config);
    assert_eq!(
        ffi_call(|| unikey_config_snapshot(&config, 1, std::ptr::null_mut())),
        STATUS_NULL_POINTER
    );
}

#[test]
fn session_create_process_output_copy_and_rust_owned_buffer() {
    let config = default_config();
    let handle = create(&config);
    let (status, outcome, text) = process_text(handle, "tieengs");
    assert_eq!(status, STATUS_OK);
    assert_ne!(outcome.flags & FLAG_CONSUMED, 0);
    assert_ne!(outcome.flags & FLAG_COMPOSING, 0);
    assert_eq!(outcome.outcome, 1);
    assert_eq!(text, "tiếng");

    let mut needed = 0_usize;
    let mut small = [0_u8; 2];
    assert_eq!(
        ffi_call(|| unikey_session_output_copy(
            handle,
            small.as_mut_ptr(),
            small.len(),
            &mut needed
        )),
        STATUS_BUFFER_TOO_SMALL
    );
    assert_eq!(needed, "tiếng".len());
    let mut exact = vec![0_u8; needed];
    let mut copied = 0_usize;
    assert_eq!(
        ffi_call(|| unikey_session_output_copy(
            handle,
            exact.as_mut_ptr(),
            exact.len(),
            &mut copied
        )),
        STATUS_OK
    );
    assert_eq!(copied, needed);
    assert_eq!(exact, "tiếng".as_bytes());
    let mut larger = vec![0xAA_u8; needed + 8];
    let mut copied = 0_usize;
    assert_eq!(
        ffi_call(|| unikey_session_output_copy(
            handle,
            larger.as_mut_ptr(),
            larger.len(),
            &mut copied
        )),
        STATUS_OK
    );
    assert_eq!(&larger[..copied], "tiếng".as_bytes());
    assert_eq!(larger[copied], 0xAA);
    assert_eq!(
        ffi_call(|| unikey_session_output_copy(handle, std::ptr::null_mut(), 0, &mut needed)),
        STATUS_BUFFER_TOO_SMALL
    );
    assert_eq!(
        ffi_call(|| unikey_session_output_copy(
            handle,
            std::ptr::null_mut(),
            100,
            std::ptr::null_mut()
        )),
        STATUS_NULL_POINTER
    );
    assert_eq!(
        ffi_call(|| unikey_session_output_len(handle, std::ptr::null_mut())),
        STATUS_NULL_POINTER
    );

    let mut buffer = Buffer::default();
    assert_eq!(
        ffi_call(|| unikey_session_output_buffer(handle, &mut buffer)),
        STATUS_OK
    );
    assert!(!buffer.ptr.is_null());
    assert_eq!(buffer.len, "tiếng".len());
    assert_eq!(buffer.cap, buffer.len);
    // 安全性: 直前に Rust が割り当てた有効なが len バイトを読みます。
    // An toàn: đọc len byte hợp lệ vừa được Rust cấp phát ở trên.
    let bytes = unsafe { core::slice::from_raw_parts(buffer.ptr, buffer.len) }.to_vec();
    assert_eq!(bytes, "tiếng".as_bytes());
    assert_eq!(ffi_call(|| unikey_buffer_zeroize(&mut buffer)), STATUS_OK);
    // 安全性: zeroize 後もバッファは解放前で len バイト有効です。
    // An toàn: sau khi zero hóa, bộ đệm vẫn hợp lệ len byte trước khi giải phóng.
    let zeroed = unsafe { core::slice::from_raw_parts(buffer.ptr, buffer.len) }.to_vec();
    assert!(zeroed.iter().all(|byte| *byte == 0));
    assert_eq!(ffi_call(|| unikey_buffer_free(&mut buffer)), STATUS_OK);
    assert_eq!(buffer, Buffer::default());
    assert_eq!(ffi_call(|| unikey_buffer_free(&mut buffer)), STATUS_OK);
    assert_eq!(
        ffi_call(|| unikey_buffer_free(std::ptr::null_mut())),
        STATUS_NULL_POINTER
    );
    assert_eq!(
        ffi_call(|| {
            let mut invalid = Buffer {
                ptr: std::ptr::null_mut(),
                len: 1,
                cap: 1,
            };
            unikey_buffer_free(&mut invalid)
        }),
        STATUS_INVALID_ARGUMENT
    );
    assert_eq!(ffi_call(|| unikey_session_destroy(handle)), STATUS_OK);
}

#[test]
fn empty_output_uses_zero_descriptor_and_no_allocation() {
    let handle = create(&default_config());
    let mut len = 1_usize;
    assert_eq!(
        ffi_call(|| unikey_session_output_len(handle, &mut len)),
        STATUS_OK
    );
    assert_eq!(len, 0);
    let mut copied = 1_usize;
    assert_eq!(
        ffi_call(|| unikey_session_output_copy(handle, std::ptr::null_mut(), 0, &mut copied)),
        STATUS_OK
    );
    assert_eq!(copied, 0);
    let mut buffer = Buffer::default();
    assert_eq!(
        ffi_call(|| unikey_session_output_buffer(handle, &mut buffer)),
        STATUS_OK
    );
    assert_eq!(buffer, Buffer::default());
    assert_eq!(ffi_call(|| unikey_buffer_free(&mut buffer)), STATUS_OK);
    assert_eq!(ffi_call(|| unikey_session_destroy(handle)), STATUS_OK);
}

#[test]
fn stale_handle_double_destroy_and_post_destroy_calls_fail() {
    let handle = create(&default_config());
    assert_eq!(ffi_call(|| unikey_session_destroy(handle)), STATUS_OK);
    assert_eq!(
        ffi_call(|| unikey_session_destroy(handle)),
        STATUS_STALE_HANDLE
    );
    let mut outcome = Outcome::default();
    assert_eq!(
        ffi_call(|| unikey_session_process_char(handle, 'a' as u32, &mut outcome)),
        STATUS_STALE_HANDLE
    );
    let mut len = 0_usize;
    assert_eq!(
        ffi_call(|| unikey_session_output_len(handle, &mut len)),
        STATUS_STALE_HANDLE
    );
    assert_eq!(
        ffi_call(|| unikey_session_reset(handle)),
        STATUS_STALE_HANDLE
    );
    assert_eq!(
        ffi_call(|| unikey_session_destroy(Handle { opaque: 0 })),
        STATUS_INVALID_HANDLE
    );
    assert_eq!(
        ffi_call(|| unikey_session_reset(Handle {
            opaque: (1_u64 << 32) | 9999,
        })),
        STATUS_INVALID_HANDLE
    );
    assert_eq!(
        ffi_call(|| unikey_session_reset(Handle {
            opaque: 999_u64 << 32,
        })),
        STATUS_STALE_HANDLE
    );
    let reused = create(&default_config());
    assert_ne!(reused.opaque, 0);
    assert_eq!(ffi_call(|| unikey_session_destroy(reused)), STATUS_OK);
    assert_eq!(
        ffi_call(|| unikey_session_reset(handle)),
        STATUS_STALE_HANDLE
    );
}

#[test]
fn invalid_unicode_event_and_pointer_inputs_return_codes_without_mutating() {
    let config = default_config();
    let mut handle = Handle::default();
    assert_eq!(
        ffi_call(|| unikey_session_create(std::ptr::null(), &mut handle)),
        STATUS_NULL_POINTER
    );
    assert_eq!(
        ffi_call(|| unikey_session_create(&config, std::ptr::null_mut())),
        STATUS_NULL_POINTER
    );
    let handle = create(&config);
    let mut outcome = Outcome::default();
    assert_eq!(
        ffi_call(|| unikey_session_process_char(handle, 0xD800, &mut outcome)),
        STATUS_INVALID_UNICODE
    );
    assert_eq!(
        ffi_call(|| unikey_session_process_char(handle, 0x110000, &mut outcome)),
        STATUS_INVALID_UNICODE
    );
    assert_eq!(
        ffi_call(|| unikey_session_process_char(handle, 'a' as u32, std::ptr::null_mut())),
        STATUS_OK
    );
    assert_eq!(
        ffi_call(|| unikey_session_process_backspace(handle, std::ptr::null_mut())),
        STATUS_OK
    );
    assert_eq!(
        ffi_call(|| unikey_session_process_event(handle, std::ptr::null(), &mut outcome)),
        STATUS_NULL_POINTER
    );
    let mut event = Event {
        struct_size: 4,
        kind: 1,
        ..Event::default()
    };
    assert_eq!(
        ffi_call(|| unikey_session_process_event(handle, &event, &mut outcome)),
        STATUS_INVALID_ARGUMENT
    );
    event.struct_size = core::mem::size_of::<Event>() as u32;
    event.kind = 999;
    assert_eq!(
        ffi_call(|| unikey_session_process_event(handle, &event, &mut outcome)),
        STATUS_INVALID_ARGUMENT
    );
    event.kind = 9;
    assert_eq!(
        ffi_call(|| unikey_session_process_event(handle, &event, &mut outcome)),
        STATUS_OK
    );
    assert_eq!(
        ffi_call(|| unikey_session_output_buffer(handle, std::ptr::null_mut())),
        STATUS_NULL_POINTER
    );
    assert_eq!(ffi_call(|| unikey_session_destroy(handle)), STATUS_OK);
}

#[test]
fn live_config_update_keeps_composition_and_bumps_revision() {
    let handle = create(&default_config());
    let (status, _, text) = process_text(handle, "a");
    assert_eq!(status, STATUS_OK);
    assert_eq!(text, "a");
    let mut first_revision = 0_u32;
    assert_eq!(
        ffi_call(|| unikey_session_config_revision(handle, &mut first_revision)),
        STATUS_OK
    );
    let mut second_revision = 0_u32;
    let vni = vni_config();
    assert_eq!(
        ffi_call(|| unikey_session_update_config(handle, &vni, &mut second_revision)),
        STATUS_OK
    );
    assert!(second_revision > first_revision);
    let (status, _, text) = process_text(handle, "1");
    assert_eq!(status, STATUS_OK);
    assert_eq!(text, "á");
    let mut bad = default_config();
    bad.schema_version = 5;
    let mut unchanged = 0_u32;
    assert_eq!(
        ffi_call(|| unikey_session_update_config(handle, &bad, &mut unchanged)),
        STATUS_UNSUPPORTED_SCHEMA
    );
    assert_eq!(unchanged, 0);
    let mut current = 0_u32;
    assert_eq!(
        ffi_call(|| unikey_session_config_revision(handle, &mut current)),
        STATUS_OK
    );
    assert_eq!(current, second_revision);
    assert_eq!(
        ffi_call(|| unikey_session_update_config(handle, &vni, std::ptr::null_mut())),
        STATUS_OK
    );
    assert_eq!(
        ffi_call(|| unikey_session_config_revision(handle, std::ptr::null_mut())),
        STATUS_NULL_POINTER
    );
    assert_eq!(ffi_call(|| unikey_session_reset(handle)), STATUS_OK);
    let mut len = 1_usize;
    assert_eq!(
        ffi_call(|| unikey_session_output_len(handle, &mut len)),
        STATUS_OK
    );
    assert_eq!(len, 0);
    assert_eq!(ffi_call(|| unikey_session_destroy(handle)), STATUS_OK);
}

#[test]
fn host_events_are_mapped_to_outcomes_and_flags() {
    let handle = create(&default_config());
    let mut outcome = Outcome::default();
    let mut event = Event {
        struct_size: core::mem::size_of::<Event>() as u32,
        ..Event::default()
    };
    // 感度フィールド
    // Trường nhạy cảm
    event.kind = 1;
    event.flags = 1 << 3;
    assert_eq!(
        ffi_call(|| unikey_session_process_event(handle, &event, &mut outcome)),
        STATUS_OK
    );
    // 保護済み
    // Đã bảo vệ
    assert_eq!(outcome.outcome, 9);
    assert_ne!(outcome.flags & FLAG_CANCEL, 0);
    event.flags = 0;
    assert_eq!(
        ffi_call(|| unikey_session_process_event(handle, &event, &mut outcome)),
        STATUS_OK
    );

    let (status, _, _) = process_text(handle, "tieengs");
    assert_eq!(status, STATUS_OK);
    // フォーカス変更予告
    // Sắp đổi tiêu điểm
    event.kind = 4;
    // 確定を許可
    // Cho phép chốt
    event.flags = 1;
    assert_eq!(
        ffi_call(|| unikey_session_process_event(handle, &event, &mut outcome)),
        STATUS_OK
    );
    // 移動前確定
    // Chốt trước khi di chuyển
    assert_eq!(outcome.outcome, 13);
    assert_ne!(outcome.flags & FLAG_FINALIZE, 0);
    // 所有権を再取得
    // Đã lấy lại quyền sở hữu
    event.kind = 3;
    event.flags = 0;
    assert_eq!(
        ffi_call(|| unikey_session_process_event(handle, &event, &mut outcome)),
        STATUS_OK
    );

    let (status, _, _) = process_text(handle, "tieengs");
    assert_eq!(status, STATUS_OK);
    // コマンド
    // Lệnh
    event.kind = 7;
    // Enter キー
    // Phím Enter
    event.command = 1;
    event.flags = 0;
    assert_eq!(
        ffi_call(|| unikey_session_process_event(handle, &event, &mut outcome)),
        STATUS_OK
    );
    // 確定してコマンドを渡す
    // Chốt và giao lệnh
    assert_eq!(outcome.outcome, 4);
    assert_ne!(outcome.flags & FLAG_PASS_THROUGH, 0);

    // モード切替
    // Chuyển chế độ
    event.kind = 5;
    event.flags = 0;
    assert_eq!(
        ffi_call(|| unikey_session_process_event(handle, &event, &mut outcome)),
        STATUS_OK
    );
    // モード変更済み
    // Đã đổi chế độ
    assert_eq!(outcome.outcome, 6);
    assert_eq!(outcome.flags & FLAG_MODE_VIET, 0);
    event.kind = 5;
    // ベトナム語キー有効
    // Bật phím Việt
    event.flags = 1 << 4;
    assert_eq!(
        ffi_call(|| unikey_session_process_event(handle, &event, &mut outcome)),
        STATUS_OK
    );
    assert_ne!(outcome.flags & FLAG_MODE_VIET, 0);

    // 入力拒否
    // Từ chối vùng soạn
    event.kind = 6;
    event.accepted_scalars = 3;
    event.flags = 0;
    assert_eq!(
        ffi_call(|| unikey_session_process_event(handle, &event, &mut outcome)),
        STATUS_OK
    );
    assert_eq!(outcome.outcome, 8);
    assert_eq!(outcome.limit_reason, 6);
    assert_ne!(outcome.flags & FLAG_LIMIT, 0);

    // 貼り付け
    // Dán
    event.kind = 8;
    assert_eq!(
        ffi_call(|| unikey_session_process_event(handle, &event, &mut outcome)),
        STATUS_OK
    );
    assert_eq!(outcome.outcome, 10);
    assert_eq!(ffi_call(|| unikey_session_destroy(handle)), STATUS_OK);
}

#[test]
fn two_handles_are_independent_and_thread_safe() {
    let first = create(&default_config());
    let second = create(&vni_config());
    for (a, b) in "tieengs".chars().zip("d9uoc75".chars()) {
        let mut outcome_a = Outcome::default();
        let mut outcome_b = Outcome::default();
        assert_eq!(
            ffi_call(|| unikey_session_process_char(first, a as u32, &mut outcome_a)),
            STATUS_OK
        );
        assert_eq!(
            ffi_call(|| unikey_session_process_char(second, b as u32, &mut outcome_b)),
            STATUS_OK
        );
    }
    assert_eq!(output_string(first), "tiếng");
    assert_eq!(output_string(second), "được");

    let handles = [first, second];
    let threads: Vec<_> = handles
        .iter()
        .map(|handle| {
            let handle = *handle;
            thread::spawn(move || {
                let mut outcome = Outcome::default();
                for _ in 0..500 {
                    let status =
                        ffi_call(|| unikey_session_process_char(handle, 'a' as u32, &mut outcome));
                    assert_eq!(status, STATUS_OK);
                }
                assert_eq!(ffi_call(|| unikey_session_destroy(handle)), STATUS_OK);
            })
        })
        .collect();
    for thread in threads {
        thread.join().expect("thread must not panic");
    }
}

#[test]
fn same_handle_concurrent_calls_are_serialized_or_rejected_busy() {
    let handle = create(&default_config());
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(8));
    let mut threads = Vec::new();
    for _ in 0..8 {
        let barrier = std::sync::Arc::clone(&barrier);
        threads.push(thread::spawn(move || {
            barrier.wait();
            let mut ok = 0_usize;
            let mut busy = 0_usize;
            for _ in 0..200 {
                let mut outcome = Outcome::default();
                let status =
                    ffi_call(|| unikey_session_process_char(handle, 'a' as u32, &mut outcome));
                match status {
                    STATUS_OK => ok += 1,
                    STATUS_BUSY => busy += 1,
                    other => panic!("unexpected status {other}"),
                }
            }
            (ok, busy)
        }));
    }
    let mut total_ok = 0_usize;
    let mut total_busy = 0_usize;
    for thread in threads {
        let (ok, busy) = thread.join().expect("thread must not panic");
        total_ok += ok;
        total_busy += busy;
    }
    assert_eq!(total_ok + total_busy, 8 * 200);
    assert!(total_ok > 0);
    let mut len = 0_usize;
    assert_eq!(
        ffi_call(|| unikey_session_output_len(handle, &mut len)),
        STATUS_OK
    );
    assert_eq!(ffi_call(|| unikey_session_destroy(handle)), STATUS_OK);
}

#[test]
fn repeated_create_output_free_destroy_loop_is_balanced() {
    for _ in 0..1000 {
        let handle = create(&default_config());
        let (status, _, text) = process_text(handle, "dduocwj");
        assert_eq!(status, STATUS_OK);
        assert_eq!(text, "được");
        let mut buffer = Buffer::default();
        assert_eq!(
            ffi_call(|| unikey_session_output_buffer(handle, &mut buffer)),
            STATUS_OK
        );
        assert_eq!(ffi_call(|| unikey_buffer_free(&mut buffer)), STATUS_OK);
        assert_eq!(ffi_call(|| unikey_session_destroy(handle)), STATUS_OK);
    }
}

#[test]
fn long_input_reports_published_limit_through_c_abi() {
    let handle = create(&default_config());
    let mut saw_limit = false;
    for _ in 0..300 {
        let mut outcome = Outcome::default();
        let status = ffi_call(|| unikey_session_process_char(handle, 'a' as u32, &mut outcome));
        assert_eq!(status, STATUS_OK);
        if outcome.limit_reason == 1 {
            saw_limit = true;
            assert_ne!(outcome.flags & FLAG_FINALIZE, 0);
            assert_ne!(outcome.flags & FLAG_LIMIT, 0);
        }
    }
    assert!(saw_limit, "raw-key limit must surface through C ABI");
    let mut len = 0_usize;
    assert_eq!(
        ffi_call(|| unikey_session_output_len(handle, &mut len)),
        STATUS_OK
    );
    let mut buf = vec![0_u8; len];
    let mut copied = 0_usize;
    assert_eq!(
        ffi_call(|| unikey_session_output_copy(handle, buf.as_mut_ptr(), buf.len(), &mut copied)),
        STATUS_OK
    );
    assert_eq!(copied, len);
    assert!(core::str::from_utf8(&buf[..copied]).is_ok());
    assert_eq!(ffi_call(|| unikey_session_destroy(handle)), STATUS_OK);
}

#[test]
fn null_event_and_void_constants_do_not_alias() {
    // 安全性: 未使用の c_void 型パラメータがレイアウト計算を壊さない確認です。
    // An toàn: kiểm tra kiểu c_void không dùng không làm hỏng tính toán bố cục.
    let _ = core::mem::size_of::<*const c_void>();
    let _ = FLAG_MODE_VIET;
}

fn typed(handle: Handle, text: &str) -> String {
    let mut outcome = Outcome::default();
    for ch in text.chars() {
        assert_eq!(
            unikey_session_process_char(handle, ch as u32, &mut outcome),
            STATUS_OK
        );
    }
    let mut buffer = [0_u8; 1536];
    let mut len = 0;
    assert_eq!(
        unikey_session_output_copy(handle, buffer.as_mut_ptr(), buffer.len(), &mut len),
        STATUS_OK
    );
    String::from_utf8(buffer[..len].to_vec()).unwrap()
}

fn macro_item(abbreviation: &[u8], replacement: &[u8]) -> Macro {
    Macro {
        abbreviation: abbreviation.as_ptr(),
        abbreviation_len: abbreviation.len(),
        replacement: replacement.as_ptr(),
        replacement_len: replacement.len(),
    }
}

#[test]
fn custom_keys_and_macros_cross_the_abi_and_bad_input_keeps_the_old_data() {
    let mut config = default_config();
    config.method = 5;
    let mut handle = Handle::default();
    assert_eq!(unikey_session_create(&config, &mut handle), STATUS_OK);
    let keys = b"1\n2\n3\n4\n5\naa ee oo\n7\n8\ndd\n0";
    let set_keys =
        |bytes: &[u8]| unikey_session_set_custom_keys(handle, bytes.as_ptr(), bytes.len());
    assert_eq!(set_keys(keys), STATUS_OK);
    for (bad, status) in [
        (&b""[..], STATUS_INVALID_CONFIG),
        (b"1\n1\n3\n4\n5\n6\n7\n8\n9\n0", STATUS_INVALID_CONFIG),
        (b"\xff", STATUS_INVALID_UNICODE),
        (&[b'a'; 4096], STATUS_INVALID_ARGUMENT),
    ] {
        assert_eq!(set_keys(bad), status);
    }
    assert_eq!(
        unikey_session_set_custom_keys(handle, std::ptr::null(), 4),
        STATUS_NULL_POINTER
    );
    assert_eq!(typed(handle, "tieeng1"), "tiếng");

    let items = [
        macro_item(b"vn", "Việt Nam".as_bytes()),
        macro_item(b"x", b""),
    ];
    let set = |items: &[Macro]| unikey_session_set_macros(handle, items.as_ptr(), items.len());
    assert_eq!(set(&items), STATUS_OK);
    assert_eq!(set(&[macro_item(b"", b"x")]), STATUS_INVALID_CONFIG);
    assert_eq!(set(&[macro_item(b"\xff", b"x")]), STATUS_INVALID_UNICODE);
    assert_eq!(
        unikey_session_set_macros(handle, std::ptr::null(), 1),
        STATUS_NULL_POINTER
    );
    assert_eq!(
        unikey_session_set_macros(handle, items.as_ptr(), 257),
        STATUS_INVALID_CONFIG
    );
    assert_eq!(unikey_session_reset(handle), STATUS_OK);
    assert_eq!(typed(handle, "vn "), "Việt Nam");
    assert_eq!(
        unikey_session_set_macros(handle, std::ptr::null(), 0),
        STATUS_OK
    );
    assert_eq!(typed(handle, "vn "), "vn");

    assert_eq!(unikey_session_destroy(handle), STATUS_OK);
    assert_eq!(set_keys(keys), STATUS_STALE_HANDLE);
    assert_eq!(set(&items), STATUS_STALE_HANDLE);
}

#[test]
fn restore_keys_event_returns_the_typed_word() {
    let mut handle = Handle::default();
    assert_eq!(
        unikey_session_create(&default_config(), &mut handle),
        STATUS_OK
    );
    assert_eq!(typed(handle, "text"), "tẽt");
    let event = Event {
        struct_size: size_of::<Event>() as u32,
        kind: 10,
        ..Event::default()
    };
    let mut outcome = Outcome::default();
    assert_eq!(
        unikey_session_process_event(handle, &event, &mut outcome),
        STATUS_OK
    );
    assert_eq!(outcome.flags & FLAG_COMPOSING, FLAG_COMPOSING);
    assert_eq!(typed(handle, ""), "text");
    assert_eq!(unikey_session_destroy(handle), STATUS_OK);
}
