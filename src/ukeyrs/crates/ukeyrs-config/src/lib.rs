//! UKeyRs のバージョン付き設定ストレージ、検証、監視、IPC 契約です。
//! Kho cấu hình có phiên bản, xác thực, theo dõi và hợp đồng IPC của UKeyRs.

mod dir_watch;
mod fs_security;
mod install_request;
pub mod ipc;
pub mod paths;
pub mod schema;
pub mod single_instance;
pub mod store;
pub mod watch;
/// Windows の隔離プロセス用の入力設定。
/// Cấu hình nhập cho tiến trình cô lập trên Windows.
pub mod windows_input;

pub use install_request::{INSTALL_REQUEST_FILE, take_install_request};
pub use ipc::{
    ConfigChannel, ConfigIpcClient, ConfigIpcServer, ConfigVersion, IpcEndpoint, IpcError,
    MAX_MESSAGE_BYTES, RejectCode,
};
pub use paths::{ConfigPaths, PathError};
pub use schema::{
    AppConfig, CONFIG_SCHEMA_VERSION, Charset, CustomMethodConfig, DEFAULT_SHORTCUT_COMBO,
    InputMode, KeyCombo, Language, MAX_CONFIG_BYTES, MAX_MACRO_ABBREVIATION_CHARS,
    MAX_MACRO_ENTRIES, MAX_MACRO_REPLACEMENT_CHARS, MacroConfig, MacroEntry, Modifiers,
    ParsedConfig, SchemaError, ShortcutConfig, ToneStyle, TypingMethod, parse_config_bytes,
    serialize_config,
};
pub use single_instance::{ActivationWatch, SingleInstance};
pub use store::{ConfigError, ConfigStore, ConfigWarning, LoadOutcome};
pub use watch::{ConfigWatch, RevisionGate};
