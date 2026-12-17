//! Cửa sổ Cài đặt: sidebar, tìm kiếm, header và các trang cốt lõi.
//! 設定ウィンドウ: サイドバー、検索、ヘッダー、主要ページ。

pub mod about;
pub mod dialogs;
pub mod general;
pub mod privacy;
pub mod search;
pub mod shortcuts;
pub mod typing;

use gpui_kit::component::input::InputState;
use gpui_kit::component::label::Label;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, ClickEvent, Context, ElementId, Entity, InteractiveElement as _, IntoElement,
    ParentElement as _, SharedString, StatefulInteractiveElement as _, Styled as _,
    TestSupportExt as _, Window, div, px,
};

use crate::app::{AppWindow, state};
use crate::assets::design_icon;
use crate::components::{AppSidebar, SidebarNavItem, SidebarSection, UiButton, UiSize};
use crate::routes::SettingsSection;
use crate::{i18n, tokens};

/// Render cửa sổ Cài đặt.
/// 設定ウィンドウを描画する。
pub fn render(
    view: &mut AppWindow,
    window: &mut Window,
    cx: &mut Context<AppWindow>,
) -> impl IntoElement {
    view.sync_selects(window, cx);
    let current = state(cx).settings_section;
    let search_state: Option<Entity<InputState>> = view.search_state.clone();
    let query = search_state
        .as_ref()
        .map(|state| state.read(cx).value().to_string())
        .unwrap_or_default();
    if let Some(search) = search_state.clone() {
        let placeholder = i18n::translate("common.search");
        search.update(cx, |state, cx| {
            state.set_placeholder(placeholder, window, cx);
        });
    }

    let sidebar = sidebar(current, search_state);
    let searching = !query.trim().is_empty();
    let header_title = if searching {
        i18n::translate("common.search")
    } else {
        current.title()
    };
    let reset_button = (!searching).then(|| match current {
        SettingsSection::Typing => Some((
            "settings-reset-typing",
            i18n::translate("common.restore_defaults"),
            false,
        )),
        SettingsSection::Shortcuts => Some((
            "settings-reset-shortcuts",
            i18n::translate("common.restore_defaults"),
            true,
        )),
        _ => None,
    });
    let reset_button = reset_button.flatten().map(|(id, label, shortcut)| {
        let id_owned: ElementId = id.into();
        UiButton::secondary(id_owned)
            .size(UiSize::Medium)
            .icon(design_icon("rotate-ccw").unwrap_or_default())
            .label(label)
            .on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                if shortcut {
                    shortcuts::open_restore_dialog(this, window, cx);
                } else {
                    typing::open_restore_dialog(this, window, cx);
                }
            }))
    });

    let body: AnyElement = if searching {
        div()
            .flex()
            .flex_col()
            .gap(tokens::SPACE_16)
            .child(search::render_results(&query, window, cx))
            .into_any_element()
    } else {
        match current {
            SettingsSection::General => general::render(view, window, cx).into_any_element(),
            SettingsSection::Typing => typing::render(view, window, cx).into_any_element(),
            SettingsSection::Shortcuts => shortcuts::render(view, window, cx).into_any_element(),
            SettingsSection::Privacy => privacy::render(view, window, cx).into_any_element(),
            SettingsSection::About => about::render(view, window, cx).into_any_element(),
        }
    };

    let header = div()
        .h(px(52.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_between()
        .px(px(24.))
        .border_b_1()
        .border_color(tokens::BORDER)
        .child(
            Label::new(header_title)
                .text_size(tokens::FONT_SIZE_TITLE)
                .line_height(px(20.))
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(tokens::FOREGROUND),
        )
        .when_some(reset_button, |this, button| this.child(button));

    let content = div()
        .flex_1()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .child(header)
        .child(
            div()
                .id("settings-body-scroll")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .child(
                    div()
                        .id("settings-body")
                        .test_support()
                        .flex()
                        .flex_col()
                        .gap(tokens::SPACE_20)
                        .px(px(24.))
                        .pt(px(16.))
                        .pb(px(24.))
                        .child(body),
                ),
        );

    div()
        .relative()
        .size_full()
        .flex()
        .overflow_hidden()
        .rounded(tokens::RADIUS_WINDOW)
        .border_1()
        .border_color(tokens::BORDER)
        .bg(tokens::WINDOW_BG)
        .text_color(tokens::FOREGROUND)
        .track_focus(&view.recorder_focus)
        .on_key_down(
            cx.listener(|this, event: &gpui_kit::KeyDownEvent, window, cx| {
                if this.recorder_open {
                    shortcuts::handle_recorder_key(this, event, window, cx);
                }
            }),
        )
        .child(sidebar)
        .child(content)
        .when(view.recorder_open, |this| {
            this.child(shortcuts::recorder_overlay(view, cx))
        })
}

fn sidebar(current: SettingsSection, search: Option<Entity<InputState>>) -> AppSidebar {
    let mut sidebar = AppSidebar::new("settings-sidebar", tokens::SIDEBAR_WIDTH)
        .section(SidebarSection::new("").item(nav_item(SettingsSection::General, current)));
    let mut input_section = SidebarSection::new(i18n::translate("settings.sections.input"));
    for section in [SettingsSection::Typing, SettingsSection::Shortcuts] {
        input_section = input_section.item(nav_item(section, current));
    }
    let mut system_section = SidebarSection::new(i18n::translate("settings.sections.system"));
    for section in [SettingsSection::Privacy, SettingsSection::About] {
        system_section = system_section.item(nav_item(section, current));
    }
    sidebar = sidebar.section(input_section).section(system_section);
    if let Some(search) = search {
        sidebar = sidebar.search(search);
    }
    sidebar
}

fn nav_item(section: SettingsSection, current: SettingsSection) -> SidebarNavItem {
    let item = SidebarNavItem::new(
        SharedString::from(format!("settings-nav-{}", section.icon_name())),
        section.title(),
    )
    .icon(design_icon(section.icon_name()).unwrap_or_default())
    .icon_tile(section.icon_tile_color())
    .active(section == current);
    item.on_click(move |_event: &ClickEvent, _window, cx| {
        crate::app::open_settings(cx, section);
    })
}
