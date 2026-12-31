//! C ABI の設定ストア（ファイル読み込み・検証・スナップショット・IPC・監視）です。
//! Kho cấu hình C ABI (đọc tệp, xác thực, ảnh chụp, IPC và theo dõi).

use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex, MutexGuard};

use ukeyrs_config::{
    AppConfig, Charset as ConfigCharset, ConfigChannel, ConfigError, ConfigIpcServer, ConfigPaths,
    ConfigStore, ConfigWatch, InputMode, IpcEndpoint, IpcError, LoadOutcome, RejectCode,
    RevisionGate, ToneStyle, TypingMethod as ConfigTypingMethod,
};
use unikey_core::{CONFIG_SCHEMA_VERSION, Charset, TypingConfig, TypingMethod};

use crate::config::{self, CONFIG_SIZE, CONFIG_SNAPSHOT_SIZE, UnikeyConfig, UnikeyConfigSnapshot};
use crate::error::Status;

/// 設定ストア C ABI のバージョンです。
/// Phiên bản C ABI của kho cấu hình.
pub const CONFIG_STORE_ABI_VERSION: u32 = 1;

/// 設定ストア警告コード: なし。
/// Mã cảnh báo kho cấu hình: không có.
pub const CONFIG_WARNING_NONE: u32 = 0;
/// 設定ストア警告コード: 破損ファイルを退避した。
/// Mã cảnh báo kho cấu hình: đã cách ly tệp hỏng.
pub const CONFIG_WARNING_CORRUPT: u32 = 1;
/// 設定ストア警告コード: 旧スキーマから移行した。
/// Mã cảnh báo kho cấu hình: đã di trú từ lược đồ cũ.
pub const CONFIG_WARNING_MIGRATED: u32 = 2;

/// 設定ストアの世代付き不透明ハンドルです。
/// Handle trong suốt có thế hệ của kho cấu hình.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnikeyConfigStoreHandle {
    pub(crate) opaque: u64,
}

pub(crate) struct StoreSlot {
    pub(crate) store: ConfigStore,
    pub(crate) paths: ConfigPaths,
    pub(crate) channel: Arc<ConfigChannel>,
    pub(crate) ipc: Mutex<Option<ConfigIpcServer>>,
    pub(crate) watch: Mutex<Option<ConfigWatch>>,
}

struct SlotEntry {
    generation: u32,
    slot: Option<Arc<StoreSlot>>,
}

#[derive(Default)]
struct StoreRegistry {
    slots: Vec<SlotEntry>,
}

static STORE_REGISTRY: LazyLock<Mutex<StoreRegistry>> =
    LazyLock::new(|| Mutex::new(StoreRegistry::default()));

fn lock_registry() -> Result<MutexGuard<'static, StoreRegistry>, Status> {
    STORE_REGISTRY.lock().map_err(|_| Status::InternalPanic)
}

fn next_generation(previous: u32) -> u32 {
    let next = previous.wrapping_add(1);
    if next == 0 { 1 } else { next }
}

fn create_slot(slot: Arc<StoreSlot>) -> Result<UnikeyConfigStoreHandle, Status> {
    let mut registry = lock_registry()?;
    if let Some(index) = registry.slots.iter().position(|entry| entry.slot.is_none()) {
        let entry = &mut registry.slots[index];
        let generation = next_generation(entry.generation);
        entry.generation = generation;
        entry.slot = Some(slot);
        return pack_handle(index, generation);
    }
    let index = registry.slots.len();
    let generation = 1_u32;
    let handle = pack_handle(index, generation)?;
    registry.slots.push(SlotEntry {
        generation,
        slot: Some(slot),
    });
    Ok(handle)
}

fn pack_handle(index: usize, generation: u32) -> Result<UnikeyConfigStoreHandle, Status> {
    let index32 = u32::try_from(index).map_err(|_| Status::InternalPanic)?;
    Ok(UnikeyConfigStoreHandle {
        opaque: (u64::from(generation) << 32) | u64::from(index32),
    })
}

fn lookup_slot(handle: UnikeyConfigStoreHandle) -> Result<Arc<StoreSlot>, Status> {
    if handle.opaque == 0 {
        return Err(Status::InvalidHandle);
    }
    let index = (handle.opaque & 0xFFFF_FFFF) as usize;
    let generation = (handle.opaque >> 32) as u32;
    if generation == 0 {
        return Err(Status::InvalidHandle);
    }
    let registry = lock_registry()?;
    let Some(entry) = registry.slots.get(index) else {
        return Err(Status::InvalidHandle);
    };
    if entry.generation != generation {
        return Err(Status::StaleHandle);
    }
    let Some(slot) = entry.slot.as_ref() else {
        return Err(Status::StaleHandle);
    };
    Ok(Arc::clone(slot))
}

pub(crate) fn with_slot<T>(
    handle: UnikeyConfigStoreHandle,
    operation: impl FnOnce(&Arc<StoreSlot>) -> Result<T, Status>,
) -> Result<T, Status> {
    let slot = lookup_slot(handle)?;
    operation(&slot)
}

pub(crate) fn map_config_error(error: ConfigError) -> Status {
    match error {
        ConfigError::Schema(ukeyrs_config::SchemaError::UnsupportedSchema { .. }) => {
            Status::UnsupportedSchema
        }
        ConfigError::Schema(_) => Status::InvalidConfig,
        ConfigError::Io(_) | ConfigError::Path(_) | ConfigError::QuarantineFailed { .. } => {
            Status::IoError
        }
        ConfigError::RevisionConflict { .. } | ConfigError::RevisionOverflow => {
            Status::InvalidConfig
        }
    }
}

fn map_ipc_error(error: IpcError) -> Status {
    match error {
        IpcError::InvalidConfig(ukeyrs_config::SchemaError::UnsupportedSchema { .. }) => {
            Status::UnsupportedSchema
        }
        IpcError::InvalidConfig(_) | IpcError::Rejected(RejectCode::InvalidConfig) => {
            Status::InvalidConfig
        }
        IpcError::Rejected(RejectCode::UnsupportedSchema) => Status::UnsupportedSchema,
        IpcError::Rejected(RejectCode::StaleRevision) => Status::InvalidArgument,
        IpcError::Rejected(_) | IpcError::Malformed(_) | IpcError::InvalidEndpoint(_) => {
            Status::InvalidArgument
        }
        IpcError::AlreadyRunning => Status::Busy,
        IpcError::Io(_) | IpcError::TooLarge { .. } | IpcError::Timeout => Status::IoError,
    }
}

fn warning_code(outcome: &LoadOutcome) -> u32 {
    match &outcome.warning {
        None => CONFIG_WARNING_NONE,
        Some(ukeyrs_config::ConfigWarning::CorruptFileQuarantined { .. }) => CONFIG_WARNING_CORRUPT,
        Some(ukeyrs_config::ConfigWarning::Migrated { .. }) => CONFIG_WARNING_MIGRATED,
    }
}

fn resolve_paths(ptr: *const u8, len: usize) -> Result<ConfigPaths, Status> {
    if len == 0 {
        if !ptr.is_null() {
            return Err(Status::InvalidArgument);
        }
        return ConfigPaths::resolve().map_err(|_| Status::InvalidArgument);
    }
    if ptr.is_null() {
        return Err(Status::NullPointer);
    }
    if len > 4096 {
        return Err(Status::InvalidArgument);
    }
    // 安全性: 呼び出し元が len バイトの有効な UTF-8 パス領域を渡します。
    // An toàn: Nơi gọi truyền vùng đường dẫn UTF-8 hợp lệ dài len byte.
    let bytes = unsafe { core::slice::from_raw_parts(ptr, len) };
    let text = core::str::from_utf8(bytes).map_err(|_| Status::InvalidArgument)?;
    if text.contains('\0') {
        return Err(Status::InvalidArgument);
    }
    Ok(ConfigPaths::from_dir(PathBuf::from(text)))
}

fn resolve_endpoint(
    ptr: *const u8,
    len: usize,
    paths: &ConfigPaths,
) -> Result<IpcEndpoint, Status> {
    if len == 0 {
        if !ptr.is_null() {
            return Err(Status::InvalidArgument);
        }
        return Ok(paths.ipc_endpoint());
    }
    if ptr.is_null() {
        return Err(Status::NullPointer);
    }
    if len > 512 {
        return Err(Status::InvalidArgument);
    }
    // 安全性: 呼び出し元が len バイトの有効な UTF-8 端点領域を渡します。
    // An toàn: Nơi gọi truyền vùng điểm cuối UTF-8 hợp lệ dài len byte.
    let bytes = unsafe { core::slice::from_raw_parts(ptr, len) };
    let text = core::str::from_utf8(bytes).map_err(|_| Status::InvalidArgument)?;
    IpcEndpoint::new(text).map_err(|_| Status::InvalidArgument)
}

pub(crate) fn write_u32_optional(ptr: *mut u32, value: u32) -> Result<(), Status> {
    if ptr.is_null() {
        return Ok(());
    }
    // 安全性: 呼び出し元が書き込み可能な u32 領域を渡します。
    // An toàn: Nơi gọi truyền vùng u32 có thể ghi.
    unsafe {
        ptr.write(value);
    }
    Ok(())
}

fn typing_method_from_config(method: ConfigTypingMethod) -> TypingMethod {
    match method {
        // M4 拡張方式は M1 ブリッジでは Telex にフォールバックします。
        // Kiểu M4 mở rộng quay về Telex trên cầu nối M1.
        ConfigTypingMethod::Telex | ConfigTypingMethod::SimpleTelex | ConfigTypingMethod::Viqr => {
            TypingMethod::Telex
        }
        ConfigTypingMethod::Vni => TypingMethod::Vni,
    }
}

fn charset_from_config(charset: ConfigCharset) -> Charset {
    match charset {
        // M4 の出力文字集合は M1 ブリッジでは UTF-8 NFC にフォールバックします。
        // Bảng mã M4 quay về UTF-8 NFC trên cầu nối M1.
        ConfigCharset::UnicodeNfc
        | ConfigCharset::UnicodeNfd
        | ConfigCharset::Tcvn3Abc
        | ConfigCharset::VniWindows
        | ConfigCharset::Viqr => Charset::Utf8Nfc,
    }
}

impl TryFrom<&AppConfig> for UnikeyConfig {
    type Error = i32;

    fn try_from(app: &AppConfig) -> Result<Self, Self::Error> {
        config_snapshot(app)
            .map(|snapshot| snapshot.config)
            .map_err(|status| status as i32)
    }
}

fn config_snapshot(app: &AppConfig) -> Result<UnikeyConfigSnapshot, Status> {
    let core = TypingConfig {
        method: typing_method_from_config(app.typing_method),
        modern_style: app.tone_style == ToneStyle::Modern,
        free_marking: app.flexible_marks,
        spell_check: app.spell_check,
        auto_restore: app.auto_restore,
        viet_key: app.mode == InputMode::Vietnamese,
        charset: charset_from_config(app.charset),
    };
    core.validate().map_err(|_| Status::InvalidConfig)?;
    let revision = low_revision(app.revision);
    let config = UnikeyConfig {
        struct_size: CONFIG_SIZE,
        schema_version: CONFIG_SCHEMA_VERSION,
        method: core.method.as_abi(),
        modern_style: u32::from(core.modern_style),
        free_marking: u32::from(core.free_marking),
        spell_check: u32::from(core.spell_check),
        auto_restore: u32::from(core.auto_restore),
        viet_key: u32::from(core.viet_key),
        charset: core.charset.as_abi(),
        revision,
    };
    let generation = low_revision(app.revision);
    let snapshot = UnikeyConfigSnapshot {
        struct_size: CONFIG_SNAPSHOT_SIZE,
        schema_version: CONFIG_SCHEMA_VERSION,
        generation,
        config,
    };
    Ok(snapshot)
}

fn low_revision(revision: u64) -> u32 {
    (revision & 0xFFFF_FFFF) as u32
}

/// 設定ストア C ABI のバージョンを返します。
/// Trả về phiên bản C ABI của kho cấu hình.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_config_store_abi_version() -> u32 {
    CONFIG_STORE_ABI_VERSION
}

/// 設定ストアを開き、検証済み設定をメモリへ保持します。
/// Mở kho cấu hình và giữ cấu hình đã xác thực trong bộ nhớ.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_config_store_open(
    config_dir_utf8: *const u8,
    config_dir_len: usize,
    out_handle: *mut UnikeyConfigStoreHandle,
    out_warning: *mut u32,
) -> i32 {
    crate::ffi_call(|| {
        if out_handle.is_null() {
            return Err(Status::NullPointer);
        }
        let paths = resolve_paths(config_dir_utf8, config_dir_len)?;
        let store = ConfigStore::new(paths.clone());
        let outcome = store.load().map_err(map_config_error)?;
        let warning = warning_code(&outcome);
        let channel = Arc::new(ConfigChannel::new(outcome.config));
        let slot = Arc::new(StoreSlot {
            store,
            paths,
            channel,
            ipc: Mutex::new(None),
            watch: Mutex::new(None),
        });
        let handle = create_slot(slot)?;
        write_u32_optional(out_warning, warning)?;
        // 安全性: 呼び出し元が書き込み可能なハンドル領域を渡します。
        // An toàn: Nơi gọi truyền vùng handle có thể ghi.
        unsafe {
            out_handle.write(handle);
        }
        Ok(())
    })
}

/// 設定ストアを閉じ、IPC と監視を停止してハンドルを無効化します。
/// Đóng kho cấu hình, dừng IPC và theo dõi rồi vô hiệu hóa handle.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_config_store_close(handle: UnikeyConfigStoreHandle) -> i32 {
    crate::ffi_call(|| {
        if handle.opaque == 0 {
            return Err(Status::InvalidHandle);
        }
        let index = (handle.opaque & 0xFFFF_FFFF) as usize;
        let generation = (handle.opaque >> 32) as u32;
        let slot = {
            let mut registry = lock_registry()?;
            let Some(entry) = registry.slots.get_mut(index) else {
                return Err(Status::InvalidHandle);
            };
            if entry.generation != generation || entry.slot.is_none() {
                return Err(Status::StaleHandle);
            }
            entry.slot.take()
        };
        if let Some(slot) = slot {
            if let Ok(mut ipc) = slot.ipc.lock()
                && let Some(server) = ipc.take()
            {
                server.shutdown();
            }
            if let Ok(mut watch) = slot.watch.lock() {
                let _ = watch.take();
            }
        }
        Ok(())
    })
}

/// ディスクから再読み込みし、より新しい設定なら適用します。
/// Đọc lại từ đĩa và áp dụng nếu cấu hình mới hơn.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_config_store_reload(
    handle: UnikeyConfigStoreHandle,
    out_changed: *mut u32,
) -> i32 {
    crate::ffi_call(|| {
        with_slot(handle, |slot| {
            let outcome = slot.store.load().map_err(map_config_error)?;
            let recovered = matches!(
                outcome.warning,
                Some(ukeyrs_config::ConfigWarning::CorruptFileQuarantined { .. })
            );
            let result = if recovered {
                slot.channel.apply_recovered(&outcome.config)
            } else {
                slot.channel.apply(&outcome.config)
            };
            let changed = match result {
                Ok(_) => 1_u32,
                Err(RejectCode::StaleRevision) => 0_u32,
                Err(_) => return Err(Status::InvalidConfig),
            };
            write_u32_optional(out_changed, changed)
        })
    })
}

/// メモリ上の現在設定スナップショットをコピーします。
/// Sao chép ảnh chụp cấu hình hiện tại trong bộ nhớ.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_config_store_snapshot(
    handle: UnikeyConfigStoreHandle,
    out_snapshot: *mut UnikeyConfigSnapshot,
) -> i32 {
    crate::ffi_call(|| {
        if out_snapshot.is_null() {
            return Err(Status::NullPointer);
        }
        with_slot(handle, |slot| {
            let app = slot.channel.snapshot();
            let snapshot = config_snapshot(&app)?;
            config::write_snapshot(out_snapshot, snapshot)
        })
    })
}

/// 設定同期 IPC の待受を開始します。端点が NULL/0 なら既定パスを使います。
/// Bắt đầu lắng nghe IPC đồng bộ cấu hình; NULL/0 dùng đường dẫn mặc định.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_config_store_start_ipc(
    handle: UnikeyConfigStoreHandle,
    endpoint_utf8: *const u8,
    endpoint_len: usize,
) -> i32 {
    crate::ffi_call(|| {
        with_slot(handle, |slot| {
            let endpoint = resolve_endpoint(endpoint_utf8, endpoint_len, &slot.paths)?;
            let mut guard = slot.ipc.lock().map_err(|_| Status::InternalPanic)?;
            if guard.is_some() {
                return Err(Status::Busy);
            }
            let server = ConfigIpcServer::start(endpoint, Arc::clone(&slot.channel))
                .map_err(map_ipc_error)?;
            *guard = Some(server);
            Ok(())
        })
    })
}

/// 設定同期 IPC の待受を停止します。
/// Dừng lắng nghe IPC đồng bộ cấu hình.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_config_store_stop_ipc(handle: UnikeyConfigStoreHandle) -> i32 {
    crate::ffi_call(|| {
        with_slot(handle, |slot| {
            let mut guard = slot.ipc.lock().map_err(|_| Status::InternalPanic)?;
            if let Some(server) = guard.take() {
                server.shutdown();
            }
            Ok(())
        })
    })
}

/// 監視フォールバックを開始します。
/// Bắt đầu theo dõi tệp dự phòng.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_config_store_start_watch(handle: UnikeyConfigStoreHandle) -> i32 {
    crate::ffi_call(|| {
        with_slot(handle, |slot| {
            let mut guard = slot.watch.lock().map_err(|_| Status::InternalPanic)?;
            if guard.is_some() {
                return Err(Status::Busy);
            }
            let gate = Arc::new(RevisionGate::new(slot.channel.revision()));
            let channel = Arc::clone(&slot.channel);
            let watch = ConfigWatch::start(slot.store.clone(), gate, move |outcome| {
                let recovered = matches!(
                    outcome.warning,
                    Some(ukeyrs_config::ConfigWarning::CorruptFileQuarantined { .. })
                );
                if recovered {
                    let _ = channel.apply_recovered(&outcome.config);
                } else {
                    let _ = channel.apply(&outcome.config);
                }
            })
            .map_err(map_config_error)?;
            *guard = Some(watch);
            Ok(())
        })
    })
}

/// 監視フォールバックを停止します。
/// Dừng theo dõi tệp dự phòng.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_config_store_stop_watch(handle: UnikeyConfigStoreHandle) -> i32 {
    crate::ffi_call(|| {
        with_slot(handle, |slot| {
            let mut guard = slot.watch.lock().map_err(|_| Status::InternalPanic)?;
            let _ = guard.take();
            Ok(())
        })
    })
}
