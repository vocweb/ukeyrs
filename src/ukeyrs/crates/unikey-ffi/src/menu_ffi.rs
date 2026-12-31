//! C ABI の入力ソースメニュースナップショットとアクション適用です。
//! Ảnh chụp menu nguồn nhập và áp dụng thao tác qua C ABI.

use ukeyrs_config::{InputMode, Language};
use ukeyrs_platform::menu::{
    MenuCheckState, MenuEntry, MenuEntryAction, MenuNode, MenuPlatform, MenuSpec, label_text,
};

use crate::config_store::{
    UnikeyConfigStoreHandle, map_config_error, with_slot, write_u32_optional,
};
use crate::error::Status;

/// メニュー C ABI のバージョンです。
/// Phiên bản C ABI của menu.
pub const MENU_ABI_VERSION: u32 = 1;
/// スナップショットに収める最大エントリ数です。
/// Số mục tối đa trong ảnh chụp.
pub const MENU_MAX_ENTRIES: usize = 32;
/// ラベルの最大 UTF-8 バイト数です。
/// Số byte UTF-8 tối đa của nhãn.
pub const MENU_LABEL_BYTES: usize = 128;
/// ショートカット表示の最大トークン数です。
/// Số token tối đa của hiển thị tổ hợp phím.
pub const MENU_SHORTCUT_TOKENS: usize = 4;
/// 1 トークンの最大 UTF-8 バイト数です。
/// Số byte UTF-8 tối đa của một token.
pub const MENU_SHORTCUT_TOKEN_BYTES: usize = 12;

/// セクション見出しの種別コードです。
/// Mã loại tiêu đề mục.
pub const MENU_KIND_SECTION_HEADER: u32 = 0;
/// 通常項目の種別コードです。
/// Mã loại mục thường.
pub const MENU_KIND_ITEM: u32 = 1;
/// サブメニューを持つ項目の種別コードです。
/// Mã loại mục có menu con.
pub const MENU_KIND_SUBMENU: u32 = 2;
/// 区切り線の種別コードです。
/// Mã loại đường phân cách.
pub const MENU_KIND_SEPARATOR: u32 = 3;
/// UKeyRs 所有の項目を表す所有者コードです。
/// Mã chủ sở hữu cho mục do UKeyRs quản lý.
pub const MENU_OWNER_USER: u32 = 0;
/// OS 所有の項目を表す所有者コードです。
/// Mã chủ sở hữu cho mục do hệ điều hành quản lý.
pub const MENU_OWNER_SYSTEM: u32 = 1;
/// 親なし（トップレベル）を表すインデックスです。
/// Chỉ số thể hiện không có mục cha (cấp cao nhất).
pub const MENU_NO_PARENT: u32 = u32::MAX;

/// メニューの 1 エントリを表す固定長レイアウトです。
/// Bố cục cố định biểu diễn một mục menu.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnikeyMenuSnapshotEntry {
    /// エントリ種別。
    /// Loại mục.
    pub kind: u32,
    /// 所有者。
    /// Chủ sở hữu.
    pub owner: u32,
    /// 操作 ID（見出し・区切り線は 0）。
    /// Mã thao tác (0 với tiêu đề/đường phân cách).
    pub action_id: u32,
    /// チェック状態（1 ならチェック済み）。
    /// Trạng thái đánh dấu (1 nếu đã chọn).
    pub checked: u32,
    /// 有効状態（1 なら有効）。
    /// Trạng thái kích hoạt (1 nếu đang bật).
    pub enabled: u32,
    /// 親エントリのインデックス（トップレベルは `MENU_NO_PARENT`）。
    /// Chỉ số mục cha (`MENU_NO_PARENT` nếu cấp cao nhất).
    pub parent_index: u32,
    /// 階層の深さ。
    /// Độ sâu phân cấp.
    pub depth: u32,
    /// 有効なショートカットトークン数。
    /// Số token tổ hợp phím hợp lệ.
    pub shortcut_count: u32,
    /// ラベルの UTF-8 バイト数。
    /// Số byte UTF-8 của nhãn.
    pub label_len: u32,
    /// ラベルの UTF-8 バイト列。
    /// Dãy byte UTF-8 của nhãn.
    pub label: [u8; MENU_LABEL_BYTES],
    /// 各ショートカットトークンのバイト数。
    /// Số byte của từng token tổ hợp phím.
    pub shortcut_len: [u8; MENU_SHORTCUT_TOKENS],
    /// ショートカットトークンのバイト列。
    /// Dãy byte của các token tổ hợp phím.
    pub shortcut_tokens: [[u8; MENU_SHORTCUT_TOKEN_BYTES]; MENU_SHORTCUT_TOKENS],
}

impl Default for UnikeyMenuSnapshotEntry {
    fn default() -> Self {
        Self {
            kind: 0,
            owner: 0,
            action_id: 0,
            checked: 0,
            enabled: 0,
            parent_index: MENU_NO_PARENT,
            depth: 0,
            shortcut_count: 0,
            label_len: 0,
            label: [0; MENU_LABEL_BYTES],
            shortcut_len: [0; MENU_SHORTCUT_TOKENS],
            shortcut_tokens: [[0; MENU_SHORTCUT_TOKEN_BYTES]; MENU_SHORTCUT_TOKENS],
        }
    }
}

/// 現在の設定から構築したメニュー全体のスナップショットです。
/// Ảnh chụp toàn bộ menu được dựng từ cấu hình hiện tại.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnikeyMenuSnapshot {
    /// この構造体のバイト数。
    /// Số byte của cấu trúc này.
    pub struct_size: u32,
    /// メニュー ABI バージョン。
    /// Phiên bản ABI menu.
    pub abi_version: u32,
    /// ロケール（0: vi, 1: en）。
    /// Ngôn ngữ (0: vi, 1: en).
    pub locale: u32,
    /// プラットフォーム（0: macOS, 1: Windows, 2: Linux）。
    /// Nền tảng (0: macOS, 1: Windows, 2: Linux).
    pub platform: u32,
    /// 有効なエントリ数。
    /// Số mục hợp lệ.
    pub entry_count: u32,
    /// バッファ制限で切り詰めた場合は 1。
    /// Là 1 nếu đã cắt bớt do giới hạn bộ đệm.
    pub truncated: u32,
    /// エントリ配列。
    /// Mảng các mục.
    pub entries: [UnikeyMenuSnapshotEntry; MENU_MAX_ENTRIES],
}

impl Default for UnikeyMenuSnapshot {
    fn default() -> Self {
        Self {
            struct_size: core::mem::size_of::<Self>() as u32,
            abi_version: MENU_ABI_VERSION,
            locale: 0,
            platform: 0,
            entry_count: 0,
            truncated: 0,
            entries: [UnikeyMenuSnapshotEntry::default(); MENU_MAX_ENTRIES],
        }
    }
}

struct Builder {
    snapshot: UnikeyMenuSnapshot,
}

impl Builder {
    fn new() -> Self {
        Self {
            snapshot: UnikeyMenuSnapshot::default(),
        }
    }

    fn copy_text(buffer: &mut [u8; MENU_LABEL_BYTES], text: &str) -> (u32, bool) {
        let bytes = text.as_bytes();
        let truncated = bytes.len() > MENU_LABEL_BYTES;
        let mut length = bytes.len().min(MENU_LABEL_BYTES);
        while length > 0 && !text.is_char_boundary(length) {
            length -= 1;
        }
        buffer[..length].copy_from_slice(&bytes[..length]);
        (length as u32, truncated)
    }

    fn copy_token(buffer: &mut [u8; MENU_SHORTCUT_TOKEN_BYTES], token: &str) -> (u8, bool) {
        let bytes = token.as_bytes();
        let truncated = bytes.len() > MENU_SHORTCUT_TOKEN_BYTES;
        let mut length = bytes.len().min(MENU_SHORTCUT_TOKEN_BYTES);
        while length > 0 && !token.is_char_boundary(length) {
            length -= 1;
        }
        buffer[..length].copy_from_slice(&bytes[..length]);
        (length as u8, truncated)
    }

    #[allow(clippy::too_many_arguments)]
    fn push(
        &mut self,
        kind: u32,
        owner: u32,
        action_id: u32,
        checked: u32,
        enabled: u32,
        parent_index: u32,
        depth: u32,
        label: &str,
        shortcut: Option<&[String]>,
    ) -> Option<u32> {
        let index = self.snapshot.entry_count as usize;
        if index >= MENU_MAX_ENTRIES {
            self.snapshot.truncated = 1;
            return None;
        }
        let mut entry = UnikeyMenuSnapshotEntry {
            kind,
            owner,
            action_id,
            checked,
            enabled,
            parent_index,
            depth,
            ..Default::default()
        };
        let (label_len, label_truncated) = Self::copy_text(&mut entry.label, label);
        entry.label_len = label_len;
        if label_truncated {
            self.snapshot.truncated = 1;
        }
        if let Some(tokens) = shortcut {
            let mut count = 0_usize;
            for token in tokens {
                if count >= MENU_SHORTCUT_TOKENS {
                    self.snapshot.truncated = 1;
                    break;
                }
                let (token_len, token_truncated) =
                    Self::copy_token(&mut entry.shortcut_tokens[count], token);
                entry.shortcut_len[count] = token_len;
                if token_truncated {
                    self.snapshot.truncated = 1;
                }
                count += 1;
            }
            entry.shortcut_count = count as u32;
        }
        self.snapshot.entries[index] = entry;
        self.snapshot.entry_count += 1;
        Some(index as u32)
    }

    fn push_item(&mut self, entry: &MenuEntry, parent_index: u32, depth: u32) {
        if self.snapshot.entry_count as usize >= MENU_MAX_ENTRIES {
            self.snapshot.truncated = 1;
            return;
        }
        let kind = if entry.submenu.is_empty() {
            MENU_KIND_ITEM
        } else {
            MENU_KIND_SUBMENU
        };
        let owner = match entry.action {
            MenuEntryAction::Action(_) => MENU_OWNER_USER,
            MenuEntryAction::System(_) => MENU_OWNER_SYSTEM,
        };
        let label = label_text(self.locale_language(), entry.label_key);
        let shortcut = entry
            .shortcut
            .as_ref()
            .map(|display| display.tokens.as_slice());
        let Some(index) = self.push(
            kind,
            owner,
            entry.action.id(),
            u32::from(entry.check == MenuCheckState::Checked),
            u32::from(entry.enabled),
            parent_index,
            depth,
            &label,
            shortcut,
        ) else {
            return;
        };
        for child in &entry.submenu {
            self.push_item(child, index, depth + 1);
        }
    }

    fn locale_language(&self) -> Language {
        if self.snapshot.locale == 0 {
            Language::Vi
        } else {
            Language::En
        }
    }

    fn build(mut self, spec: &MenuSpec) -> UnikeyMenuSnapshot {
        self.snapshot.locale = match spec.locale {
            Language::Vi => 0,
            Language::En => 1,
        };
        self.snapshot.platform = match spec.platform {
            MenuPlatform::MacOs => 0,
            MenuPlatform::Windows => 1,
            MenuPlatform::Linux => 2,
        };
        for node in &spec.nodes {
            match node {
                MenuNode::SectionHeader { owner, label_key } => {
                    let owner_code = match owner {
                        ukeyrs_platform::menu::MenuOwner::User => MENU_OWNER_USER,
                        ukeyrs_platform::menu::MenuOwner::System => MENU_OWNER_SYSTEM,
                    };
                    let label = label_text(spec.locale, label_key);
                    let _ = self.push(
                        MENU_KIND_SECTION_HEADER,
                        owner_code,
                        0,
                        0,
                        0,
                        MENU_NO_PARENT,
                        0,
                        &label,
                        None,
                    );
                }
                MenuNode::Separator => {
                    let _ = self.push(MENU_KIND_SEPARATOR, 0, 0, 0, 0, MENU_NO_PARENT, 0, "", None);
                }
                MenuNode::Item(entry) => self.push_item(entry, MENU_NO_PARENT, 0),
            }
        }
        self.snapshot
    }
}

fn platform_from_code(code: u32) -> Option<MenuPlatform> {
    match code {
        0 => Some(MenuPlatform::MacOs),
        1 => Some(MenuPlatform::Windows),
        2 => Some(MenuPlatform::Linux),
        _ => None,
    }
}

/// メニュー C ABI のバージョンを返します。
/// Trả về phiên bản C ABI của menu.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_menu_abi_version() -> u32 {
    MENU_ABI_VERSION
}

/// 設定ストアの現在設定からメニュースナップショットを書き出します。
/// Ghi ảnh chụp menu từ cấu hình hiện tại của kho cấu hình.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_menu_snapshot(
    store: UnikeyConfigStoreHandle,
    platform: u32,
    out_snapshot: *mut UnikeyMenuSnapshot,
) -> i32 {
    crate::ffi_call(|| {
        if out_snapshot.is_null() {
            return Err(Status::NullPointer);
        }
        let Some(platform) = platform_from_code(platform) else {
            return Err(Status::InvalidArgument);
        };
        with_slot(store, |slot| {
            let config = slot.channel.snapshot();
            let spec = MenuSpec::from_config(&config, platform);
            let snapshot = Builder::new().build(&spec);
            // 安全性: 呼び出し元が書き込み可能なスナップショット領域を渡します。
            // An toàn: Nơi gọi truyền vùng ảnh chụp có thể ghi.
            unsafe {
                out_snapshot.write(snapshot);
            }
            Ok(())
        })
    })
}

/// メニュー操作を設定へ反映し、成功時の改訂番号を返します。
/// Áp dụng thao tác menu vào cấu hình và trả về bản sửa đổi khi thành công.
#[unsafe(no_mangle)]
pub extern "C" fn unikey_menu_apply_action(
    store: UnikeyConfigStoreHandle,
    action_id: u32,
    out_revision: *mut u32,
) -> i32 {
    crate::ffi_call(|| {
        with_slot(store, |slot| {
            let apply: fn(&mut ukeyrs_config::AppConfig) = match action_id {
                1 => |config| config.mode = InputMode::Vietnamese,
                2 => |config| config.mode = InputMode::Direct,
                3 => |config| config.typing_method = ukeyrs_config::TypingMethod::Telex,
                4 => |config| config.typing_method = ukeyrs_config::TypingMethod::Vni,
                5 => |config| config.charset = ukeyrs_config::Charset::UnicodeNfc,
                _ => return Err(Status::InvalidArgument),
            };
            for _ in 0..5 {
                let current = slot.store.load().map_err(map_config_error)?.config;
                match slot.store.update(current.revision, |config| {
                    apply(config);
                    config.validate()?;
                    Ok(())
                }) {
                    Ok(updated) => {
                        if let Err(code) = slot.channel.apply_recovered(&updated) {
                            return Err(if code == ukeyrs_config::RejectCode::UnsupportedSchema {
                                Status::UnsupportedSchema
                            } else {
                                Status::InvalidConfig
                            });
                        }
                        write_u32_optional(out_revision, low_u32(updated.revision))?;
                        return Ok(());
                    }
                    Err(ukeyrs_config::ConfigError::RevisionConflict { .. }) => continue,
                    Err(error) => return Err(map_config_error(error)),
                }
            }
            Err(Status::Busy)
        })
    })
}

fn low_u32(value: u64) -> u32 {
    (value & 0xFFFF_FFFF) as u32
}
