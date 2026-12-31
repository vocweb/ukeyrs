//! C ABI 設定ストア（開閉・再読込・スナップショット・IPC・監視）のテストです。
//! Kiểm thử kho cấu hình C ABI (mở/đóng, đọc lại, ảnh chụp, IPC và theo dõi).

use std::ffi::{CString, c_int, c_void};
use std::time::{Duration, Instant};

use ukeyrs_config::{
    ConfigPaths, ConfigStore, InputMode, ToneStyle, TypingMethod as ConfigTypingMethod,
};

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
struct StoreHandle {
    opaque: u64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Handle {
    opaque: u64,
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Outcome {
    outcome: u32,
    flags: u32,
    limit_reason: u32,
    reserved: u32,
}

const STATUS_OK: i32 = 0;
const STATUS_INVALID_ARGUMENT: i32 = 1;
const STATUS_NULL_POINTER: i32 = 2;
const STATUS_STALE_HANDLE: i32 = 4;
const STATUS_BUSY: i32 = 5;
const STATUS_IO_ERROR: i32 = 11;
const CONFIG_STORE_ABI_VERSION: u32 = 1;
const CONFIG_WARNING_NONE: u32 = 0;
const CONFIG_WARNING_CORRUPT_FILE: u32 = 1;
const FLAG_PASS_THROUGH: u32 = 1 << 3;

// 安全性: これらのシンボルは unikey-ffi が C ABI v1 として公開しており、レイアウトは C ハーネスの static_assert で検証します。
// An toàn: Các ký hiệu này do unikey-ffi xuất theo C ABI v1, bố cục được bộ kiểm thử C xác nhận bằng static_assert.
unsafe extern "C" {
    safe fn unikey_config_store_abi_version() -> u32;
    safe fn unikey_config_store_open(
        config_dir_utf8: *const u8,
        config_dir_len: usize,
        out_handle: *mut StoreHandle,
        out_warning: *mut u32,
    ) -> i32;
    safe fn unikey_config_store_close(handle: StoreHandle) -> i32;
    safe fn unikey_config_store_reload(handle: StoreHandle, out_changed: *mut u32) -> i32;
    safe fn unikey_config_store_snapshot(handle: StoreHandle, out_snapshot: *mut Snapshot) -> i32;
    safe fn unikey_config_store_start_ipc(
        handle: StoreHandle,
        endpoint_utf8: *const u8,
        endpoint_len: usize,
    ) -> i32;
    safe fn unikey_config_store_stop_ipc(handle: StoreHandle) -> i32;
    safe fn unikey_config_store_start_watch(handle: StoreHandle) -> i32;
    safe fn unikey_config_store_stop_watch(handle: StoreHandle) -> i32;
    safe fn unikey_session_create(config: *const Config, out_handle: *mut Handle) -> i32;
    safe fn unikey_session_destroy(handle: Handle) -> i32;
    safe fn unikey_session_process_char(
        handle: Handle,
        codepoint: u32,
        out_outcome: *mut Outcome,
    ) -> i32;
    safe fn unikey_session_output_len(handle: Handle, out_len: *mut usize) -> i32;
    safe fn unikey_session_output_copy(
        handle: Handle,
        buf: *mut u8,
        cap: usize,
        out_len: *mut usize,
    ) -> i32;
    safe fn unikey_c_config_store_harness(dir_path: *const std::ffi::c_char) -> c_int;
    safe fn unikey_c_abi_harness() -> c_int;
}

fn open_store(dir: &std::path::Path) -> (StoreHandle, u32) {
    let path = dir.to_string_lossy().into_owned();
    let mut handle = StoreHandle::default();
    let mut warning = 99_u32;
    let status =
        ffi_call(|| unikey_config_store_open(path.as_ptr(), path.len(), &mut handle, &mut warning));
    assert_eq!(status, STATUS_OK, "open config store");
    assert_ne!(handle.opaque, 0);
    (handle, warning)
}

fn ffi_call(call: impl FnOnce() -> i32) -> i32 {
    call()
}

fn snapshot(handle: StoreHandle) -> Snapshot {
    let mut out = Snapshot::default();
    assert_eq!(
        ffi_call(|| unikey_config_store_snapshot(handle, &mut out)),
        STATUS_OK
    );
    out
}

#[test]
fn c_harness_compiles_and_runs_config_store_abi() {
    let dir = tempfile::tempdir().unwrap();
    let path = CString::new(dir.path().join("profile").to_string_lossy().as_bytes()).unwrap();
    // 安全性: この C シンボルは安全宣言済みで、NULL 終端のパスと整数の結果だけを扱います。
    // An toàn: Ký hiệu C này được khai báo an toàn, chỉ dùng đường dẫn kết thúc NULL và kết quả số nguyên.
    let status = unikey_c_config_store_harness(path.as_ptr());
    assert_eq!(status, 0, "C harness config store status");
    assert_eq!(ffi_call(|| unikey_c_abi_harness()), 0);
    let _ = core::mem::size_of::<*const c_void>();
}

#[test]
fn abi_version_and_default_snapshot_match_core_layout() {
    assert_eq!(unikey_config_store_abi_version(), CONFIG_STORE_ABI_VERSION);
    assert_eq!(
        core::mem::size_of::<unikey_ffi::UnikeyConfigStoreHandle>(),
        8
    );
    assert_eq!(core::mem::size_of::<unikey_ffi::UnikeyConfigSnapshot>(), 52);
    assert_eq!(core::mem::size_of::<unikey_ffi::UnikeyConfig>(), 40);
    let dir = tempfile::tempdir().unwrap();
    let (handle, warning) = open_store(&dir.path().join("profile"));
    assert_eq!(warning, CONFIG_WARNING_NONE);
    let snap = snapshot(handle);
    assert_eq!(snap.struct_size, core::mem::size_of::<Snapshot>() as u32);
    assert_eq!(snap.schema_version, 1);
    assert_eq!(snap.generation, 0);
    assert_eq!(snap.config.revision, 0);
    assert_eq!(snap.config.method, 1);
    assert_eq!(snap.config.modern_style, 1);
    assert_eq!(snap.config.free_marking, 1);
    assert_eq!(snap.config.spell_check, 1);
    assert_eq!(snap.config.auto_restore, 0);
    assert_eq!(snap.config.viet_key, 1);
    assert_eq!(snap.config.charset, 1);
    assert_eq!(
        ffi_call(|| unikey_config_store_snapshot(handle, std::ptr::null_mut())),
        STATUS_NULL_POINTER
    );
    assert_eq!(ffi_call(|| unikey_config_store_close(handle)), STATUS_OK);
    assert_eq!(
        ffi_call(|| unikey_config_store_close(handle)),
        STATUS_STALE_HANDLE
    );
}

#[test]
fn reload_maps_validated_app_config_to_typing_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let (handle, _) = open_store(&profile);
    let store = ConfigStore::new(ConfigPaths::from_dir(profile));
    let updated = store
        .update(0, |config| {
            config.mode = InputMode::Direct;
            config.typing_method = ConfigTypingMethod::Vni;
            config.tone_style = ToneStyle::Classic;
            config.flexible_marks = false;
            config.spell_check = false;
            config.auto_restore = true;
            Ok(())
        })
        .unwrap();
    assert_eq!(updated.revision, 1);

    let mut changed = 9_u32;
    assert_eq!(
        ffi_call(|| unikey_config_store_reload(handle, &mut changed)),
        STATUS_OK
    );
    assert_eq!(changed, 1);
    let snap = snapshot(handle);
    assert_eq!(snap.config.method, 2);
    assert_eq!(snap.config.modern_style, 0);
    assert_eq!(snap.config.free_marking, 0);
    assert_eq!(snap.config.spell_check, 0);
    assert_eq!(snap.config.auto_restore, 1);
    assert_eq!(snap.config.viet_key, 0);
    assert_eq!(snap.config.charset, 1);
    assert_eq!(snap.config.revision, 1);
    assert_eq!(snap.generation, 1);

    changed = 9_u32;
    assert_eq!(
        ffi_call(|| unikey_config_store_reload(handle, &mut changed)),
        STATUS_OK
    );
    assert_eq!(changed, 0, "same revision is not reported as changed");
    assert_eq!(ffi_call(|| unikey_config_store_close(handle)), STATUS_OK);
}

#[test]
fn ipc_ack_is_followed_by_snapshot_and_next_key_matches_new_mode() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let paths = ConfigPaths::from_dir(profile.clone());
    let store = ConfigStore::new(paths.clone());
    let (handle, _) = open_store(&profile);
    assert_eq!(
        ffi_call(|| unikey_config_store_start_ipc(handle, std::ptr::null(), 0)),
        STATUS_OK
    );

    let first = store
        .update(0, |config| {
            config.mode = InputMode::Vietnamese;
            config.typing_method = ConfigTypingMethod::Telex;
            config.onboarding_completed = true;
            Ok(())
        })
        .unwrap();
    let ack = ukeyrs_config::ConfigIpcClient::notify(
        &paths.ipc_endpoint(),
        &first,
        Duration::from_secs(3),
    )
    .expect("ack for first config");
    assert_eq!(ack, 1);
    let snap = snapshot(handle);
    assert_eq!(snap.config.revision, 1);
    assert_eq!(snap.config.viet_key, 1);

    let mut session = Handle::default();
    assert_eq!(
        ffi_call(|| unikey_session_create(&snap.config, &mut session)),
        STATUS_OK
    );
    for ch in "tieengs".chars() {
        let mut outcome = Outcome::default();
        assert_eq!(
            ffi_call(|| unikey_session_process_char(session, ch as u32, &mut outcome)),
            STATUS_OK
        );
    }
    let mut len = 0_usize;
    assert_eq!(
        ffi_call(|| unikey_session_output_len(session, &mut len)),
        STATUS_OK
    );
    let mut buf = vec![0_u8; len];
    let mut copied = 0_usize;
    assert_eq!(
        ffi_call(|| unikey_session_output_copy(session, buf.as_mut_ptr(), buf.len(), &mut copied)),
        STATUS_OK
    );
    assert_eq!(String::from_utf8(buf).unwrap(), "tiếng");
    assert_eq!(ffi_call(|| unikey_session_destroy(session)), STATUS_OK);

    let second = store
        .update(1, |config| {
            config.mode = InputMode::Direct;
            Ok(())
        })
        .unwrap();
    let ack = ukeyrs_config::ConfigIpcClient::notify(
        &paths.ipc_endpoint(),
        &second,
        Duration::from_secs(3),
    )
    .expect("ack for direct mode");
    assert_eq!(ack, 2);
    let snap = snapshot(handle);
    assert_eq!(snap.config.revision, 2);
    assert_eq!(snap.config.viet_key, 0);

    let mut direct = Handle::default();
    assert_eq!(
        ffi_call(|| unikey_session_create(&snap.config, &mut direct)),
        STATUS_OK
    );
    let mut outcome = Outcome::default();
    assert_eq!(
        ffi_call(|| unikey_session_process_char(direct, 'a' as u32, &mut outcome)),
        STATUS_OK
    );
    assert_ne!(outcome.flags & FLAG_PASS_THROUGH, 0);
    let mut len = 0_usize;
    assert_eq!(
        ffi_call(|| unikey_session_output_len(direct, &mut len)),
        STATUS_OK
    );
    assert_eq!(len, 0);
    assert_eq!(ffi_call(|| unikey_session_destroy(direct)), STATUS_OK);

    assert_eq!(ffi_call(|| unikey_config_store_stop_ipc(handle)), STATUS_OK);
    assert_eq!(ffi_call(|| unikey_config_store_close(handle)), STATUS_OK);
}

#[test]
fn watch_fallback_applies_newer_revision_to_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let (handle, _) = open_store(&profile);
    let store = ConfigStore::new(ConfigPaths::from_dir(profile));
    assert_eq!(
        ffi_call(|| unikey_config_store_start_watch(handle)),
        STATUS_OK
    );
    let updated = store
        .update(0, |config| {
            config.mode = InputMode::Direct;
            Ok(())
        })
        .unwrap();
    assert_eq!(updated.revision, 1);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let snap = snapshot(handle);
        if snap.config.revision == 1 {
            assert_eq!(snap.config.viet_key, 0);
            break;
        }
        if Instant::now() >= deadline {
            panic!("watch fallback did not apply revision 1");
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(
        ffi_call(|| unikey_config_store_stop_watch(handle)),
        STATUS_OK
    );
    assert_eq!(ffi_call(|| unikey_config_store_close(handle)), STATUS_OK);
}

#[test]
fn open_reports_corrupt_file_warning_and_preserves_backup() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    std::fs::create_dir_all(&profile).unwrap();
    std::fs::write(profile.join("config.json"), b"broken").unwrap();
    let (handle, warning) = open_store(&profile);
    assert_eq!(warning, CONFIG_WARNING_CORRUPT_FILE);
    let snap = snapshot(handle);
    assert_eq!(snap.config.revision, 0);
    assert_eq!(snap.config.method, 1);
    assert!(profile.join("config.json.corrupt").exists());
    assert_eq!(ffi_call(|| unikey_config_store_close(handle)), STATUS_OK);
}

#[test]
fn invalid_paths_and_stopped_state_use_typed_statuses() {
    let mut handle = StoreHandle::default();
    let mut warning = 0_u32;
    assert_eq!(
        ffi_call(|| unikey_config_store_open(std::ptr::null(), 3, &mut handle, &mut warning)),
        STATUS_NULL_POINTER
    );
    let dir = tempfile::tempdir().unwrap();
    let (handle, _) = open_store(&dir.path().join("profile"));
    assert_eq!(
        ffi_call(|| unikey_config_store_start_ipc(handle, std::ptr::null(), 0)),
        STATUS_OK
    );
    assert_eq!(
        ffi_call(|| unikey_config_store_start_ipc(handle, std::ptr::null(), 0)),
        STATUS_BUSY
    );
    let nul_endpoint = [0_u8; 1];
    assert_eq!(
        ffi_call(|| unikey_config_store_start_ipc(handle, nul_endpoint.as_ptr(), 1)),
        STATUS_INVALID_ARGUMENT
    );
    assert_eq!(ffi_call(|| unikey_config_store_stop_ipc(handle)), STATUS_OK);
    assert_eq!(
        ffi_call(|| unikey_config_store_start_ipc(handle, std::ptr::null(), 1)),
        STATUS_NULL_POINTER
    );
    assert_eq!(
        ffi_call(|| unikey_config_store_start_ipc(handle, b"/nonexistent/\xff".as_ptr(), 15)),
        STATUS_INVALID_ARGUMENT
    );
    let _ = STATUS_IO_ERROR;
    assert_eq!(ffi_call(|| unikey_config_store_close(handle)), STATUS_OK);
}
