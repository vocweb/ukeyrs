//! unikey-ffi の C ABI を安全に呼ぶための最小ラッパーです。
//! Lớp bọc tối thiểu gọi C ABI unikey-ffi một cách an toàn.

use ukeyrs_config::{AppConfig, Charset, InputMode, ToneStyle, TypingMethod};

use crate::BridgeError;
use crate::event_mapper::HostCommandKind;

/// 決定テキストの最大 UTF-8 バイト数です。コアの `MAX_OUTPUT_BYTES` と一致させます。
/// Số byte UTF-8 tối đa của văn bản trong quyết định, khớp `MAX_OUTPUT_BYTES` của lõi.
pub const MAX_DECISION_TEXT: usize = 1536;

/// unikey-ffi の設定レイアウトと一致させた生構造体です。
/// Cấu trúc thô khớp bố cục cấu hình của unikey-ffi.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RawConfig {
    pub struct_size: u32,
    pub schema_version: u32,
    pub method: u32,
    pub modern_style: u32,
    pub free_marking: u32,
    pub spell_check: u32,
    pub auto_restore: u32,
    pub viet_key: u32,
    pub charset: u32,
    pub revision: u32,
}

impl RawConfig {
    /// アプリ設定を C ABI 設定レイアウトへ写像します。
    /// Ánh xạ cấu hình ứng dụng sang bố cục cấu hình C ABI.
    #[must_use]
    pub fn from_app(app: &AppConfig) -> Self {
        let method = match app.typing_method {
            TypingMethod::Telex => 1,
            TypingMethod::Vni => 2,
            TypingMethod::SimpleTelex => 3,
            TypingMethod::Viqr => 4,
            TypingMethod::Custom => 5,
        };
        let charset = match app.charset {
            Charset::UnicodeNfc => 1,
            Charset::UnicodeNfd => 2,
            Charset::Tcvn3Abc => 3,
            Charset::VniWindows => 4,
            Charset::Viqr => 5,
        };
        Self {
            struct_size: core::mem::size_of::<Self>() as u32,
            schema_version: 1,
            method,
            modern_style: u32::from(app.tone_style == ToneStyle::Modern),
            free_marking: u32::from(app.flexible_marks),
            spell_check: u32::from(app.spell_check),
            auto_restore: u32::from(app.auto_restore),
            viet_key: u32::from(app.mode == InputMode::Vietnamese),
            charset,
            revision: (app.revision & 0xFFFF_FFFF) as u32,
        }
    }
}

const _: () = assert!(core::mem::size_of::<RawConfig>() == 40);

/// unikey-ffi の結果レイアウトです。
/// Bố cục kết quả của unikey-ffi.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RawOutcome {
    pub outcome: u32,
    pub flags: u32,
    pub limit_reason: u32,
    pub reserved: u32,
}

const OUTCOME_FLAG_CONSUMED: u32 = 1 << 0;
const OUTCOME_FLAG_FINALIZE: u32 = 1 << 1;
const OUTCOME_FLAG_CANCEL: u32 = 1 << 2;
const OUTCOME_FLAG_MODE_VIET: u32 = 1 << 4;
const OUTCOME_FLAG_COMPOSING: u32 = 1 << 5;

impl RawOutcome {
    /// キーまたはイベントが消費されたか返します。
    /// Trả về phím hoặc sự kiện đã được tiêu thụ hay chưa.
    #[must_use]
    pub const fn consumed(self) -> bool {
        self.flags & OUTCOME_FLAG_CONSUMED != 0
    }

    /// 所有テキストを確定すべきか返します。
    /// Trả về văn bản đang sở hữu có cần chốt hay không.
    #[must_use]
    pub const fn finalize(self) -> bool {
        self.flags & OUTCOME_FLAG_FINALIZE != 0
    }

    /// 一時状態を破棄すべきか返します。
    /// Trả về trạng thái tạm có cần hủy hay không.
    #[must_use]
    pub const fn cancel(self) -> bool {
        self.flags & OUTCOME_FLAG_CANCEL != 0
    }

    /// 処理後のベトナム語モードです。
    /// Chế độ tiếng Việt sau xử lý.
    #[must_use]
    pub const fn mode_viet(self) -> bool {
        self.flags & OUTCOME_FLAG_MODE_VIET != 0
    }

    /// 所有中の入力が残っているか返します。
    /// Trả về phiên còn sở hữu vùng soạn khác rỗng hay không.
    #[must_use]
    pub const fn composing(self) -> bool {
        self.flags & OUTCOME_FLAG_COMPOSING != 0
    }
}

/// 処理結果種別の定数です。
/// Hằng số loại kết quả xử lý.
pub mod outcome_code {
    /// 構成中。
    /// Đang soạn.
    pub const COMPOSE: u32 = 1;
    /// 区切り文字の前に確定。
    /// Chốt trước dấu phân cách.
    pub const COMMIT_BEFORE_SEPARATOR: u32 = 2;
    /// 区切り文字を含めて確定。
    /// Chốt bao gồm dấu phân cách.
    pub const COMMIT_INCLUDING_SEPARATOR: u32 = 3;
    /// 確定してコマンドを渡す。
    /// Chốt rồi giao lệnh.
    pub const COMMIT_AND_HAND_COMMAND: u32 = 4;
    /// モード変更。
    /// Đổi chế độ.
    pub const MODE_CHANGED: u32 = 6;
    /// キャンセル。
    /// Hủy.
    pub const CANCELED: u32 = 7;
    /// 構成拒否。
    /// Từ chối vùng soạn.
    pub const COMPOSITION_REJECTED: u32 = 8;
    /// 保護。
    /// Được bảo vệ.
    pub const PROTECTED: u32 = 9;
    /// 貼り付け通過。
    /// Dán đi qua.
    pub const PASTE_PASS_THROUGH: u32 = 10;
    /// 制限到達。
    /// Chạm giới hạn.
    pub const LIMIT_REACHED: u32 = 11;
    /// 無視。
    /// Bỏ qua.
    pub const IGNORED: u32 = 12;
    /// 移動前確定。
    /// Chốt trước khi di chuyển.
    pub const COMMIT_BEFORE_MOVE: u32 = 13;
}

/// unikey-ffi のホストイベントレイアウトです。
/// Bố cục sự kiện chủ phiên của unikey-ffi.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RawEvent {
    pub struct_size: u32,
    pub kind: u32,
    pub flags: u32,
    pub command: u32,
    pub accepted_scalars: u32,
    pub reserved: u32,
}

const EVENT_KIND_MODE_TOGGLE: u32 = 5;
const EVENT_KIND_COMMAND: u32 = 7;
const EVENT_KIND_PASTE: u32 = 8;

const EVENT_FLAG_AUTO_REPEAT: u32 = 1 << 1;
const EVENT_FLAG_HOST_CANCEL: u32 = 1 << 2;
const EVENT_FLAG_VIET_KEY: u32 = 1 << 4;

impl RawEvent {
    fn new(kind: u32, flags: u32, command: u32, accepted_scalars: u32) -> Self {
        Self {
            struct_size: core::mem::size_of::<Self>() as u32,
            kind,
            flags,
            command,
            accepted_scalars,
            reserved: 0,
        }
    }

    /// モード切替イベントを作ります。
    /// Tạo sự kiện chuyển chế độ.
    #[must_use]
    pub fn mode_toggle(viet_key: bool, auto_repeat: bool) -> Self {
        let mut flags = 0;
        if auto_repeat {
            flags |= EVENT_FLAG_AUTO_REPEAT;
        }
        if viet_key {
            flags |= EVENT_FLAG_VIET_KEY;
        }
        Self::new(EVENT_KIND_MODE_TOGGLE, flags, 0, 0)
    }

    /// ホストコマンドイベントを作ります。
    /// Tạo sự kiện lệnh chủ phiên.
    #[must_use]
    pub fn command(kind: HostCommandKind, host_cancel: bool) -> Self {
        Self::new(
            EVENT_KIND_COMMAND,
            if host_cancel {
                EVENT_FLAG_HOST_CANCEL
            } else {
                0
            },
            kind as u32,
            0,
        )
    }

    /// 貼り付けイベントを作ります。
    /// Tạo sự kiện dán.
    #[must_use]
    pub fn paste() -> Self {
        Self::new(EVENT_KIND_PASTE, 0, 0, 0)
    }
}

/// unikey-ffi の世代付きセッションハンドルです。
/// Handle phiên có thế hệ của unikey-ffi.
#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct RawHandle {
    opaque: u64,
}

/// unikey-ffi の省略入力項目レイアウトです。
/// Bố cục mục gõ tắt của unikey-ffi.
#[repr(C)]
struct RawMacro {
    abbreviation: *const u8,
    abbreviation_len: usize,
    replacement: *const u8,
    replacement_len: usize,
}

// 安全性: これらのシンボルは unikey-ffi が C ABI v1 として公開しており、レイアウトは
// ヘッダーおよび unikey-ffi の C ハーネスと一致させています。
// An toàn: các ký hiệu này do unikey-ffi công bố theo C ABI v1, bố cục khớp header
// và bộ kiểm thử C của unikey-ffi.
unsafe extern "C" {
    safe fn unikey_config_validate(config: *const RawConfig) -> i32;
    safe fn unikey_session_create(config: *const RawConfig, out_handle: *mut RawHandle) -> i32;
    safe fn unikey_session_destroy(handle: RawHandle) -> i32;
    safe fn unikey_session_reset(handle: RawHandle) -> i32;
    safe fn unikey_session_update_config(
        handle: RawHandle,
        config: *const RawConfig,
        out_revision: *mut u32,
    ) -> i32;
    safe fn unikey_session_set_custom_keys(
        handle: RawHandle,
        keys_utf8: *const u8,
        keys_len: usize,
    ) -> i32;
    safe fn unikey_session_set_macros(
        handle: RawHandle,
        items: *const RawMacro,
        count: usize,
    ) -> i32;
    safe fn unikey_session_process_char(
        handle: RawHandle,
        codepoint: u32,
        out_outcome: *mut RawOutcome,
    ) -> i32;
    safe fn unikey_session_process_backspace(
        handle: RawHandle,
        out_outcome: *mut RawOutcome,
    ) -> i32;
    safe fn unikey_session_process_event(
        handle: RawHandle,
        event: *const RawEvent,
        out_outcome: *mut RawOutcome,
    ) -> i32;
    safe fn unikey_session_output_len(handle: RawHandle, out_len: *mut usize) -> i32;
    safe fn unikey_session_output_copy(
        handle: RawHandle,
        buf: *mut u8,
        cap: usize,
        out_len: *mut usize,
    ) -> i32;
}

/// コアセッションへの安全なラッパーです。
/// Lớp bọc an toàn cho phiên lõi.
pub struct CoreSession {
    handle: RawHandle,
}

impl CoreSession {
    /// 設定からコアセッションを作ります。
    /// Tạo phiên lõi từ cấu hình.
    pub fn create(config: &AppConfig) -> Result<Self, BridgeError> {
        let raw = RawConfig::from_app(config);
        let status = unikey_config_validate(&raw);
        if status != 0 {
            return Err(BridgeError::Core(status));
        }
        let mut handle = RawHandle::default();
        let status = unikey_session_create(&raw, &mut handle);
        if status != 0 || handle.opaque == 0 {
            return Err(BridgeError::Core(status));
        }
        let mut session = Self { handle };
        session.apply_user_data(config)?;
        Ok(session)
    }

    /// 利用者定義キーと省略入力をコアへ渡します。省略入力が無効なら内容を渡しません。
    /// Chuyển phím tự định nghĩa và gõ tắt vào lõi. Khi tắt gõ tắt thì không chuyển nội dung.
    fn apply_user_data(&mut self, config: &AppConfig) -> Result<(), BridgeError> {
        if config.typing_method == TypingMethod::Custom {
            let keys = config.custom_method.keys.join("\n");
            let status = unikey_session_set_custom_keys(self.handle, keys.as_ptr(), keys.len());
            if status != 0 {
                // 壊れたキー設定でも入力を止めず、設定を書き換えずに基準方式へ戻します。
                // Bảng phím hỏng không được làm ngừng gõ; quay về kiểu cơ sở và giữ nguyên cấu hình đã lưu.
                let base = AppConfig {
                    typing_method: match config.custom_method.base {
                        TypingMethod::Custom => TypingMethod::Telex,
                        base => base,
                    },
                    ..config.clone()
                };
                let raw = RawConfig::from_app(&base);
                check(unikey_session_update_config(
                    self.handle,
                    &raw,
                    core::ptr::null_mut(),
                ))?;
            }
        }
        let items: Vec<RawMacro> = if config.macros.enabled {
            config
                .macros
                .entries
                .iter()
                .map(|entry| RawMacro {
                    abbreviation: entry.abbreviation.as_ptr(),
                    abbreviation_len: entry.abbreviation.len(),
                    replacement: entry.replacement.as_ptr(),
                    replacement_len: entry.replacement.len(),
                })
                .collect()
        } else {
            Vec::new()
        };
        check(unikey_session_set_macros(
            self.handle,
            items.as_ptr(),
            items.len(),
        ))
    }

    /// 設定を再作成なしで更新します。
    /// Cập nhật cấu hình mà không tạo lại phiên.
    pub fn update_config(&mut self, config: &AppConfig) -> Result<u32, BridgeError> {
        let raw = RawConfig::from_app(config);
        let mut revision = 0_u32;
        let status = unikey_session_update_config(self.handle, &raw, &mut revision);
        if status != 0 {
            return Err(BridgeError::Core(status));
        }
        self.apply_user_data(config)?;
        Ok(revision)
    }

    /// 一時状態を初期化します。
    /// Đặt lại trạng thái tạm thời.
    pub fn reset(&mut self) -> Result<(), BridgeError> {
        let status = unikey_session_reset(self.handle);
        if status != 0 {
            return Err(BridgeError::Core(status));
        }
        Ok(())
    }

    /// 1 文字を処理します。
    /// Xử lý một ký tự.
    pub fn process_char(&mut self, ch: char) -> Result<RawOutcome, BridgeError> {
        let mut outcome = RawOutcome::default();
        let status = unikey_session_process_char(self.handle, ch as u32, &mut outcome);
        if status != 0 {
            return Err(BridgeError::Core(status));
        }
        Ok(outcome)
    }

    /// Backspace を処理します。
    /// Xử lý Backspace.
    pub fn process_backspace(&mut self) -> Result<RawOutcome, BridgeError> {
        let mut outcome = RawOutcome::default();
        let status = unikey_session_process_backspace(self.handle, &mut outcome);
        if status != 0 {
            return Err(BridgeError::Core(status));
        }
        Ok(outcome)
    }

    /// ホストイベントを処理します。
    /// Xử lý sự kiện chủ phiên.
    pub fn process_event(&mut self, event: &RawEvent) -> Result<RawOutcome, BridgeError> {
        let mut outcome = RawOutcome::default();
        let status = unikey_session_process_event(self.handle, event, &mut outcome);
        if status != 0 {
            return Err(BridgeError::Core(status));
        }
        Ok(outcome)
    }

    /// 所有テキストを呼び出し元バッファへコピーします。
    /// Sao chép văn bản đang sở hữu vào bộ đệm của nơi gọi.
    pub fn output_into(&self, buffer: &mut [u8]) -> Result<usize, BridgeError> {
        let mut length = 0_usize;
        let status = unikey_session_output_len(self.handle, &mut length);
        if status != 0 {
            return Err(BridgeError::Core(status));
        }
        if length > buffer.len() {
            return Err(BridgeError::Core(8));
        }
        let mut written = 0_usize;
        let status = unikey_session_output_copy(
            self.handle,
            buffer.as_mut_ptr(),
            buffer.len(),
            &mut written,
        );
        if status != 0 {
            return Err(BridgeError::Core(status));
        }
        Ok(written)
    }

    /// コアセッションを破棄します。
    /// Hủy phiên lõi.
    pub fn destroy(&mut self) {
        if self.handle.opaque != 0 {
            let _ = unikey_session_destroy(self.handle);
            self.handle = RawHandle::default();
        }
    }
}

impl Drop for CoreSession {
    fn drop(&mut self) {
        self.destroy();
    }
}

fn check(status: i32) -> Result<(), BridgeError> {
    if status == 0 {
        Ok(())
    } else {
        Err(BridgeError::Core(status))
    }
}

/// リンクされた unikey-ffi の ABI を確認します。
/// Kiểm tra ABI unikey-ffi đã liên kết.
pub fn verify_ffi_abi() -> Result<(), BridgeError> {
    let version = unikey_ffi::unikey_ffi_abi_version();
    if version == 1 {
        Ok(())
    } else {
        Err(BridgeError::Core(version as i32))
    }
}
