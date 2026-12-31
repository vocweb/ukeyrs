//! 共有メニューモデルから IMK 用のメニュー項目を構築します。
//! Dựng các mục menu IMK từ mô hình menu dùng chung.

use ukeyrs_config::AppConfig;
use ukeyrs_platform::menu::{
    MenuCheckState, MenuEntry, MenuEntryAction, MenuNode, MenuOwner, MenuPlatform, MenuSpec,
};

/// メニュー項目の種別コードです（C ABI と共有）。
/// Mã loại mục menu (dùng chung với C ABI).
pub const MENU_KIND_SECTION: u32 = 0;
/// 通常項目。
/// Mục thường.
pub const MENU_KIND_ITEM: u32 = 1;
/// サブメニュー。
/// Menu con.
pub const MENU_KIND_SUBMENU: u32 = 2;
/// 区切り線。
/// Đường phân cách.
pub const MENU_KIND_SEPARATOR: u32 = 3;

/// メニュー項目を所有する側のコードです。
/// Mã bên sở hữu mục menu.
pub const MENU_OWNER_USER: u32 = 0;
/// OS 所有の項目。
/// Mục do hệ điều hành sở hữu.
pub const MENU_OWNER_SYSTEM: u32 = 1;

/// IMK へ渡す正規化済みメニュー項目です。
/// Mục menu đã chuẩn hóa để truyền cho IMK.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuEntryView {
    /// 種別コード。
    /// Mã loại.
    pub kind: u32,
    /// 所有者コード。
    /// Mã chủ sở hữu.
    pub owner: u32,
    /// 操作 ID。
    /// Mã thao tác.
    pub action_id: u32,
    /// チェック済みか。
    /// Đã đánh dấu hay chưa.
    pub checked: bool,
    /// 有効か。
    /// Có đang bật hay không.
    pub enabled: bool,
    /// 階層の深さ。
    /// Độ sâu phân cấp.
    pub depth: u32,
    /// 親項目のインデックス（トップレベルは `None`）。
    /// Chỉ số mục cha (`None` nếu cấp cao nhất).
    pub parent_index: Option<usize>,
    /// 表示ラベル。
    /// Nhãn hiển thị.
    pub label: String,
    /// 表示ショートカット。
    /// Tổ hợp phím hiển thị.
    pub shortcut: String,
}

/// IMK 用に構築したメニュー全体です。
/// Toàn bộ menu dựng cho IMK.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MenuSnapshot {
    /// 表示順の項目一覧。
    /// Danh sách mục theo thứ tự hiển thị.
    pub entries: Vec<MenuEntryView>,
}

impl MenuSnapshot {
    /// インデックスで項目を返します。
    /// Trả mục theo chỉ số.
    #[must_use]
    pub fn get(&self, index: usize) -> Option<&MenuEntryView> {
        self.entries.get(index)
    }
}

enum FilteredNode<'a> {
    Section {
        label_key: &'static str,
        owner: MenuOwner,
    },
    Entry(&'a MenuEntry),
    Separator,
}

fn filter_nodes<'a>(nodes: &'a [MenuNode]) -> Vec<FilteredNode<'a>> {
    let mut filtered = Vec::new();
    for node in nodes {
        match node {
            MenuNode::SectionHeader { owner, label_key } => {
                if *owner == MenuOwner::System {
                    continue;
                }
                filtered.push(FilteredNode::Section {
                    label_key,
                    owner: *owner,
                });
            }
            MenuNode::Item(entry) => {
                if matches!(entry.action, MenuEntryAction::System(_)) {
                    continue;
                }
                filtered.push(FilteredNode::Entry(entry));
            }
            MenuNode::Separator => filtered.push(FilteredNode::Separator),
        }
    }
    // 先頭・末尾と連続する区切り線を除き、システム項目削除跡の空区切りを残しません。
    // Bỏ đường phân cách đầu/cuối và liền nhau để không để lại dấu vết xóa mục hệ thống.
    let mut cleaned: Vec<FilteredNode<'a>> = Vec::with_capacity(filtered.len());
    for node in filtered {
        if matches!(node, FilteredNode::Separator)
            && (cleaned.is_empty() || matches!(cleaned.last(), Some(FilteredNode::Separator)))
        {
            continue;
        }
        cleaned.push(node);
    }
    while matches!(cleaned.last(), Some(FilteredNode::Separator)) {
        cleaned.pop();
    }
    cleaned
}

fn push_entry(
    config: &MenuSpec,
    entry: &MenuEntry,
    depth: u32,
    parent: Option<usize>,
    out: &mut Vec<MenuEntryView>,
) {
    let index = out.len();
    let kind = if entry.submenu.is_empty() {
        MENU_KIND_ITEM
    } else {
        MENU_KIND_SUBMENU
    };
    let shortcut = entry
        .shortcut
        .as_ref()
        .map(|display| display.tokens.concat())
        .unwrap_or_default();
    out.push(MenuEntryView {
        kind,
        owner: MENU_OWNER_USER,
        action_id: entry.action.id(),
        checked: entry.check == MenuCheckState::Checked,
        enabled: entry.enabled,
        depth,
        parent_index: parent,
        label: config.resolve_label(entry.label_key),
        shortcut,
    });
    if !entry.submenu.is_empty() {
        push_submenu(config, &entry.submenu, depth + 1, Some(index), out);
    }
}

fn push_submenu(
    spec: &MenuSpec,
    entries: &[MenuEntry],
    depth: u32,
    parent: Option<usize>,
    out: &mut Vec<MenuEntryView>,
) {
    for entry in entries {
        if matches!(entry.action, MenuEntryAction::System(_)) {
            continue;
        }
        push_entry(spec, entry, depth, parent, out);
    }
}

/// 設定から IMK 用メニューを構築します。macOS が描くシステム項目は除外します。
/// Dựng menu IMK từ cấu hình; bỏ các mục hệ thống macOS tự vẽ.
#[must_use]
pub fn build_menu(config: &AppConfig) -> MenuSnapshot {
    let spec = MenuSpec::from_config(config, MenuPlatform::MacOs);
    let mut entries = Vec::new();
    for node in filter_nodes(&spec.nodes) {
        match node {
            FilteredNode::Section { label_key, owner } => {
                entries.push(MenuEntryView {
                    kind: MENU_KIND_SECTION,
                    owner: if owner == MenuOwner::System {
                        MENU_OWNER_SYSTEM
                    } else {
                        MENU_OWNER_USER
                    },
                    action_id: 0,
                    checked: false,
                    enabled: false,
                    depth: 0,
                    parent_index: None,
                    label: spec.resolve_label(label_key),
                    shortcut: String::new(),
                });
            }
            FilteredNode::Entry(entry) => push_entry(&spec, entry, 0, None, &mut entries),
            FilteredNode::Separator => entries.push(MenuEntryView {
                kind: MENU_KIND_SEPARATOR,
                owner: MENU_OWNER_USER,
                action_id: 0,
                checked: false,
                enabled: false,
                depth: 0,
                parent_index: None,
                label: String::new(),
                shortcut: String::new(),
            }),
        }
    }
    MenuSnapshot { entries }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ukeyrs_config::{InputMode, Language, TypingMethod};
    use ukeyrs_platform::menu::MenuAction;

    #[test]
    fn menu_filters_system_items_and_keeps_user_actions_in_order() {
        let config = AppConfig::default();
        let snapshot = build_menu(&config);
        assert!(
            snapshot
                .entries
                .iter()
                .all(|entry| entry.owner == MENU_OWNER_USER)
        );
        assert!(snapshot.entries.iter().all(|entry| entry.action_id < 1000));
        let labels: Vec<&str> = snapshot
            .entries
            .iter()
            .filter(|entry| entry.kind != MENU_KIND_SEPARATOR)
            .map(|entry| entry.label.as_str())
            .collect();
        assert_eq!(labels.first(), Some(&"UKeyRs · Chế độ gõ"));
        assert!(labels.contains(&"Tiếng Việt (V)"));
        assert!(labels.contains(&"Gõ trực tiếp (E)"));
        assert!(labels.contains(&"Kiểu gõ"));
        assert!(labels.contains(&"Bảng điều khiển…"));
        assert!(labels.contains(&"Cài đặt UKeyRs…"));
        assert!(labels.contains(&"Giới thiệu UKeyRs"));
    }

    #[test]
    fn menu_reflects_checked_state_shortcut_and_submenu_parent() {
        let config = AppConfig {
            mode: InputMode::Direct,
            typing_method: TypingMethod::Vni,
            ui_language: Language::En,
            ..AppConfig::default()
        };
        let snapshot = build_menu(&config);
        let v = snapshot
            .entries
            .iter()
            .find(|entry| entry.action_id == MenuAction::ModeVietnamese.id())
            .unwrap();
        assert!(!v.checked);
        assert_eq!(v.shortcut, "⌃⌥V");
        let e = snapshot
            .entries
            .iter()
            .find(|entry| entry.action_id == MenuAction::ModeDirect.id())
            .unwrap();
        assert!(e.checked);
        let method_index = snapshot
            .entries
            .iter()
            .position(|entry| entry.kind == MENU_KIND_SUBMENU)
            .unwrap();
        let method = &snapshot.entries[method_index];
        assert_eq!(method.label, "Input Method");
        let children: Vec<&MenuEntryView> = snapshot
            .entries
            .iter()
            .filter(|entry| entry.parent_index == Some(method_index))
            .collect();
        assert_eq!(children.len(), 2);
        assert_eq!(children[0].depth, 1);
        assert_eq!(children[0].label, "Telex");
        assert!(!children[0].checked);
        assert_eq!(children[1].label, "VNI");
        assert!(children[1].checked);
    }

    #[test]
    fn menu_has_no_leading_trailing_or_duplicate_separators() {
        let snapshot = build_menu(&AppConfig::default());
        assert!(!snapshot.entries.is_empty());
        assert_ne!(snapshot.entries.first().unwrap().kind, MENU_KIND_SEPARATOR);
        assert_ne!(snapshot.entries.last().unwrap().kind, MENU_KIND_SEPARATOR);
        let mut previous_sep = false;
        for entry in &snapshot.entries {
            let is_sep = entry.kind == MENU_KIND_SEPARATOR;
            assert!(!(is_sep && previous_sep));
            previous_sep = is_sep;
        }
    }
}
