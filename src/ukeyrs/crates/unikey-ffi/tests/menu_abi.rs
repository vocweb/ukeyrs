//! C ABI メニュースナップショットと操作適用のテストです。
//! Kiểm thử ảnh chụp menu C ABI và áp dụng thao tác.

use std::ffi::c_int;

const STATUS_OK: i32 = 0;
const STATUS_INVALID_ARGUMENT: i32 = 1;
const MENU_ABI_VERSION: u32 = 1;
const MENU_MAX_ENTRIES: usize = 32;
const MENU_LABEL_BYTES: usize = 128;
const MENU_SHORTCUT_TOKENS: usize = 4;
const MENU_SHORTCUT_TOKEN_BYTES: usize = 12;
const KIND_SECTION_HEADER: u32 = 0;
const KIND_ITEM: u32 = 1;
const KIND_SUBMENU: u32 = 2;
const KIND_SEPARATOR: u32 = 3;
const OWNER_USER: u32 = 0;
const OWNER_SYSTEM: u32 = 1;
const PLATFORM_MACOS: u32 = 0;
const PLATFORM_LINUX: u32 = 2;
const NO_PARENT: u32 = u32::MAX;

#[repr(C)]
#[derive(Clone, Copy)]
struct Entry {
    kind: u32,
    owner: u32,
    action_id: u32,
    checked: u32,
    enabled: u32,
    parent_index: u32,
    depth: u32,
    shortcut_count: u32,
    label_len: u32,
    label: [u8; MENU_LABEL_BYTES],
    shortcut_len: [u8; MENU_SHORTCUT_TOKENS],
    shortcut_tokens: [[u8; MENU_SHORTCUT_TOKEN_BYTES]; MENU_SHORTCUT_TOKENS],
}

impl Default for Entry {
    fn default() -> Self {
        Self {
            kind: 0,
            owner: 0,
            action_id: 0,
            checked: 0,
            enabled: 0,
            parent_index: NO_PARENT,
            depth: 0,
            shortcut_count: 0,
            label_len: 0,
            label: [0; MENU_LABEL_BYTES],
            shortcut_len: [0; MENU_SHORTCUT_TOKENS],
            shortcut_tokens: [[0; MENU_SHORTCUT_TOKEN_BYTES]; MENU_SHORTCUT_TOKENS],
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct MenuSnapshot {
    struct_size: u32,
    abi_version: u32,
    locale: u32,
    platform: u32,
    entry_count: u32,
    truncated: u32,
    entries: [Entry; MENU_MAX_ENTRIES],
}

impl Default for MenuSnapshot {
    fn default() -> Self {
        Self {
            struct_size: core::mem::size_of::<Self>() as u32,
            abi_version: default_abi(),
            locale: 0,
            platform: 0,
            entry_count: 0,
            truncated: 0,
            entries: [Entry::default(); MENU_MAX_ENTRIES],
        }
    }
}

const fn default_abi() -> u32 {
    MENU_ABI_VERSION
}

#[repr(C)]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct StoreHandle {
    opaque: u64,
}

// 安全性: これらのシンボルは unikey-ffi が C ABI v1 として公開しており、レイアウトは C ハーネスの static_assert で検証します。
// An toàn: Các ký hiệu này do unikey-ffi xuất theo C ABI v1, bố cục được bộ kiểm thử C xác nhận bằng static_assert.
unsafe extern "C" {
    safe fn unikey_config_store_open(
        config_dir_utf8: *const u8,
        config_dir_len: usize,
        out_handle: *mut StoreHandle,
        out_warning: *mut u32,
    ) -> i32;
    safe fn unikey_config_store_close(handle: StoreHandle) -> i32;
    safe fn unikey_menu_abi_version() -> u32;
    safe fn unikey_menu_snapshot(
        store: StoreHandle,
        platform: u32,
        out_snapshot: *mut MenuSnapshot,
    ) -> i32;
    safe fn unikey_menu_apply_action(
        store: StoreHandle,
        action_id: u32,
        out_revision: *mut u32,
    ) -> i32;
    safe fn unikey_c_abi_harness() -> c_int;
}

fn open_store(dir: &std::path::Path) -> StoreHandle {
    let path = dir.to_string_lossy().into_owned();
    let mut handle = StoreHandle::default();
    let mut warning = 99_u32;
    let status = unikey_config_store_open(path.as_ptr(), path.len(), &mut handle, &mut warning);
    assert_eq!(status, STATUS_OK);
    assert_eq!(warning, 0);
    handle
}

fn snapshot(store: StoreHandle, platform: u32) -> MenuSnapshot {
    let mut out = MenuSnapshot::default();
    let status = unikey_menu_snapshot(store, platform, &mut out);
    assert_eq!(status, STATUS_OK);
    out
}

fn label(entry: &Entry) -> String {
    String::from_utf8(entry.label[..entry.label_len as usize].to_vec()).expect("utf8 label")
}

fn shortcut(entry: &Entry) -> Vec<String> {
    (0..entry.shortcut_count as usize)
        .map(|index| {
            let len = entry.shortcut_len[index] as usize;
            String::from_utf8(entry.shortcut_tokens[index][..len].to_vec()).expect("utf8 token")
        })
        .collect()
}

#[test]
fn c_layout_and_harness_sizes_match() {
    assert_eq!(unikey_menu_abi_version(), MENU_ABI_VERSION);
    assert_eq!(core::mem::size_of::<Entry>(), 216);
    assert_eq!(core::mem::size_of::<MenuSnapshot>(), 6936);
    assert_eq!(
        core::mem::size_of::<unikey_ffi::UnikeyMenuSnapshotEntry>(),
        216
    );
    assert_eq!(core::mem::size_of::<unikey_ffi::UnikeyMenuSnapshot>(), 6936);
    assert_eq!(unikey_c_abi_harness(), 0);
}

#[test]
fn linux_spec_snapshot_has_base_order_actions_and_shortcut() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir.path().join("profile"));
    let snap = snapshot(store, PLATFORM_LINUX);
    assert_eq!(snap.struct_size, 6936);
    assert_eq!(snap.abi_version, MENU_ABI_VERSION);
    assert_eq!(snap.platform, PLATFORM_LINUX);
    assert_eq!(snap.locale, 0);
    assert_eq!(snap.entry_count, 13);
    assert_eq!(snap.truncated, 0);

    let entries = &snap.entries[..snap.entry_count as usize];
    assert_eq!(entries[0].kind, KIND_SECTION_HEADER);
    assert_eq!(entries[0].owner, OWNER_USER);
    assert_eq!(label(&entries[0]), "UKeyRs · Chế độ gõ");
    assert_eq!(entries[1].kind, KIND_ITEM);
    assert_eq!(entries[1].action_id, 1);
    assert_eq!(label(&entries[1]), "Tiếng Việt (V)");
    assert_eq!(entries[1].checked, 1);
    assert_eq!(shortcut(&entries[1]), vec!["Ctrl", "Alt", "V"]);
    assert_eq!(entries[2].action_id, 2);
    assert_eq!(entries[2].checked, 0);
    assert_eq!(entries[3].kind, KIND_SEPARATOR);
    assert_eq!(entries[4].kind, KIND_SUBMENU);
    assert_eq!(entries[4].action_id, 3);
    assert_eq!(label(&entries[4]), "Kiểu gõ");
    assert_eq!(entries[5].kind, KIND_ITEM);
    assert_eq!(entries[5].action_id, 3);
    assert_eq!(entries[5].parent_index, 4);
    assert_eq!(entries[5].depth, 1);
    assert_eq!(label(&entries[5]), "Telex");
    assert_eq!(entries[5].checked, 1);
    assert_eq!(entries[6].action_id, 4);
    assert_eq!(entries[6].parent_index, 4);
    assert_eq!(entries[6].checked, 0);
    assert_eq!(entries[7].action_id, 5);
    assert_eq!(entries[7].kind, KIND_SUBMENU);
    assert_eq!(entries[8].parent_index, 7);
    assert_eq!(entries[8].checked, 1);
    assert_eq!(entries[8].checked, 1);
    assert_eq!(entries[8].action_id, 5);
    let tail: Vec<u32> = entries[10..13]
        .iter()
        .map(|entry| entry.action_id)
        .collect();
    assert_eq!(tail, vec![6, 7, 8]);
    assert_eq!(unikey_config_store_close(store), STATUS_OK);
}

#[test]
fn macos_spec_includes_system_sections_and_unicode_shortcut_tokens() {
    let dir = tempfile::tempdir().unwrap();
    let store = open_store(&dir.path().join("profile"));
    let snap = snapshot(store, PLATFORM_MACOS);
    assert_eq!(snap.entry_count, 22);
    assert_eq!(snap.truncated, 0);
    let entries = &snap.entries[..snap.entry_count as usize];
    assert_eq!(entries[0].kind, KIND_SECTION_HEADER);
    assert_eq!(entries[0].owner, OWNER_SYSTEM);
    assert_eq!(label(&entries[0]), "Phần do macOS cung cấp");
    assert_eq!(entries[1].action_id, 1001);
    assert_eq!(label(&entries[2]), "Tiếng Nhật – Romaji");
    assert_eq!(entries[3].action_id, 1003);
    assert_eq!(entries[3].checked, 1);
    assert_eq!(entries[5].kind, KIND_SECTION_HEADER);
    assert_eq!(label(&entries[5]), "UKeyRs · Chế độ gõ");
    assert_eq!(entries[6].action_id, 1);
    assert_eq!(shortcut(&entries[6]), vec!["⌃", "⌥", "V"]);
    let settings_entry = entries
        .iter()
        .find(|entry| entry.action_id == 7)
        .expect("settings entry");
    assert_eq!(shortcut(settings_entry), vec!["⌘", ","]);
    assert_eq!(entries[18].kind, KIND_SEPARATOR);
    assert_eq!(entries[19].kind, KIND_SECTION_HEADER);
    assert_eq!(entries[20].action_id, 1004);
    assert_eq!(entries[21].action_id, 1005);
    assert_eq!(unikey_config_store_close(store), STATUS_OK);
}

#[test]
fn apply_action_updates_config_store_and_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let store = open_store(&profile);
    let mut revision = 0_u32;
    assert_eq!(unikey_menu_apply_action(store, 4, &mut revision), STATUS_OK);
    assert_eq!(revision, 1);
    let snap = snapshot(store, PLATFORM_LINUX);
    let vni = snap
        .entries
        .iter()
        .find(|entry| entry.action_id == 4 && entry.depth == 1)
        .unwrap();
    assert_eq!(vni.checked, 1);
    let telex = snap
        .entries
        .iter()
        .find(|entry| entry.action_id == 3 && entry.depth == 1)
        .unwrap();
    assert_eq!(telex.checked, 0);

    assert_eq!(unikey_menu_apply_action(store, 2, &mut revision), STATUS_OK);
    assert_eq!(revision, 2);
    let snap = snapshot(store, PLATFORM_LINUX);
    let v_item = snap
        .entries
        .iter()
        .find(|entry| entry.action_id == 1)
        .unwrap();
    let e_item = snap
        .entries
        .iter()
        .find(|entry| entry.action_id == 2)
        .unwrap();
    assert_eq!(v_item.checked, 0);
    assert_eq!(e_item.checked, 1);

    let config = ukeyrs_config::ConfigStore::new(ukeyrs_config::ConfigPaths::from_dir(profile))
        .load()
        .unwrap()
        .config;
    assert_eq!(config.mode, ukeyrs_config::InputMode::Direct);
    assert_eq!(config.typing_method, ukeyrs_config::TypingMethod::Vni);
    assert_eq!(config.revision, 2);

    assert_eq!(
        unikey_menu_apply_action(store, 6, &mut revision),
        STATUS_INVALID_ARGUMENT
    );
    let mut invalid_snapshot = MenuSnapshot::default();
    assert_eq!(
        unikey_menu_snapshot(store, 99, &mut invalid_snapshot),
        STATUS_INVALID_ARGUMENT
    );
    assert_eq!(
        unikey_menu_snapshot(store, PLATFORM_LINUX, std::ptr::null_mut()),
        2
    );
    assert_eq!(unikey_config_store_close(store), STATUS_OK);
}

#[test]
fn english_locale_labels_are_resolved_from_shared_model() {
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let config_store =
        ukeyrs_config::ConfigStore::new(ukeyrs_config::ConfigPaths::from_dir(profile.clone()));
    config_store
        .update(0, |config| {
            config.ui_language = ukeyrs_config::Language::En;
            config.typing_method = ukeyrs_config::TypingMethod::Vni;
            Ok(())
        })
        .unwrap();
    let store = open_store(&profile);
    let snap = snapshot(store, PLATFORM_MACOS);
    assert_eq!(snap.locale, 1);
    let entries = &snap.entries[..snap.entry_count as usize];
    assert_eq!(label(&entries[0]), "Provided by macOS");
    let v_item = entries.iter().find(|entry| entry.action_id == 1).unwrap();
    assert_eq!(label(v_item), "Vietnamese (V)");
    let vni = entries
        .iter()
        .find(|entry| entry.action_id == 4 && entry.depth == 1)
        .unwrap();
    assert_eq!(vni.checked, 1);
    let modifier_entry = entries.iter().find(|entry| entry.action_id == 7).unwrap();
    assert_eq!(label(modifier_entry), "UKeyRs Settings…");
    assert_eq!(unikey_config_store_close(store), STATUS_OK);
}
