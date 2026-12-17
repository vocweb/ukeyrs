//! Trang Cài đặt › Giới thiệu với metadata build thật.
//! 実ビルドメタデータを使う設定 › 情報ページ。

use std::rc::Rc;

use gpui_kit::component::label::Label;
use gpui_kit::{
    Context, FontWeight, IntoElement, ParentElement as _, Styled as _, Window, div, px,
};

use crate::app::{AppWindow, state};
use crate::assets::design_icon;
use crate::components::{SettingField, SettingGroup, SettingItem, UiButton, UiSize};
use crate::{i18n, tokens};

fn info_row(id: &'static str, title_key: &'static str, value: String) -> SettingItem {
    SettingItem::new(
        id,
        i18n::translate(title_key),
        SettingField::Custom(Rc::new(move |_, _| {
            div()
                .child(
                    Label::new(value.clone())
                        .text_size(tokens::FONT_SIZE_BODY)
                        .line_height(px(16.))
                        .text_color(tokens::MUTED),
                )
                .into_any_element()
        })),
    )
}

/// Render trang Giới thiệu.
/// 情報ページを描画する。
pub fn render(
    _view: &mut AppWindow,
    _window: &mut Window,
    cx: &mut Context<AppWindow>,
) -> impl IntoElement {
    let metadata = state(cx).platform.app_metadata();
    let version_format = i18n::translate("settings.about.version_format");
    let version_value = version_format
        .replace("{version}", &metadata.version)
        .replace("{build}", &metadata.build);
    let source_url = metadata.source_url.clone();
    let notices_url = metadata.notices_url.clone();

    let hero = div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.))
        .pt(px(8.))
        .pb(px(4.))
        .w_full()
        .text_center()
        .child(
            div()
                .size(px(64.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(14.))
                .bg(tokens::PRIMARY)
                .border_1()
                .border_color(tokens::BRAND_TILE_BORDER)
                .child(
                    Label::new("Ư")
                        .text_size(px(32.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(tokens::PRIMARY_FOREGROUND),
                ),
        )
        .child(
            div().mt(px(6.)).child(
                Label::new(i18n::translate("app.name"))
                    .text_size(px(22.))
                    .line_height(px(28.))
                    .font_weight(FontWeight::BOLD)
                    .text_color(tokens::FOREGROUND),
            ),
        )
        .child(
            Label::new(i18n::translate("settings.about.tagline"))
                .text_size(tokens::FONT_SIZE_BODY)
                .line_height(px(16.))
                .text_color(tokens::MUTED),
        );

    let info_group = SettingGroup::new("settings-about-info")
        .item(info_row(
            "about-version",
            "settings.about.version",
            version_value,
        ))
        .item(info_row(
            "about-architecture",
            "settings.about.architecture",
            metadata.arch.clone(),
        ))
        .item(info_row(
            "about-license",
            "settings.about.license",
            metadata.license.clone(),
        ))
        .footnote(i18n::translate("settings.about.credit"));

    let buttons = div()
        .w_full()
        .flex()
        .items_center()
        .justify_center()
        .gap(tokens::SPACE_8)
        .child(
            UiButton::secondary("about-source-button")
                .size(UiSize::Medium)
                .icon(design_icon("code").unwrap_or_default())
                .label(i18n::translate("settings.about.source_code"))
                .on_click(move |_, _, cx| {
                    let host = state(cx).platform.clone();
                    let _ = host.open_url(&source_url);
                }),
        )
        .child(
            UiButton::secondary("about-notices-button")
                .size(UiSize::Medium)
                .icon(design_icon("scale").unwrap_or_default())
                .label(i18n::translate("settings.about.notices"))
                .on_click(move |_, _, cx| {
                    let host = state(cx).platform.clone();
                    let _ = host.open_url(&notices_url);
                }),
        );

    let uninstall = SettingGroup::new("settings-about-uninstall").item(
        SettingItem::new(
            "about-uninstall",
            i18n::translate("settings.about.uninstall.title"),
            SettingField::Custom(Rc::new(|_, _| div().into_any_element())),
        )
        .description(i18n::translate("settings.about.uninstall.description"))
        .leading_icon("book-open", gpui_kit::rgba(0x3A3A3CFF)),
    );

    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_20)
        .child(hero)
        .child(info_group)
        .child(buttons)
        .child(uninstall)
}
