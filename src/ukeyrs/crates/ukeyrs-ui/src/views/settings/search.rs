//! Chỉ mục tìm kiếm tĩnh cho các mục Cài đặt đã triển khai.
//! 実装済み設定項目のための静的検索索引。

use gpui_kit::component::label::Label;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    Context, InteractiveElement as _, IntoElement, ParentElement as _, Role, SharedString,
    StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window, div, px,
};

use crate::app::AppWindow;
use crate::i18n;
use crate::routes::SettingsSection;
use crate::tokens;

/// Một mục có thể tìm thấy trong Cài đặt.
/// 設定内で検索可能な項目。
pub struct SearchEntry {
    /// Mục chứa dòng này.
    /// この行を含むセクション。
    pub section: SettingsSection,
    /// Mã ổn định của dòng.
    /// 行の安定 ID。
    pub id: &'static str,
    /// Khóa i18n tiêu đề.
    /// タイトルの i18n キー。
    pub title_key: &'static str,
    /// Khóa i18n mô tả (nếu có).
    /// 説明の i18n キー（任意）。
    pub description_key: Option<&'static str>,
}

/// Danh sách tĩnh các mục Cài đặt hiện có (không gồm phần chờ M4).
/// 現在の設定項目の静的索引（M4 待ちは含めない）。
pub const ENTRIES: &[SearchEntry] = &[
    SearchEntry {
        section: SettingsSection::General,
        id: "language",
        title_key: "settings.general.interface_language.label",
        description_key: Some("settings.general.interface_language.description"),
    },
    SearchEntry {
        section: SettingsSection::General,
        id: "theme",
        title_key: "settings.general.theme.label",
        description_key: Some("settings.general.theme.description"),
    },
    SearchEntry {
        section: SettingsSection::General,
        id: "input-source",
        title_key: "settings.general.input_source.label",
        description_key: Some("settings.general.input_source.description"),
    },
    SearchEntry {
        section: SettingsSection::General,
        id: "typing-mode",
        title_key: "settings.general.typing_mode.label",
        description_key: Some("settings.general.typing_mode.description"),
    },
    SearchEntry {
        section: SettingsSection::General,
        id: "switch-source",
        title_key: "settings.general.switch_source.label",
        description_key: Some("settings.general.switch_source.description"),
    },
    SearchEntry {
        section: SettingsSection::General,
        id: "guide",
        title_key: "settings.general.guide.label",
        description_key: Some("settings.general.guide.description"),
    },
    SearchEntry {
        section: SettingsSection::Typing,
        id: "typing-method",
        title_key: "input_menu.input_method",
        description_key: Some("settings.typing.input_method.description"),
    },
    SearchEntry {
        section: SettingsSection::Typing,
        id: "tone-placement",
        title_key: "tone_placement.label",
        description_key: None,
    },
    SearchEntry {
        section: SettingsSection::Typing,
        id: "flexible-marks",
        title_key: "settings.typing.flexible_marks.title",
        description_key: Some("settings.typing.flexible_marks.description"),
    },
    SearchEntry {
        section: SettingsSection::Typing,
        id: "repeat-mark",
        title_key: "settings.typing.repeat_mark.title",
        description_key: Some("settings.typing.repeat_mark.description"),
    },
    SearchEntry {
        section: SettingsSection::Shortcuts,
        id: "shortcuts-enable",
        title_key: "settings.shortcuts.enable",
        description_key: None,
    },
    SearchEntry {
        section: SettingsSection::Shortcuts,
        id: "shortcuts-combination",
        title_key: "settings.shortcuts.combination.label",
        description_key: Some("settings.shortcuts.combination.description"),
    },
    SearchEntry {
        section: SettingsSection::Shortcuts,
        id: "shortcuts-conflict",
        title_key: "settings.shortcuts.conflict.title",
        description_key: Some("settings.shortcuts.conflict.body"),
    },
    SearchEntry {
        section: SettingsSection::Shortcuts,
        id: "shortcuts-macos",
        title_key: "settings.shortcuts.macos_switching.label",
        description_key: Some("settings.shortcuts.macos_switching.note"),
    },
    SearchEntry {
        section: SettingsSection::Shortcuts,
        id: "shortcuts-previous",
        title_key: "settings.shortcuts.previous_source",
        description_key: None,
    },
    SearchEntry {
        section: SettingsSection::Shortcuts,
        id: "shortcuts-next",
        title_key: "settings.shortcuts.next_source",
        description_key: None,
    },
    SearchEntry {
        section: SettingsSection::Shortcuts,
        id: "shortcuts-open",
        title_key: "settings.shortcuts.open_shortcuts",
        description_key: None,
    },
    SearchEntry {
        section: SettingsSection::Shortcuts,
        id: "shortcuts-terminal",
        title_key: "settings.shortcuts.terminal.title",
        description_key: Some("settings.shortcuts.terminal.description"),
    },
    SearchEntry {
        section: SettingsSection::Privacy,
        id: "privacy-offline",
        title_key: "settings.privacy.offline.title",
        description_key: Some("settings.privacy.offline.description"),
    },
    SearchEntry {
        section: SettingsSection::Privacy,
        id: "privacy-logging",
        title_key: "settings.privacy.no_logging.title",
        description_key: Some("settings.privacy.no_logging.description"),
    },
    SearchEntry {
        section: SettingsSection::Privacy,
        id: "privacy-clipboard",
        title_key: "settings.privacy.no_clipboard.title",
        description_key: Some("settings.privacy.no_clipboard.description"),
    },
    SearchEntry {
        section: SettingsSection::Privacy,
        id: "privacy-permissions",
        title_key: "settings.privacy.no_permissions.title",
        description_key: Some("settings.privacy.no_permissions.description"),
    },
    SearchEntry {
        section: SettingsSection::Privacy,
        id: "privacy-password",
        title_key: "settings.privacy.password_fields.title",
        description_key: Some("settings.privacy.password_fields.description"),
    },
    SearchEntry {
        section: SettingsSection::Privacy,
        id: "privacy-secure-input",
        title_key: "settings.privacy.secure_input.title",
        description_key: Some("settings.privacy.secure_input.description"),
    },
    SearchEntry {
        section: SettingsSection::Privacy,
        id: "privacy-terminal",
        title_key: "settings.privacy.terminal_warning.title",
        description_key: Some("settings.privacy.terminal_warning.body"),
    },
    SearchEntry {
        section: SettingsSection::Privacy,
        id: "privacy-config",
        title_key: "settings.privacy.configuration.title",
        description_key: Some("settings.privacy.configuration.description"),
    },
    SearchEntry {
        section: SettingsSection::About,
        id: "about-version",
        title_key: "settings.about.version",
        description_key: None,
    },
    SearchEntry {
        section: SettingsSection::About,
        id: "about-architecture",
        title_key: "settings.about.architecture",
        description_key: None,
    },
    SearchEntry {
        section: SettingsSection::About,
        id: "about-license",
        title_key: "settings.about.license",
        description_key: None,
    },
    SearchEntry {
        section: SettingsSection::About,
        id: "about-credit",
        title_key: "settings.about.credit",
        description_key: None,
    },
    SearchEntry {
        section: SettingsSection::About,
        id: "about-source",
        title_key: "settings.about.source_code",
        description_key: Some("settings.about.notices"),
    },
    SearchEntry {
        section: SettingsSection::About,
        id: "about-uninstall",
        title_key: "settings.about.uninstall.title",
        description_key: Some("settings.about.uninstall.description"),
    },
];

/// Lọc các mục khớp với từ khóa (không phân biệt hoa thường).
/// 検索語に一致する項目を大文字小文字を無視して絞り込む。
pub fn filter(query: &str) -> Vec<&'static SearchEntry> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    ENTRIES
        .iter()
        .filter(|entry| {
            let title = i18n::translate(entry.title_key).to_lowercase();
            let description = entry
                .description_key
                .map(|key| i18n::translate(key).to_lowercase())
                .unwrap_or_default();
            title.contains(&needle) || description.contains(&needle)
        })
        .collect()
}

/// Vẽ danh sách kết quả tìm kiếm; bấm một dòng để mở mục tương ứng.
/// 検索結果一覧を描画し、行クリックで対応セクションを開く。
pub fn render_results(
    query: &str,
    window: &mut Window,
    cx: &mut Context<AppWindow>,
) -> impl IntoElement {
    let results = filter(query);
    if results.is_empty() {
        return div().w_full().flex().flex_col().gap(px(6.)).child(
            Label::new(i18n::translate("settings.search.no_results"))
                .text_size(tokens::FONT_SIZE_BODY)
                .line_height(px(16.))
                .text_color(tokens::MUTED),
        );
    }
    let rows = results.iter().enumerate().map(|(ix, entry)| {
        let section = entry.section;
        let title = i18n::translate(entry.title_key);
        let description = entry.description_key.map(i18n::translate);
        let row = div()
            .id(SharedString::from(format!(
                "settings-search-result-{}",
                entry.id
            )))
            .test_support()
            .role(Role::Button)
            .aria_label(title.clone())
            .w_full()
            .when(ix > 0, |this| {
                this.border_t_1().border_color(tokens::BORDER)
            })
            .px(px(14.))
            .py(px(10.))
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        Label::new(title)
                            .text_size(tokens::FONT_SIZE_BODY)
                            .line_height(px(16.))
                            .text_color(tokens::FOREGROUND),
                    )
                    .when_some(description, |this, description| {
                        this.child(
                            Label::new(description)
                                .text_size(tokens::FONT_SIZE_SMALL)
                                .line_height(px(16.))
                                .text_color(tokens::MUTED),
                        )
                    }),
            )
            .child(
                Label::new(section.title())
                    .text_size(tokens::FONT_SIZE_SMALL)
                    .line_height(px(16.))
                    .text_color(tokens::MUTED),
            );
        row.on_click(
            cx.listener(move |this, _: &gpui_kit::ClickEvent, window, cx| {
                crate::app::state_mut(cx).settings_section = section;
                if let Some(search_state) = this.search_state.clone() {
                    search_state.update(cx, |state, cx| {
                        state.set_value("", window, cx);
                    });
                }
                cx.notify();
            }),
        )
    });
    _ = window;
    div()
        .w_full()
        .flex()
        .flex_col()
        .rounded(tokens::RADIUS_GROUP)
        .bg(tokens::GROUP_BOX_BG)
        .border_1()
        .border_color(tokens::BORDER)
        .children(rows)
}
