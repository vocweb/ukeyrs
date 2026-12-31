//! 入力ソースメニューの共有モデル（GPUI 非依存）です。
//! Mô hình menu nguồn nhập dùng chung (không phụ thuộc GPUI).

use serde::{Deserialize, Serialize};
use ukeyrs_config::{AppConfig, Charset, InputMode, KeyCombo, Language, TypingMethod};

/// メニューを構築する対象プラットフォームです。
/// Nền tảng đích dựng menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuPlatform {
    /// macOS の IMK 入力メニュー。
    /// Menu nguồn nhập IMK trên macOS.
    MacOs,
    /// Windows のトレイ／ステータスメニュー。
    /// Menu khay/trạng thái trên Windows.
    Windows,
    /// Linux のステータスメニュー（Fcitx5）。
    /// Menu trạng thái trên Linux (Fcitx5).
    Linux,
}

/// メニュー項目を所有する側です。
/// Bên sở hữu mục menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuOwner {
    /// UKeyRs が所有し操作する項目です。
    /// Mục do UKeyRs sở hữu và xử lý.
    User,
    /// OS が描画・処理する項目です。
    /// Mục do hệ điều hành vẽ và xử lý.
    System,
}

/// メニュー項目が表す操作 ID です。
/// Mã thao tác mà mục menu đại diện.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuAction {
    /// ベトナム語モード（V）へ切り替える。
    /// Chuyển sang chế độ tiếng Việt (V).
    ModeVietnamese,
    /// 直接入力モード（E）へ切り替える。
    /// Chuyển sang chế độ gõ trực tiếp (E).
    ModeDirect,
    /// 入力方式を Telex にする。
    /// Đặt kiểu gõ Telex.
    MethodTelex,
    /// 入力方式を VNI にする。
    /// Đặt kiểu gõ VNI.
    MethodVni,
    /// 出力文字集合を Unicode NFC にする。
    /// Đặt bảng mã đầu ra Unicode NFC.
    EncodingUnicodeNfc,
    /// コントロールパネルを開く。
    /// Mở bảng điều khiển.
    OpenControlPanel,
    /// 設定ウィンドウを開く。
    /// Mở cửa sổ cài đặt.
    OpenSettings,
    /// アプリ情報を開く。
    /// Mở thông tin ứng dụng.
    OpenAbout,
}

impl MenuAction {
    /// C ABI とブリッジで共有する安定した操作 ID を返します。
    /// Trả về mã thao tác ổn định dùng chung với C ABI và cầu nối.
    #[must_use]
    pub const fn id(self) -> u32 {
        match self {
            Self::ModeVietnamese => 1,
            Self::ModeDirect => 2,
            Self::MethodTelex => 3,
            Self::MethodVni => 4,
            Self::EncodingUnicodeNfc => 5,
            Self::OpenControlPanel => 6,
            Self::OpenSettings => 7,
            Self::OpenAbout => 8,
        }
    }
}

/// OS が所有するシステムメニュー項目 ID です。
/// Mã mục menu hệ thống do OS sở hữu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SystemMenuAction {
    /// 入力ソース ABC。
    /// Nguồn nhập ABC.
    InputSourceAbc,
    /// 入力ソース Japanese – Romaji。
    /// Nguồn nhập Japanese – Romaji.
    InputSourceJapaneseRomaji,
    /// 入力ソース UKeyRs。
    /// Nguồn nhập UKeyRs.
    InputSourceUkeyrs,
    /// Show Emoji & Symbols。
    /// Hiển thị Biểu tượng & Ký hiệu.
    ShowEmojiAndSymbols,
    /// キーボード設定を開く。
    /// Mở cài đặt bàn phím.
    OpenKeyboardSettings,
}

impl SystemMenuAction {
    /// システム項目用の安定した ID を返します。
    /// Trả về mã ổn định cho mục hệ thống.
    #[must_use]
    pub const fn id(self) -> u32 {
        match self {
            Self::InputSourceAbc => 1001,
            Self::InputSourceJapaneseRomaji => 1002,
            Self::InputSourceUkeyrs => 1003,
            Self::ShowEmojiAndSymbols => 1004,
            Self::OpenKeyboardSettings => 1005,
        }
    }
}

/// メニュー項目の操作がユーザー所有かシステム所有かを表します。
/// Cho biết thao tác của mục menu thuộc UKeyRs hay hệ thống.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MenuEntryAction {
    /// UKeyRs が処理する操作。
    /// Thao tác do UKeyRs xử lý.
    Action(MenuAction),
    /// OS が処理する操作。
    /// Thao tác do hệ điều hành xử lý.
    System(SystemMenuAction),
}

impl MenuEntryAction {
    /// 安定した操作 ID を返します。
    /// Trả về mã thao tác ổn định.
    #[must_use]
    pub const fn id(self) -> u32 {
        match self {
            Self::Action(action) => action.id(),
            Self::System(action) => action.id(),
        }
    }
}

/// メニュー項目のチェック状態です。
/// Trạng thái đánh dấu của mục menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum MenuCheckState {
    /// チェックなし。
    /// Không đánh dấu.
    #[default]
    Unchecked,
    /// チェック済み。
    /// Đã đánh dấu.
    Checked,
}

/// メニュー上に表示するショートカットのトークン列です。
/// Dãy token hiển thị tổ hợp phím trên menu.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ShortcutDisplay {
    /// OS の表記に合わせたトークン列。
    /// Dãy token theo cách hiển thị của OS.
    pub tokens: Vec<String>,
}

impl ShortcutDisplay {
    /// キー組み合わせをプラットフォーム表記へ変換します。
    /// Chuyển tổ hợp phím sang cách hiển thị của nền tảng.
    #[must_use]
    pub fn from_combo(combo: &KeyCombo, platform: MenuPlatform) -> Self {
        let modifiers = combo.modifiers();
        let mut tokens = Vec::new();
        let (prefixes, labels) = match platform {
            MenuPlatform::MacOs => (
                (
                    modifiers.ctrl,
                    modifiers.alt,
                    modifiers.shift,
                    modifiers.meta,
                ),
                ("⌃", "⌥", "⇧", "⌘"),
            ),
            MenuPlatform::Windows | MenuPlatform::Linux => (
                (
                    modifiers.ctrl,
                    modifiers.alt,
                    modifiers.shift,
                    modifiers.meta,
                ),
                ("Ctrl", "Alt", "Shift", "Win"),
            ),
        };
        if prefixes.0 {
            tokens.push(labels.0.to_string());
        }
        if prefixes.1 {
            tokens.push(labels.1.to_string());
        }
        if prefixes.2 {
            tokens.push(labels.2.to_string());
        }
        if prefixes.3 {
            tokens.push(labels.3.to_string());
        }
        tokens.push(display_key(combo.key()));
        Self { tokens }
    }

    /// 固定トークン列から作成します。
    /// Tạo từ dãy token cố định.
    #[must_use]
    pub fn literal(tokens: &[&str]) -> Self {
        Self {
            tokens: tokens.iter().map(|token| (*token).to_string()).collect(),
        }
    }
}

fn display_key(key: &str) -> String {
    match key {
        "space" => "Space".to_string(),
        "tab" => "Tab".to_string(),
        "enter" => "↩".to_string(),
        "escape" => "Esc".to_string(),
        "backspace" => "⌫".to_string(),
        "delete" => "⌦".to_string(),
        "left" => "←".to_string(),
        "right" => "→".to_string(),
        "up" => "↑".to_string(),
        "down" => "↓".to_string(),
        other if other.chars().count() == 1 => other.to_ascii_uppercase(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => {
                    let mut out = first.to_uppercase().to_string();
                    out.push_str(chars.as_str());
                    out
                }
                None => String::new(),
            }
        }
    }
}

/// メニューの 1 項目です。
/// Một mục trong menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuEntry {
    /// 操作 ID。
    /// Mã thao tác.
    pub action: MenuEntryAction,
    /// ラベルの i18n キー。
    /// Khóa i18n của nhãn.
    pub label_key: &'static str,
    /// チェック状態。
    /// Trạng thái đánh dấu.
    pub check: MenuCheckState,
    /// 表示するショートカット。
    /// Tổ hợp phím hiển thị.
    pub shortcut: Option<ShortcutDisplay>,
    /// 無効表示かどうか。
    /// Có đang bị vô hiệu hay không.
    pub enabled: bool,
    /// サブメニュー項目（空なら通常項目）。
    /// Các mục con (rỗng nghĩa là mục thường).
    pub submenu: Vec<MenuEntry>,
}

/// メニュー全体のノードです。
/// Nút trong toàn bộ menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MenuNode {
    /// 所有者付きのセクション見出し。
    /// Tiêu đề mục có kèm chủ sở hữu.
    SectionHeader {
        /// 描画・処理する所有者。
        /// Chủ sở hữu vẽ và xử lý.
        owner: MenuOwner,
        /// 見出しの i18n キー。
        /// Khóa i18n của tiêu đề.
        label_key: &'static str,
    },
    /// メニュー項目。
    /// Mục menu.
    Item(MenuEntry),
    /// 区切り線。
    /// Đường phân cách.
    Separator,
}

/// 設定と言語から構築したメニューモデルです。
/// Mô hình menu được dựng từ cấu hình và ngôn ngữ.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MenuSpec {
    /// 対象プラットフォーム。
    /// Nền tảng đích.
    pub platform: MenuPlatform,
    /// メニュー言語。
    /// Ngôn ngữ menu.
    pub locale: Language,
    /// 順序付きメニューノード。
    /// Các nút menu theo thứ tự.
    pub nodes: Vec<MenuNode>,
}

impl MenuSpec {
    /// 設定・言語・プラットフォームからメニュー仕様を構築します。
    /// Dựng đặc tả menu từ cấu hình, ngôn ngữ và nền tảng.
    #[must_use]
    pub fn from_config(config: &AppConfig, platform: MenuPlatform) -> Self {
        let locale = config.ui_language;
        let mut nodes = Vec::new();
        if platform == MenuPlatform::MacOs {
            nodes.push(MenuNode::SectionHeader {
                owner: MenuOwner::System,
                label_key: "input_menu.provided_by_macos",
            });
            nodes.push(MenuNode::Item(system_entry(
                SystemMenuAction::InputSourceAbc,
                "input_menu.system.abc",
                MenuCheckState::Unchecked,
            )));
            nodes.push(MenuNode::Item(system_entry(
                SystemMenuAction::InputSourceJapaneseRomaji,
                "input_menu.system.japanese",
                MenuCheckState::Unchecked,
            )));
            let ukeyrs_check = if config.mode.is_vietnamese() {
                MenuCheckState::Checked
            } else {
                MenuCheckState::Unchecked
            };
            nodes.push(MenuNode::Item(system_entry(
                SystemMenuAction::InputSourceUkeyrs,
                "app.name",
                ukeyrs_check,
            )));
            nodes.push(MenuNode::Separator);
            nodes.push(MenuNode::SectionHeader {
                owner: MenuOwner::User,
                label_key: "input_menu.ukeyrs_typing_mode",
            });
        } else {
            nodes.push(MenuNode::SectionHeader {
                owner: MenuOwner::User,
                label_key: "input_menu.ukeyrs_typing_mode",
            });
        }

        let shortcut = config
            .shortcut
            .enabled
            .then(|| ShortcutDisplay::from_combo(&config.shortcut.combo, platform));
        nodes.push(MenuNode::Item(MenuEntry {
            action: MenuEntryAction::Action(MenuAction::ModeVietnamese),
            label_key: "input_menu.vietnamese",
            check: checked_if(config.mode == InputMode::Vietnamese),
            shortcut: shortcut.clone(),
            enabled: true,
            submenu: Vec::new(),
        }));
        nodes.push(MenuNode::Item(MenuEntry {
            action: MenuEntryAction::Action(MenuAction::ModeDirect),
            label_key: "input_menu.direct_input",
            check: checked_if(config.mode == InputMode::Direct),
            shortcut: None,
            enabled: true,
            submenu: Vec::new(),
        }));
        nodes.push(MenuNode::Separator);

        let method_telex_checked = matches!(
            config.typing_method,
            TypingMethod::Telex | TypingMethod::SimpleTelex | TypingMethod::Viqr
        );
        nodes.push(MenuNode::Item(MenuEntry {
            action: MenuEntryAction::Action(MenuAction::MethodTelex),
            label_key: "input_menu.input_method",
            check: MenuCheckState::Unchecked,
            shortcut: None,
            enabled: true,
            submenu: vec![
                MenuEntry {
                    action: MenuEntryAction::Action(MenuAction::MethodTelex),
                    label_key: "input_method.telex",
                    check: checked_if(method_telex_checked),
                    shortcut: None,
                    enabled: true,
                    submenu: Vec::new(),
                },
                MenuEntry {
                    action: MenuEntryAction::Action(MenuAction::MethodVni),
                    label_key: "input_method.vni",
                    check: checked_if(config.typing_method == TypingMethod::Vni),
                    shortcut: None,
                    enabled: true,
                    submenu: Vec::new(),
                },
            ],
        }));
        nodes.push(MenuNode::Item(MenuEntry {
            action: MenuEntryAction::Action(MenuAction::EncodingUnicodeNfc),
            label_key: "input_menu.encoding",
            check: MenuCheckState::Unchecked,
            shortcut: None,
            enabled: true,
            submenu: vec![MenuEntry {
                action: MenuEntryAction::Action(MenuAction::EncodingUnicodeNfc),
                label_key: "encoding.unicode_precomposed",
                check: checked_if(config.charset == Charset::UnicodeNfc),
                shortcut: None,
                enabled: true,
                submenu: Vec::new(),
            }],
        }));
        nodes.push(MenuNode::Separator);
        nodes.push(MenuNode::Item(MenuEntry {
            action: MenuEntryAction::Action(MenuAction::OpenControlPanel),
            label_key: "input_menu.control_panel",
            check: MenuCheckState::Unchecked,
            shortcut: None,
            enabled: true,
            submenu: Vec::new(),
        }));
        nodes.push(MenuNode::Item(MenuEntry {
            action: MenuEntryAction::Action(MenuAction::OpenSettings),
            label_key: "input_menu.settings",
            check: MenuCheckState::Unchecked,
            shortcut: (platform == MenuPlatform::MacOs)
                .then(|| ShortcutDisplay::literal(&["⌘", ","])),
            enabled: true,
            submenu: Vec::new(),
        }));
        nodes.push(MenuNode::Item(MenuEntry {
            action: MenuEntryAction::Action(MenuAction::OpenAbout),
            label_key: "input_menu.about",
            check: MenuCheckState::Unchecked,
            shortcut: None,
            enabled: true,
            submenu: Vec::new(),
        }));

        if platform == MenuPlatform::MacOs {
            nodes.push(MenuNode::Separator);
            nodes.push(MenuNode::SectionHeader {
                owner: MenuOwner::System,
                label_key: "input_menu.provided_by_macos",
            });
            nodes.push(MenuNode::Item(system_entry(
                SystemMenuAction::ShowEmojiAndSymbols,
                "input_menu.system.emoji",
                MenuCheckState::Unchecked,
            )));
            nodes.push(MenuNode::Item(system_entry(
                SystemMenuAction::OpenKeyboardSettings,
                "input_menu.system.keyboard_settings",
                MenuCheckState::Unchecked,
            )));
        }

        Self {
            platform,
            locale,
            nodes,
        }
    }

    /// キーに対応する表示文字列をロケールで解決します。
    /// Giải chuỗi hiển thị cho khóa theo ngôn ngữ.
    #[must_use]
    pub fn resolve_label(&self, key: &str) -> String {
        label_text(self.locale, key)
    }

    /// 操作 ID に対応する項目を再帰的に探します。
    /// Tìm đệ quy mục ứng với mã thao tác.
    #[must_use]
    pub fn find_entry(&self, action_id: u32) -> Option<&MenuEntry> {
        fn search(entries: &[MenuEntry], action_id: u32) -> Option<&MenuEntry> {
            for entry in entries {
                if entry.action.id() == action_id {
                    return Some(entry);
                }
                if let Some(found) = search(&entry.submenu, action_id) {
                    return Some(found);
                }
            }
            None
        }
        self.nodes.iter().find_map(|node| match node {
            MenuNode::Item(entry) => {
                if entry.action.id() == action_id {
                    Some(entry)
                } else {
                    search(&entry.submenu, action_id)
                }
            }
            _ => None,
        })
    }
}

fn checked_if(condition: bool) -> MenuCheckState {
    if condition {
        MenuCheckState::Checked
    } else {
        MenuCheckState::Unchecked
    }
}

fn system_entry(
    action: SystemMenuAction,
    label_key: &'static str,
    check: MenuCheckState,
) -> MenuEntry {
    MenuEntry {
        action: MenuEntryAction::System(action),
        label_key,
        check,
        shortcut: None,
        enabled: true,
        submenu: Vec::new(),
    }
}

/// メニューラベルのキーを指定ロケールの表示文字列へ解決します。
/// Giải khóa nhãn menu thành chuỗi hiển thị theo ngôn ngữ chỉ định.
#[must_use]
pub fn label_text(locale: Language, key: &str) -> String {
    if key == "input_menu.ukeyrs_typing_mode" {
        return format!(
            "{} · {}",
            label_text(locale, "app.name"),
            label_text(locale, "input_menu.typing_mode")
        );
    }
    let text = match locale {
        Language::Vi => match key {
            "app.name" => "UKeyRs",
            "input_menu.provided_by_macos" => "Phần do macOS cung cấp",
            "input_menu.system.abc" => "ABC",
            "input_menu.system.japanese" => "Tiếng Nhật – Romaji",
            "input_menu.typing_mode" => "Chế độ gõ",
            "input_menu.vietnamese" => "Tiếng Việt (V)",
            "input_menu.direct_input" => "Gõ trực tiếp (E)",
            "input_menu.input_method" => "Kiểu gõ",
            "input_method.telex" => "Telex",
            "input_method.vni" => "VNI",
            "input_menu.encoding" => "Bảng mã",
            "encoding.unicode_precomposed" => "Unicode dựng sẵn",
            "input_menu.control_panel" => "Bảng điều khiển…",
            "input_menu.settings" => "Cài đặt UKeyRs…",
            "input_menu.about" => "Giới thiệu UKeyRs",
            "input_menu.system.emoji" => "Hiển thị Biểu tượng & Ký hiệu",
            "input_menu.system.keyboard_settings" => "Mở Cài đặt Bàn phím…",
            _ => return key.to_string(),
        },
        Language::En => match key {
            "app.name" => "UKeyRs",
            "input_menu.provided_by_macos" => "Provided by macOS",
            "input_menu.system.abc" => "ABC",
            "input_menu.system.japanese" => "Japanese – Romaji",
            "input_menu.typing_mode" => "Typing mode",
            "input_menu.vietnamese" => "Vietnamese (V)",
            "input_menu.direct_input" => "Direct input (E)",
            "input_menu.input_method" => "Input Method",
            "input_method.telex" => "Telex",
            "input_method.vni" => "VNI",
            "input_menu.encoding" => "Encoding",
            "encoding.unicode_precomposed" => "Unicode precomposed",
            "input_menu.control_panel" => "Control Panel…",
            "input_menu.settings" => "UKeyRs Settings…",
            "input_menu.about" => "About UKeyRs",
            "input_menu.system.emoji" => "Show Emoji & Symbols",
            "input_menu.system.keyboard_settings" => "Open Keyboard Settings…",
            _ => return key.to_string(),
        },
    };
    text.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_spec_orders_base_items_from_oracle() {
        let config = AppConfig::default();
        let spec = MenuSpec::from_config(&config, MenuPlatform::MacOs);
        let labels: Vec<String> = spec
            .nodes
            .iter()
            .map(|node| match node {
                MenuNode::Item(entry) => spec.resolve_label(entry.label_key),
                MenuNode::SectionHeader { label_key, .. } => spec.resolve_label(label_key),
                MenuNode::Separator => "---".into(),
            })
            .collect();
        let expected = [
            "Phần do macOS cung cấp",
            "ABC",
            "Tiếng Nhật – Romaji",
            "UKeyRs",
            "---",
            "UKeyRs · Chế độ gõ",
            "Tiếng Việt (V)",
            "Gõ trực tiếp (E)",
            "---",
            "Kiểu gõ",
            "Bảng mã",
            "---",
            "Bảng điều khiển…",
            "Cài đặt UKeyRs…",
            "Giới thiệu UKeyRs",
            "---",
            "Phần do macOS cung cấp",
            "Hiển thị Biểu tượng & Ký hiệu",
            "Mở Cài đặt Bàn phím…",
        ];
        assert_eq!(labels, expected);
        let v = spec.find_entry(MenuAction::ModeVietnamese.id()).unwrap();
        assert_eq!(v.check, MenuCheckState::Checked);
        assert_eq!(v.shortcut.as_ref().unwrap().tokens, vec!["⌃", "⌥", "V"]);
        let telex = spec.find_entry(MenuAction::MethodTelex.id()).unwrap();
        assert_eq!(telex.submenu.len(), 2);
        assert_eq!(telex.submenu[0].check, MenuCheckState::Checked);
    }

    #[test]
    fn windows_spec_adapts_shortcut_and_omits_macos_system_items() {
        let config = AppConfig {
            ui_language: Language::En,
            typing_method: TypingMethod::Vni,
            ..AppConfig::default()
        };
        let spec = MenuSpec::from_config(&config, MenuPlatform::Windows);
        let labels: Vec<String> = spec
            .nodes
            .iter()
            .map(|node| match node {
                MenuNode::Item(entry) => spec.resolve_label(entry.label_key),
                MenuNode::SectionHeader { label_key, .. } => spec.resolve_label(label_key),
                MenuNode::Separator => "---".into(),
            })
            .collect();
        assert_eq!(
            labels,
            vec![
                "UKeyRs · Typing mode",
                "Vietnamese (V)",
                "Direct input (E)",
                "---",
                "Input Method",
                "Encoding",
                "---",
                "Control Panel…",
                "UKeyRs Settings…",
                "About UKeyRs",
            ]
        );
        let v = spec.find_entry(MenuAction::ModeVietnamese.id()).unwrap();
        assert_eq!(
            v.shortcut.as_ref().unwrap().tokens,
            vec!["Ctrl", "Alt", "V"]
        );
        let telex = spec.find_entry(MenuAction::MethodTelex.id()).unwrap();
        assert_eq!(telex.submenu[0].check, MenuCheckState::Unchecked);
        assert_eq!(telex.submenu[1].check, MenuCheckState::Checked);
        assert!(
            spec.find_entry(SystemMenuAction::OpenKeyboardSettings.id())
                .is_none()
        );
    }

    #[test]
    fn shortcut_is_omitted_when_disabled() {
        let mut config = AppConfig::default();
        config.shortcut.enabled = false;
        let spec = MenuSpec::from_config(&config, MenuPlatform::Linux);
        let v = spec.find_entry(MenuAction::ModeVietnamese.id()).unwrap();
        assert!(v.shortcut.is_none());
    }
}
