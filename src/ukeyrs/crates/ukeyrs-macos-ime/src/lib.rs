//! macOS InputMethodKit 用のブリッジと C ABI です。
//! Cầu nối và C ABI cho InputMethodKit trên macOS.

#![forbid(unsafe_op_in_unsafe_fn)]

use std::fmt;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

use ukeyrs_config::{ConfigError, ConfigPaths, IpcError, RejectCode};

pub mod bridge;
pub mod client_guard;
pub mod commands;
pub mod composition;
pub mod event_mapper;
pub mod host_signals;
pub mod menu;
pub mod sensitivity;
pub mod shortcut;

mod config_sync;
mod raw_ffi;
mod session_registry;

pub use bridge::{BridgeEngine, ClientState, Decision, DecisionAction};
pub use config_sync::ConfigSyncOptions;
pub use event_mapper::{HostCommandKind, KeyEventKind, MappedEvent, RawKeyEvent};
pub use session_registry::SessionHandle;

/// ブリッジ操作のエラーです。
/// Lỗi của thao tác cầu nối.
#[derive(Debug)]
pub enum BridgeError {
    /// 設定ストアのエラー。
    /// Lỗi kho cấu hình.
    Config(ConfigError),
    /// 設定チャネルが要求を拒否しました。
    /// Kênh cấu hình từ chối yêu cầu.
    ConfigRejected(RejectCode),
    /// IPC のエラー。
    /// Lỗi IPC.
    Ipc(IpcError),
    /// コア FFI のエラーコード。
    /// Mã lỗi FFI lõi.
    Core(i32),
    /// セッションが見つかりません。
    /// Không tìm thấy phiên.
    UnknownSession,
    /// セッション世代が一致しません。
    /// Thế hệ phiên không khớp.
    StaleGeneration,
    /// 引数が不正です。
    /// Tham số không hợp lệ.
    InvalidArgument,
    /// 内部不整合です。
    /// Bất nhất quán nội bộ.
    Internal,
}

impl BridgeError {
    /// C ABI のステータスコードへ変換します。
    /// Chuyển thành mã trạng thái C ABI.
    #[must_use]
    pub const fn status_code(&self) -> i32 {
        match self {
            Self::InvalidArgument => STATUS_INVALID_ARGUMENT,
            Self::UnknownSession => STATUS_UNKNOWN_SESSION,
            Self::StaleGeneration => STATUS_STALE_GENERATION,
            Self::Config(_) | Self::ConfigRejected(_) | Self::Ipc(_) => STATUS_CONFIG,
            Self::Core(_) | Self::Internal => STATUS_INTERNAL,
        }
    }
}

impl fmt::Display for BridgeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(error) => write!(f, "config error: {error}"),
            Self::ConfigRejected(code) => write!(f, "config rejected: {code:?}"),
            Self::Ipc(error) => write!(f, "IPC error: {error}"),
            Self::Core(code) => write!(f, "core FFI status {code}"),
            Self::UnknownSession => f.write_str("unknown session"),
            Self::StaleGeneration => f.write_str("stale session generation"),
            Self::InvalidArgument => f.write_str("invalid argument"),
            Self::Internal => f.write_str("internal bridge error"),
        }
    }
}

impl std::error::Error for BridgeError {}

impl From<ConfigError> for BridgeError {
    fn from(value: ConfigError) -> Self {
        Self::Config(value)
    }
}

impl From<IpcError> for BridgeError {
    fn from(value: IpcError) -> Self {
        Self::Ipc(value)
    }
}

/// ブリッジ C ABI のバージョンです。
/// Phiên bản C ABI của cầu nối.
pub const UKEYRS_BRIDGE_ABI_VERSION: u32 = 1;
/// 判断テキストの最大 UTF-8 バイト数です。
/// Số byte UTF-8 tối đa của văn bản quyết định.
pub const UKEYRS_DECISION_TEXT_BYTES: usize = raw_ffi::MAX_DECISION_TEXT;
/// メニュー項目の最大件数です。
/// Số mục menu tối đa.
pub const UKEYRS_MENU_MAX_ENTRIES: usize = 32;
/// メニューラベルの最大バイト数です。
/// Số byte tối đa của nhãn menu.
pub const UKEYRS_MENU_LABEL_BYTES: usize = 160;
/// ショートカット表示の最大バイト数です。
/// Số byte tối đa của hiển thị phím tắt.
pub const UKEYRS_MENU_SHORTCUT_BYTES: usize = 64;

/// ステータス: 成功。
/// Trạng thái: thành công.
pub const STATUS_OK: i32 = 0;
/// ステータス: 引数不正。
/// Trạng thái: tham số không hợp lệ.
pub const STATUS_INVALID_ARGUMENT: i32 = 1;
/// ステータス: NULL ポインタ。
/// Trạng thái: con trỏ NULL.
pub const STATUS_NULL_POINTER: i32 = 2;
/// ステータス: 未知のセッション。
/// Trạng thái: phiên không xác định.
pub const STATUS_UNKNOWN_SESSION: i32 = 3;
/// ステータス: 古い世代。
/// Trạng thái: thế hệ cũ.
pub const STATUS_STALE_GENERATION: i32 = 4;
/// ステータス: 設定エラー。
/// Trạng thái: lỗi cấu hình.
pub const STATUS_CONFIG: i32 = 5;
/// ステータス: 内部エラー。
/// Trạng thái: lỗi nội bộ.
pub const STATUS_INTERNAL: i32 = 6;

#[allow(missing_docs)]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UkeyrsClientState {
    pub supports_unicode: u32,
    pub has_marked: u32,
    pub marked_location: u32,
    pub marked_length: u32,
    pub has_selection: u32,
    pub selection_location: u32,
    pub selection_length: u32,
    pub reserved: u32,
}

#[allow(missing_docs)]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UkeyrsKeyEvent {
    pub kind: u32,
    pub key_code: u32,
    pub modifiers: u32,
    pub is_repeat: u32,
    pub characters_utf8: *const u8,
    pub characters_len: usize,
    pub key_name_utf8: *const u8,
    pub key_name_len: usize,
}

#[allow(missing_docs)]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UkeyrsDecision {
    pub action: u32,
    pub consume: u32,
    pub mode_viet: u32,
    pub menu_changed: u32,
    pub open_target: u32,
    pub flags: u32,
    pub session_id: u64,
    pub generation: u64,
    pub client_token: u64,
    pub text_len: u32,
    pub has_replacement: u32,
    pub replacement_location: u32,
    pub replacement_length: u32,
    pub selection_location: u32,
    pub selection_length: u32,
    pub text: [u8; UKEYRS_DECISION_TEXT_BYTES],
}

#[allow(missing_docs)]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UkeyrsMenuEntry {
    pub kind: u32,
    pub owner: u32,
    pub action_id: u32,
    pub checked: u32,
    pub enabled: u32,
    pub depth: u32,
    pub parent_index: u32,
    pub label: [u8; UKEYRS_MENU_LABEL_BYTES],
    pub shortcut: [u8; UKEYRS_MENU_SHORTCUT_BYTES],
}

#[allow(missing_docs)]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UkeyrsMenuSnapshot {
    pub count: u32,
    pub entries: [UkeyrsMenuEntry; UKEYRS_MENU_MAX_ENTRIES],
}

static ENGINE: LazyLock<Mutex<Option<BridgeEngine>>> = LazyLock::new(|| Mutex::new(None));

fn c_call(call: impl FnOnce() -> i32) -> i32 {
    match catch_unwind(AssertUnwindSafe(call)) {
        Ok(status) => status,
        Err(_) => STATUS_INTERNAL,
    }
}

fn with_engine(
    operation: impl FnOnce(&mut BridgeEngine) -> Result<(), BridgeError>,
) -> Result<(), BridgeError> {
    let mut guard = ENGINE.lock().map_err(|_| BridgeError::Internal)?;
    let engine = guard.as_mut().ok_or(BridgeError::Internal)?;
    operation(engine)
}

fn read_handle(session_id: u64, generation: u64) -> Result<SessionHandle, BridgeError> {
    if session_id == 0 || generation == 0 {
        return Err(BridgeError::UnknownSession);
    }
    Ok(SessionHandle {
        id: session_id,
        generation,
    })
}

fn read_client_state(ptr: *const UkeyrsClientState) -> Result<ClientState, BridgeError> {
    if ptr.is_null() {
        return Err(BridgeError::InvalidArgument);
    }
    // 安全性: 呼び出し元が有効な UkeyrsClientState 領域を渡します。
    // An toàn: nơi gọi truyền vùng UkeyrsClientState hợp lệ.
    let raw = unsafe { ptr.read() };
    let marked = if raw.has_marked != 0 && raw.marked_location != u32::MAX {
        Some(composition::Utf16Range::new(
            raw.marked_location as usize,
            raw.marked_length as usize,
        ))
    } else {
        None
    };
    let selection = if raw.has_selection != 0 && raw.selection_location != u32::MAX {
        Some(composition::Utf16Range::new(
            raw.selection_location as usize,
            raw.selection_length as usize,
        ))
    } else {
        None
    };
    Ok(ClientState {
        supports_unicode: raw.supports_unicode != 0,
        marked,
        selection,
    })
}

fn read_key_event<'a>(ptr: *const UkeyrsKeyEvent) -> Result<RawKeyEvent<'a>, BridgeError> {
    if ptr.is_null() {
        return Err(BridgeError::InvalidArgument);
    }
    // 安全性: 呼び出し元が有効な UkeyrsKeyEvent 領域を渡します。
    // An toàn: nơi gọi truyền vùng UkeyrsKeyEvent hợp lệ.
    let raw = unsafe { ptr.read() };
    let key_code = u16::try_from(raw.key_code).map_err(|_| BridgeError::InvalidArgument)?;
    let characters = if raw.characters_len == 0 {
        if !raw.characters_utf8.is_null() {
            return Err(BridgeError::InvalidArgument);
        }
        ""
    } else {
        if raw.characters_utf8.is_null() || raw.characters_len > 4096 {
            return Err(BridgeError::InvalidArgument);
        }
        // 安全性: 呼び出し元が characters_len バイトの UTF-8 領域を渡します。
        // An toàn: nơi gọi truyền vùng UTF-8 dài characters_len byte.
        let bytes = unsafe { core::slice::from_raw_parts(raw.characters_utf8, raw.characters_len) };
        std::str::from_utf8(bytes).map_err(|_| BridgeError::InvalidArgument)?
    };
    let key_name = if raw.key_name_len == 0 {
        if !raw.key_name_utf8.is_null() {
            return Err(BridgeError::InvalidArgument);
        }
        ""
    } else {
        if raw.key_name_utf8.is_null() || raw.key_name_len > 256 {
            return Err(BridgeError::InvalidArgument);
        }
        // 安全性: 呼び出し元が key_name_len バイトの UTF-8 領域を渡します。
        // An toàn: nơi gọi truyền vùng UTF-8 dài key_name_len byte.
        let bytes = unsafe { core::slice::from_raw_parts(raw.key_name_utf8, raw.key_name_len) };
        std::str::from_utf8(bytes).map_err(|_| BridgeError::InvalidArgument)?
    };
    Ok(RawKeyEvent {
        kind: KeyEventKind::from_code(raw.kind),
        key_code,
        modifiers: shortcut::ModifierFlags::from_bits(raw.modifiers),
        is_repeat: raw.is_repeat != 0,
        characters,
        key_name,
    })
}

fn write_decision(ptr: *mut UkeyrsDecision, decision: &Decision) -> Result<(), BridgeError> {
    if ptr.is_null() {
        return Err(BridgeError::InvalidArgument);
    }
    let mut raw = UkeyrsDecision {
        action: decision.action.code(),
        consume: u32::from(decision.consume),
        mode_viet: u32::from(decision.mode_viet),
        menu_changed: u32::from(decision.menu_changed),
        open_target: decision.open_target,
        flags: decision.flags,
        session_id: decision.session_id,
        generation: decision.generation,
        client_token: decision.client_token,
        text_len: decision.text_len() as u32,
        has_replacement: 0,
        replacement_location: 0,
        replacement_length: 0,
        selection_location: decision.selection_utf16 as u32,
        selection_length: 0,
        text: [0_u8; UKEYRS_DECISION_TEXT_BYTES],
    };
    if let Some(range) = decision.replacement {
        raw.has_replacement = 1;
        raw.replacement_location = range.location as u32;
        raw.replacement_length = range.length as u32;
    }
    let bytes = decision.text_bytes();
    let length = bytes.len().min(raw.text.len());
    raw.text[..length].copy_from_slice(&bytes[..length]);
    // 安全性: 呼び出し元が書き込み可能な UkeyrsDecision 領域を渡します。
    // An toàn: nơi gọi truyền vùng UkeyrsDecision có thể ghi.
    unsafe {
        ptr.write(raw);
    }
    Ok(())
}

fn resolve_config_dir(
    config_dir_utf8: *const u8,
    config_dir_len: usize,
) -> Result<ConfigPaths, BridgeError> {
    if config_dir_len == 0 {
        if !config_dir_utf8.is_null() {
            return Err(BridgeError::InvalidArgument);
        }
        return ConfigPaths::resolve().map_err(|_| BridgeError::InvalidArgument);
    }
    if config_dir_utf8.is_null() || config_dir_len > 4096 {
        return Err(BridgeError::InvalidArgument);
    }
    // 安全性: 呼び出し元が config_dir_len バイトの UTF-8 領域を渡します。
    // An toàn: nơi gọi truyền vùng UTF-8 dài config_dir_len byte.
    let bytes = unsafe { core::slice::from_raw_parts(config_dir_utf8, config_dir_len) };
    let text = std::str::from_utf8(bytes).map_err(|_| BridgeError::InvalidArgument)?;
    if text.contains('\0') {
        return Err(BridgeError::InvalidArgument);
    }
    Ok(ConfigPaths::from_dir(PathBuf::from(text)))
}

fn write_session_handle(out_session_id: *mut u64, out_generation: *mut u64, handle: SessionHandle) {
    // 安全性: 呼び出し元が書き込み可能な出力領域を渡します。
    // An toàn: nơi gọi truyền vùng đầu ra có thể ghi.
    unsafe {
        out_session_id.write(handle.id);
        out_generation.write(handle.generation);
    }
}

fn write_menu_snapshot(out_snapshot: *mut UkeyrsMenuSnapshot, snapshot: &menu::MenuSnapshot) {
    let empty_entry = UkeyrsMenuEntry {
        kind: 0,
        owner: 0,
        action_id: 0,
        checked: 0,
        enabled: 0,
        depth: 0,
        parent_index: u32::MAX,
        label: [0_u8; UKEYRS_MENU_LABEL_BYTES],
        shortcut: [0_u8; UKEYRS_MENU_SHORTCUT_BYTES],
    };
    let mut raw = UkeyrsMenuSnapshot {
        count: 0,
        entries: [empty_entry; UKEYRS_MENU_MAX_ENTRIES],
    };
    let count = snapshot.entries.len().min(UKEYRS_MENU_MAX_ENTRIES);
    raw.count = count as u32;
    for (index, entry) in snapshot.entries.iter().take(count).enumerate() {
        let slot = &mut raw.entries[index];
        slot.kind = entry.kind;
        slot.owner = entry.owner;
        slot.action_id = entry.action_id;
        slot.checked = u32::from(entry.checked);
        slot.enabled = u32::from(entry.enabled);
        slot.depth = entry.depth;
        slot.parent_index = entry
            .parent_index
            .and_then(|parent| u32::try_from(parent).ok())
            .unwrap_or(u32::MAX);
        copy_c_string(&mut slot.label, &entry.label);
        copy_c_string(&mut slot.shortcut, &entry.shortcut);
    }
    // 安全性: 呼び出し元が書き込み可能な UkeyrsMenuSnapshot 領域を渡します。
    // An toàn: nơi gọi truyền vùng UkeyrsMenuSnapshot có thể ghi.
    unsafe {
        out_snapshot.write(raw);
    }
}

fn copy_c_string(destination: &mut [u8], text: &str) {
    destination.fill(0);
    if destination.is_empty() {
        return;
    }
    let bytes = text.as_bytes();
    let mut length = bytes.len().min(destination.len() - 1);
    while length > 0 && !text.is_char_boundary(length) {
        length -= 1;
    }
    destination[..length].copy_from_slice(&bytes[..length]);
}

/// ブリッジ C ABI のバージョンを返します。
/// Trả phiên bản C ABI của cầu nối.
#[unsafe(no_mangle)]
pub extern "C" fn ukeyrs_bridge_abi_version() -> u32 {
    UKEYRS_BRIDGE_ABI_VERSION
}

/// ブリッジを初期化し、設定ディレクトリ・IPC・監視を開始します。
/// Khởi tạo cầu nối, bắt đầu thư mục cấu hình, IPC và theo dõi.
#[unsafe(no_mangle)]
pub extern "C" fn ukeyrs_bridge_init(config_dir_utf8: *const u8, config_dir_len: usize) -> i32 {
    c_call(|| {
        let paths = match resolve_config_dir(config_dir_utf8, config_dir_len) {
            Ok(paths) => paths,
            Err(error) => return error.status_code(),
        };
        let mut guard = match ENGINE.lock() {
            Ok(guard) => guard,
            Err(_) => return STATUS_INTERNAL,
        };
        if let Some(previous) = guard.take() {
            previous.shutdown();
        }
        match BridgeEngine::open(paths, ConfigSyncOptions::default()) {
            Ok(engine) => {
                *guard = Some(engine);
                STATUS_OK
            }
            Err(error) => error.status_code(),
        }
    })
}

/// ブリッジを停止し、IPC と監視を終了します。
/// Dừng cầu nối, kết thúc IPC và theo dõi.
#[unsafe(no_mangle)]
pub extern "C" fn ukeyrs_bridge_shutdown() {
    let _ = c_call(|| {
        if let Ok(mut guard) = ENGINE.lock()
            && let Some(engine) = guard.take()
        {
            engine.shutdown();
        }
        STATUS_OK
    });
}

/// 新しいセッションを作成し、識別子と世代を返します。
/// Tạo phiên mới, trả mã phiên và thế hệ.
#[unsafe(no_mangle)]
pub extern "C" fn ukeyrs_bridge_session_create(
    out_session_id: *mut u64,
    out_generation: *mut u64,
) -> i32 {
    c_call(|| {
        if out_session_id.is_null() || out_generation.is_null() {
            return STATUS_NULL_POINTER;
        }
        let result = with_engine(|engine| {
            let handle = engine.create_session()?;
            write_session_handle(out_session_id, out_generation, handle);
            Ok(())
        });
        match result {
            Ok(()) => STATUS_OK,
            Err(error) => error.status_code(),
        }
    })
}

/// セッションを破棄し、コアハンドルを無効化します。
/// Hủy phiên và vô hiệu hóa handle lõi.
#[unsafe(no_mangle)]
pub extern "C" fn ukeyrs_bridge_session_destroy(session_id: u64, generation: u64) -> i32 {
    c_call(|| {
        let result = with_engine(|engine| {
            let handle = read_handle(session_id, generation)?;
            engine.destroy_session(handle)
        });
        match result {
            Ok(()) => STATUS_OK,
            Err(error) => error.status_code(),
        }
    })
}

/// クライアント有効化を処理します。
/// Xử lý kích hoạt client.
#[unsafe(no_mangle)]
pub extern "C" fn ukeyrs_bridge_activate(
    session_id: u64,
    generation: u64,
    client_token: u64,
    client_state: *const UkeyrsClientState,
    out_decision: *mut UkeyrsDecision,
) -> i32 {
    c_call(|| {
        if out_decision.is_null() {
            return STATUS_NULL_POINTER;
        }
        let handle = match read_handle(session_id, generation) {
            Ok(handle) => handle,
            Err(error) => return error.status_code(),
        };
        let state = match read_client_state(client_state) {
            Ok(state) => state,
            Err(error) => return error.status_code(),
        };
        let result = with_engine(|engine| {
            let decision = engine.activate(handle, client_token, state)?;
            write_decision(out_decision, &decision)
        });
        match result {
            Ok(()) => STATUS_OK,
            Err(error) => error.status_code(),
        }
    })
}

/// クライアント非アクティブを処理します。
/// Xử lý ngừng kích hoạt client.
#[unsafe(no_mangle)]
pub extern "C" fn ukeyrs_bridge_deactivate(
    session_id: u64,
    generation: u64,
    client_token: u64,
    client_state: *const UkeyrsClientState,
    out_decision: *mut UkeyrsDecision,
) -> i32 {
    c_call(|| {
        if out_decision.is_null() {
            return STATUS_NULL_POINTER;
        }
        let handle = match read_handle(session_id, generation) {
            Ok(handle) => handle,
            Err(error) => return error.status_code(),
        };
        let state = match read_client_state(client_state) {
            Ok(state) => state,
            Err(error) => return error.status_code(),
        };
        let result = with_engine(|engine| {
            let decision = engine.deactivate(handle, client_token, state)?;
            write_decision(out_decision, &decision)
        });
        match result {
            Ok(()) => STATUS_OK,
            Err(error) => error.status_code(),
        }
    })
}

/// ホストの確定要求を処理します。
/// Xử lý yêu cầu chốt của chủ phiên.
#[unsafe(no_mangle)]
pub extern "C" fn ukeyrs_bridge_commit_composition(
    session_id: u64,
    generation: u64,
    client_token: u64,
    client_state: *const UkeyrsClientState,
    out_decision: *mut UkeyrsDecision,
) -> i32 {
    c_call(|| {
        if out_decision.is_null() {
            return STATUS_NULL_POINTER;
        }
        let handle = match read_handle(session_id, generation) {
            Ok(handle) => handle,
            Err(error) => return error.status_code(),
        };
        let state = match read_client_state(client_state) {
            Ok(state) => state,
            Err(error) => return error.status_code(),
        };
        let result = with_engine(|engine| {
            let decision = engine.commit_composition(handle, client_token, state)?;
            write_decision(out_decision, &decision)
        });
        match result {
            Ok(()) => STATUS_OK,
            Err(error) => error.status_code(),
        }
    })
}

/// クライアント変更・喪失を処理します。
/// Xử lý đổi hoặc mất client.
#[unsafe(no_mangle)]
pub extern "C" fn ukeyrs_bridge_client_changed(
    session_id: u64,
    generation: u64,
    client_token: u64,
    out_decision: *mut UkeyrsDecision,
) -> i32 {
    c_call(|| {
        if out_decision.is_null() {
            return STATUS_NULL_POINTER;
        }
        let handle = match read_handle(session_id, generation) {
            Ok(handle) => handle,
            Err(error) => return error.status_code(),
        };
        let result = with_engine(|engine| {
            let decision = engine.client_changed(handle, client_token)?;
            write_decision(out_decision, &decision)
        });
        match result {
            Ok(()) => STATUS_OK,
            Err(error) => error.status_code(),
        }
    })
}

/// keyDown を処理し、ホストへ適用する判断を返します。
/// Xử lý keyDown và trả quyết định áp dụng lên chủ phiên.
#[unsafe(no_mangle)]
pub extern "C" fn ukeyrs_bridge_handle_key(
    session_id: u64,
    generation: u64,
    client_token: u64,
    event: *const UkeyrsKeyEvent,
    client_state: *const UkeyrsClientState,
    source_active: u32,
    out_decision: *mut UkeyrsDecision,
) -> i32 {
    c_call(|| {
        if out_decision.is_null() {
            return STATUS_NULL_POINTER;
        }
        let handle = match read_handle(session_id, generation) {
            Ok(handle) => handle,
            Err(error) => return error.status_code(),
        };
        let state = match read_client_state(client_state) {
            Ok(state) => state,
            Err(error) => return error.status_code(),
        };
        let raw_event = match read_key_event(event) {
            Ok(event) => event,
            Err(error) => return error.status_code(),
        };
        let result = with_engine(|engine| {
            let decision =
                engine.handle_key(handle, client_token, &raw_event, state, source_active != 0)?;
            write_decision(out_decision, &decision)
        });
        match result {
            Ok(()) => STATUS_OK,
            Err(error) => error.status_code(),
        }
    })
}

/// メニュー操作を設定とセッションへ適用します。
/// Áp dụng thao tác menu vào cấu hình và phiên.
#[unsafe(no_mangle)]
pub extern "C" fn ukeyrs_bridge_apply_menu_action(
    session_id: u64,
    generation: u64,
    client_token: u64,
    client_state: *const UkeyrsClientState,
    action_id: u32,
    out_decision: *mut UkeyrsDecision,
) -> i32 {
    c_call(|| {
        if out_decision.is_null() {
            return STATUS_NULL_POINTER;
        }
        let handle = match read_handle(session_id, generation) {
            Ok(handle) => handle,
            Err(error) => return error.status_code(),
        };
        let state = match read_client_state(client_state) {
            Ok(state) => state,
            Err(error) => return error.status_code(),
        };
        let result = with_engine(|engine| {
            let decision = engine.apply_menu_action(handle, client_token, state, action_id)?;
            write_decision(out_decision, &decision)
        });
        match result {
            Ok(()) => STATUS_OK,
            Err(error) => error.status_code(),
        }
    })
}

/// 現在設定から構築した IMK メニュースナップショットを書き出します。
/// Ghi ảnh chụp menu IMK dựng từ cấu hình hiện tại.
#[unsafe(no_mangle)]
pub extern "C" fn ukeyrs_bridge_menu_snapshot(out_snapshot: *mut UkeyrsMenuSnapshot) -> i32 {
    c_call(|| {
        if out_snapshot.is_null() {
            return STATUS_NULL_POINTER;
        }
        let result = with_engine(|engine| {
            let snapshot = engine.menu_snapshot()?;
            write_menu_snapshot(out_snapshot, &snapshot);
            Ok(())
        });
        match result {
            Ok(()) => STATUS_OK,
            Err(error) => error.status_code(),
        }
    })
}
