//! Gallery component tương tác để kiểm chứng thị giác và hành vi.
//! 視覚・挙動検証用のインタラクティブなコンポーネントギャラリー。

use gpui_kit::component::input::InputState;
use gpui_kit::component::label::Label;
use gpui_kit::{
    App, ClickEvent, Context, Entity, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, SharedString, StatefulInteractiveElement as _, Styled, TestSupportExt as _, Window,
    div, px,
};

use crate::assets::{DESIGN_ICONS, design_icon};
use crate::components::{
    AppShell, AppSidebar, ButtonKind, RadioOption, SettingField, SettingGroup, SettingItem,
    SettingPage, SidebarNavItem, SidebarSection, TagTone, UiAlert, UiButton, UiCheckbox, UiInput,
    UiInputGroup, UiKbd, UiPopover, UiRadioGroup, UiSelect, UiStatusBar, UiStepper, UiSwitch,
    UiTag, UiToggleGroup, open_alert_dialog,
};
use crate::{i18n, tokens};

/// Trang gallery tương tác gồm token, control, icon, dialog và shell.
/// トークン、コントロール、アイコン、ダイアログ、枠を含む対話型ギャラリー。
pub struct GalleryView {
    switch_on: bool,
    switch_disabled: bool,
    checkbox_on: bool,
    radio_selected: Option<usize>,
    toggle_selected: usize,
    stepper_selected: usize,
    click_count: usize,
    search_state: Entity<InputState>,
    input_state: Entity<InputState>,
    disabled_input_state: Entity<InputState>,
    select_state: Entity<crate::components::UiSelectState>,
    last_locale: i18n::Locale,
}

impl GalleryView {
    /// Khởi tạo gallery với các state tương tác độc lập.
    /// 独立した対話状態でギャラリーを初期化する。
    pub fn new(window: &mut Window, cx: &mut App) -> Self {
        let search_state =
            crate::components::new_input_state(window, cx, i18n::translate("common.search"));
        let input_state = crate::components::new_input_state(
            window,
            cx,
            i18n::translate("settings.macros.find_placeholder"),
        );
        let disabled_input_state =
            crate::components::new_input_state(window, cx, i18n::translate("common.search"));
        let select_state = crate::components::new_select_state(
            vec![
                SharedString::from("Telex"),
                SharedString::from("VNI"),
                SharedString::from("VIQR"),
            ],
            Some(0),
            window,
            cx,
        );
        Self {
            switch_on: true,
            switch_disabled: true,
            checkbox_on: true,
            radio_selected: Some(0),
            toggle_selected: 0,
            stepper_selected: 1,
            click_count: 0,
            search_state,
            input_state,
            disabled_input_state,
            select_state,
            last_locale: i18n::current(cx),
        }
    }

    fn sync_locale(&mut self, window: &mut Window, cx: &mut Context<Self>, locale: i18n::Locale) {
        if self.last_locale == locale {
            return;
        }
        self.last_locale = locale;
        let search = i18n::translate("common.search");
        let field = i18n::translate("settings.macros.find_placeholder");
        self.search_state.update(cx, |state, cx| {
            state.set_placeholder(search.clone(), window, cx);
        });
        self.input_state.update(cx, |state, cx| {
            state.set_placeholder(field, window, cx);
        });
        self.disabled_input_state.update(cx, |state, cx| {
            state.set_placeholder(search, window, cx);
        });
    }
}

impl Render for GalleryView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let locale = i18n::current(cx);
        self.sync_locale(window, cx, locale);
        let sidebar = AppSidebar::new("gallery-sidebar", px(220.))
            .brand(i18n::translate("app.name"))
            .search(self.search_state.clone())
            .section(
                SidebarSection::new(i18n::translate("settings.nav.general"))
                    .item(
                        SidebarNavItem::new(
                            "gallery-nav-general",
                            i18n::translate("settings.nav.general"),
                        )
                        .active(true),
                    )
                    .item(
                        SidebarNavItem::new(
                            "gallery-nav-typing",
                            i18n::translate("settings.nav.typing"),
                        )
                        .icon(design_icon("keyboard").unwrap_or_default()),
                    )
                    .item(
                        SidebarNavItem::new(
                            "gallery-nav-encoding",
                            i18n::translate("settings.nav.encoding"),
                        )
                        .icon(design_icon("languages").unwrap_or_default()),
                    ),
            )
            .section(
                SidebarSection::new(i18n::translate("settings.nav.shortcuts")).item(
                    SidebarNavItem::new(
                        "gallery-nav-shortcuts",
                        i18n::translate("settings.nav.shortcuts"),
                    ),
                ),
            );

        let input_state = self.input_state.clone();
        let disabled_input_state = self.disabled_input_state.clone();
        let locale_label =
            SharedString::from(i18n::translate("settings.general.interface_language.label"));

        let content = div()
            .id("gallery-scroll")
            .test_support()
            .size_full()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(24.))
                    .p(px(24.))
                    .child(self.header_section(cx, locale))
                    .child(self.colors_section())
                    .child(self.typography_section())
                    .child(self.buttons_section(cx))
                    .child(self.controls_section(
                        cx,
                        locale_label.clone(),
                        input_state.clone(),
                        disabled_input_state.clone(),
                    ))
                    .child(self.feedback_section(cx))
                    .child(self.settings_section(cx, input_state, disabled_input_state))
                    .child(self.overlays_section(cx, locale_label))
                    .child(self.icons_section())
                    .child(self.states_section(cx)),
            );

        let status = UiStatusBar::new()
            .left(i18n::translate("main.title"))
            .right(format!("{} · dark", locale.code()));

        AppShell::new("gallery-shell")
            .title(i18n::translate("app.name"))
            .sidebar(sidebar)
            .content(content)
            .status_bar(status)
    }
}

impl GalleryView {
    fn header_section(&self, cx: &mut Context<Self>, locale: i18n::Locale) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .size(px(48.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(tokens::RADIUS_GROUP)
                    .bg(tokens::PRIMARY)
                    .text_color(tokens::PRIMARY_FOREGROUND)
                    .child(
                        Label::new("U")
                            .text_size(px(22.))
                            .font_weight(gpui_kit::FontWeight::BOLD),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        Label::new(SharedString::from("UKeyRs · Component Gallery"))
                            .text_size(tokens::FONT_SIZE_DISPLAY)
                            .font_weight(gpui_kit::FontWeight::BOLD),
                    )
                    .child(
                        Label::new(format!(
                            "{} · {} · {}",
                            i18n::translate("settings.general.theme.value"),
                            locale.code(),
                            i18n::translate("common.active"),
                        ))
                        .text_size(tokens::FONT_SIZE_CAPTION)
                        .text_color(tokens::MUTED),
                    ),
            )
            .child(
                UiButton::new("gallery-locale-toggle")
                    .kind(ButtonKind::Secondary)
                    .label(locale_label_for(locale))
                    .on_click(cx.listener(|_this, _: &ClickEvent, _window, cx| {
                        i18n::toggle(cx);
                    })),
            )
    }

    fn colors_section(&self) -> impl IntoElement {
        let swatches: [(&str, &str, gpui_kit::Rgba); 20] = [
            ("Window", "#1E1E20", tokens::WINDOW_BG),
            ("Title bar", "#232326", tokens::TITLE_BAR),
            ("Sidebar", "#252528", tokens::SIDEBAR_BG),
            ("Group box", "#2A2A2D", tokens::GROUP_BOX_BG),
            ("Border", "#38383B", tokens::BORDER),
            ("Input", "#1A1A1C", tokens::INPUT_BG),
            ("Input border", "#4A4A4E", tokens::INPUT_BORDER),
            ("Foreground", "#F2F2F7", tokens::FOREGROUND),
            ("Muted", "#A1A1A6", tokens::MUTED),
            ("Section label", "#8E8E93", tokens::SECTION_LABEL),
            ("Secondary", "#3A3A3C", tokens::SECONDARY_BG),
            ("Primary", "#0B6BD8", tokens::PRIMARY),
            ("Link", "#4DA3FF", tokens::LINK),
            ("Success", "#30D158", tokens::SUCCESS),
            ("Warning", "#FF9F0A", tokens::WARNING),
            ("Danger fg", "#FF7B73", tokens::DANGER_FG),
            ("Danger bg", "#D70015", tokens::DANGER_BG),
            ("Tab bar", "#2C2C2E", tokens::TAB_BAR_BG),
            ("Tab active", "#5A5A5E", tokens::TAB_ACTIVE_BG),
            ("Switch off", "#48484A", tokens::SWITCH_OFF),
        ];
        let grid =
            div()
                .flex()
                .flex_wrap()
                .gap(px(12.))
                .children(
                    swatches
                        .into_iter()
                        .enumerate()
                        .map(|(ix, (label, hex, color))| {
                            div()
                                .w(px(176.))
                                .flex()
                                .flex_col()
                                .gap(px(6.))
                                .rounded(tokens::RADIUS_CONTROL)
                                .border_1()
                                .border_color(tokens::SUBTLE_BORDER)
                                .bg(tokens::GROUP_BOX_BG)
                                .p(px(10.))
                                .child(
                                    div()
                                        .h(px(36.))
                                        .w_full()
                                        .rounded(tokens::RADIUS_SMALL_CONTROL)
                                        .border_1()
                                        .border_color(tokens::SUBTLE_BORDER)
                                        .bg(color),
                                )
                                .child(
                                    Label::new(format!("{} {label}", ix + 1))
                                        .text_size(tokens::FONT_SIZE_BODY)
                                        .font_weight(gpui_kit::FontWeight::SEMIBOLD),
                                )
                                .child(
                                    Label::new(SharedString::from(hex))
                                        .text_size(tokens::FONT_SIZE_CAPTION)
                                        .text_color(tokens::MUTED),
                                )
                        }),
                );
        section("Color tokens", grid)
    }

    fn typography_section(&self) -> impl IntoElement {
        div().flex().flex_wrap().gap(px(28.)).child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    Label::new("SF Pro / Inter")
                        .text_size(tokens::FONT_SIZE_DISPLAY)
                        .font_weight(gpui_kit::FontWeight::BOLD),
                )
                .child(
                    Label::new("22 px semibold")
                        .text_size(tokens::FONT_SIZE_TITLE)
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD),
                )
                .child(
                    Label::new("15 px heading")
                        .text_size(tokens::FONT_SIZE_HEADING)
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD),
                )
                .child(
                    Label::new("13 px body · Gõ tiếng Việt nhanh và chính xác.")
                        .text_size(tokens::FONT_SIZE_BODY),
                )
                .child(
                    Label::new("12 px caption · Kiểu gõ và bảng mã")
                        .text_size(tokens::FONT_SIZE_CAPTION)
                        .text_color(tokens::MUTED),
                )
                .child(
                    Label::new("11 px label · BỘ GÕ")
                        .text_size(tokens::FONT_SIZE_CAPTION)
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(tokens::SECTION_LABEL),
                ),
        )
    }

    fn buttons_section(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(
                UiButton::primary("gallery-btn-primary")
                    .label(i18n::translate("main.settings"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.click_count += 1;
                        cx.notify();
                    })),
            )
            .child(
                UiButton::new("gallery-btn-secondary")
                    .kind(ButtonKind::Secondary)
                    .label(i18n::translate("common.extension"))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.click_count += 1;
                        cx.notify();
                    })),
            )
            .child(
                UiButton::new("gallery-btn-ghost")
                    .kind(ButtonKind::Ghost)
                    .label(i18n::translate("common.open")),
            )
            .child(
                UiButton::new("gallery-btn-danger")
                    .kind(ButtonKind::Danger)
                    .label(i18n::translate("common.restore_defaults")),
            )
            .child(
                UiButton::new("gallery-btn-link")
                    .kind(ButtonKind::Link)
                    .label(i18n::translate("common.save")),
            )
            .child(
                UiButton::new("gallery-btn-icon")
                    .kind(ButtonKind::Secondary)
                    .icon(design_icon("settings-2").unwrap_or_default())
                    .accessibility_label(i18n::translate("settings.nav.general")),
            )
            .child(
                UiButton::new("gallery-btn-disabled")
                    .kind(ButtonKind::Primary)
                    .label(i18n::translate("common.save"))
                    .disabled(true),
            );
        div()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                Label::new("Buttons")
                    .text_size(tokens::FONT_SIZE_HEADING)
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD),
            )
            .child(row)
            .child(
                Label::new(format!("Clicks: {}", self.click_count))
                    .text_size(tokens::FONT_SIZE_BODY)
                    .text_color(tokens::MUTED),
            )
    }

    fn controls_section(
        &self,
        cx: &mut Context<Self>,
        locale_label: SharedString,
        input_state: Entity<InputState>,
        disabled_input_state: Entity<InputState>,
    ) -> impl IntoElement {
        let view = cx.entity();
        let view_switch = view.clone();
        let view_toggle = view.clone();
        let view_checkbox = view.clone();
        let view_radio = view.clone();
        let switches = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                UiSwitch::new("gallery-switch")
                    .label(locale_label)
                    .checked(self.switch_on)
                    .on_change(move |on: &bool, _, cx| {
                        let on = *on;
                        view_switch.update(cx, |this, cx| {
                            this.switch_on = on;
                            cx.notify();
                        });
                    }),
            )
            .child(
                UiSwitch::new("gallery-switch-off")
                    .label("Off")
                    .checked(false),
            )
            .child(
                UiSwitch::new("gallery-switch-disabled")
                    .label("Disabled")
                    .checked(self.switch_disabled)
                    .disabled(true),
            );

        let toggles = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                UiToggleGroup::new(
                    "gallery-toggle",
                    vec![
                        SharedString::from(i18n::translate("mode.vietnamese")),
                        SharedString::from(i18n::translate("mode.direct")),
                    ],
                )
                .selected(self.toggle_selected)
                .accessibility_label(i18n::translate("mode.label"))
                .on_change(move |ix, _, cx| {
                    view_toggle.update(cx, |this, cx| {
                        this.toggle_selected = ix;
                        cx.notify();
                    });
                }),
            )
            .child(
                UiToggleGroup::new(
                    "gallery-toggle-disabled",
                    vec![
                        SharedString::from(i18n::translate("mode.vietnamese")),
                        SharedString::from(i18n::translate("mode.direct")),
                    ],
                )
                .selected(0)
                .disabled(true),
            );

        let checks = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                UiCheckbox::new("gallery-checkbox")
                    .label(i18n::translate("converter.normalize_nfc"))
                    .checked(self.checkbox_on)
                    .on_change(move |on: &bool, _, cx| {
                        let on = *on;
                        view_checkbox.update(cx, |this, cx| {
                            this.checkbox_on = on;
                            cx.notify();
                        });
                    }),
            )
            .child(
                UiCheckbox::new("gallery-checkbox-disabled")
                    .label("Disabled")
                    .checked(true)
                    .disabled(true),
            )
            .child(
                UiRadioGroup::new(vec![
                    RadioOption::new("gallery-radio-0", i18n::translate("input_method.telex")),
                    RadioOption::new("gallery-radio-1", i18n::translate("input_method.vni")),
                ])
                .selected(self.radio_selected)
                .on_change(move |ix, _, cx| {
                    view_radio.update(cx, |this, cx| {
                        this.radio_selected = Some(ix);
                        cx.notify();
                    });
                }),
            );

        let inputs = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                UiInput::new("gallery-input", input_state.clone())
                    .aria_label(i18n::translate("settings.macros.find_placeholder")),
            )
            .child(
                UiInput::new("gallery-input-search", self.search_state.clone())
                    .prefix(design_icon("search").unwrap_or_default())
                    .aria_label(i18n::translate("common.search")),
            )
            .child(
                UiInputGroup::new("gallery-input-group", input_state)
                    .leading_addon("⌘")
                    .addon(i18n::translate("common.extension")),
            )
            .child(
                UiInput::new("gallery-input-disabled", disabled_input_state)
                    .disabled(true)
                    .aria_label("Disabled"),
            );

        let pickers = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(
                UiSelect::new("gallery-select", self.select_state.clone())
                    .placeholder(i18n::translate("input_method.label"))
                    .accessibility_label(i18n::translate("input_method.label")),
            )
            .child(
                UiSelect::new("gallery-select-disabled", self.select_state.clone())
                    .placeholder(i18n::translate("input_method.label"))
                    .disabled(true),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(UiKbd::label("Space"))
                    .child(UiKbd::label("⌘"))
                    .child(UiKbd::label("Esc")),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .child(UiTag::new(
                        i18n::translate("common.active"),
                        TagTone::Success,
                    ))
                    .child(UiTag::new(
                        i18n::translate("common.extension"),
                        TagTone::Info,
                    ))
                    .child(UiTag::new(
                        i18n::translate("common.default"),
                        TagTone::Neutral,
                    ))
                    .child(UiTag::new(
                        i18n::translate("common.danger"),
                        TagTone::Warning,
                    )),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                Label::new("Controls")
                    .text_size(tokens::FONT_SIZE_HEADING)
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(28.))
                    .child(column("Switches", switches))
                    .child(column("Toggle group", toggles))
                    .child(column("Checkbox & Radio", checks))
                    .child(column("Inputs", inputs))
                    .child(column("Select & Tag", pickers)),
            )
    }

    fn feedback_section(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let alerts = div()
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(UiAlert::new(
                "gallery-alert-info",
                "Info · UKeyRs hoạt động ngoại tuyến.",
            ))
            .child(
                UiAlert::new("gallery-alert-success", "Success · Đã khôi phục mặc định.")
                    .kind(crate::components::AlertKind::Success),
            )
            .child(
                UiAlert::new("gallery-alert-warning", "Warning · Kiểm tra bảng mã cũ.")
                    .kind(crate::components::AlertKind::Warning),
            )
            .child(
                UiAlert::new("gallery-alert-error", "Error · Không thể mở tệp.")
                    .kind(crate::components::AlertKind::Error),
            );
        let stepper = UiStepper::new(
            "gallery-stepper",
            vec![
                SharedString::from(i18n::translate("onboarding.steps.welcome")),
                SharedString::from(i18n::translate("onboarding.steps.add_source")),
                SharedString::from(i18n::translate("onboarding.steps.security")),
            ],
        )
        .selected(self.stepper_selected)
        .on_change(move |ix, _, cx| {
            view.update(cx, |this, cx| {
                this.stepper_selected = ix;
                cx.notify();
            });
        });
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                Label::new("Feedback")
                    .text_size(tokens::FONT_SIZE_HEADING)
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(28.))
                    .child(column("Alerts", alerts))
                    .child(column("Stepper", stepper)),
            )
    }

    fn settings_section(
        &self,
        cx: &mut Context<Self>,
        input_state: Entity<InputState>,
        disabled_input_state: Entity<InputState>,
    ) -> impl IntoElement {
        let view = cx.entity();
        let page = SettingPage::new("gallery-settings-page", i18n::translate("main.title"))
            .description(i18n::translate("settings.general.appearance"))
            .group(
                SettingGroup::new("gallery-settings-group")
                    .item(
                        SettingItem::new(
                            "gallery-setting-typing",
                            i18n::translate("input_method.label"),
                            SettingField::Input(Box::new(
                                UiInput::new("gallery-setting-input", input_state)
                                    .aria_label(i18n::translate("input_method.label")),
                            )),
                        )
                        .description(i18n::translate("settings.general.typing_mode.description")),
                    )
                    .item(
                        SettingItem::new(
                            "gallery-setting-encoding",
                            i18n::translate("encoding.unicode_precomposed"),
                            SettingField::Select(Box::new(
                                UiSelect::new("gallery-setting-select", self.select_state.clone())
                                    .placeholder(i18n::translate("input_method.label")),
                            )),
                        )
                        .description(i18n::translate("settings.general.input_source.description")),
                    )
                    .item(
                        SettingItem::new(
                            "gallery-setting-switch",
                            i18n::translate("settings.general.interface_language.label"),
                            SettingField::Switch(
                                UiSwitch::new("gallery-setting-switch-control")
                                    .checked(self.switch_on)
                                    .label(i18n::translate("language.vietnamese"))
                                    .on_change(move |on: &bool, _, cx| {
                                        let on = *on;
                                        view.update(cx, |this, cx| {
                                            this.switch_on = on;
                                            cx.notify();
                                        });
                                    }),
                            ),
                        )
                        .description(i18n::translate(
                            "settings.general.interface_language.description",
                        )),
                    )
                    .item(
                        SettingItem::new(
                            "gallery-setting-disabled",
                            i18n::translate("settings.general.theme.label"),
                            SettingField::Input(Box::new(
                                UiInput::new(
                                    "gallery-setting-disabled-input",
                                    disabled_input_state,
                                )
                                .disabled(true),
                            )),
                        )
                        .description(i18n::translate("settings.general.theme.description")),
                    ),
            );
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                Label::new("Settings page · SettingGroup · SettingItem")
                    .text_size(tokens::FONT_SIZE_HEADING)
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD),
            )
            .child(
                div()
                    .w(px(640.))
                    .h(px(360.))
                    .rounded(tokens::RADIUS_GROUP)
                    .border_1()
                    .border_color(tokens::BORDER)
                    .overflow_hidden()
                    .child(page),
            )
    }

    fn overlays_section(
        &self,
        cx: &mut Context<Self>,
        locale_label: SharedString,
    ) -> impl IntoElement {
        let dialog_button = UiButton::new("gallery-open-dialog")
            .kind(ButtonKind::Danger)
            .label(i18n::translate("common.restore_defaults"))
            .on_click(cx.listener(|_this, _, window, cx| {
                let config = crate::components::AlertDialogConfig::new(
                    i18n::translate("dialogs.restore_defaults.title"),
                    i18n::translate("dialogs.restore_defaults.body"),
                    i18n::translate("common.restore_defaults"),
                    i18n::translate("common.cancel"),
                )
                .danger(true)
                .on_confirm(|_, _, _| true)
                .on_cancel(|_, _, _| true);
                open_alert_dialog(window, cx, config);
            }));

        let popover_content =
            |_state: &mut gpui_kit::component::popover::PopoverState,
             _window: &mut Window,
             _cx: &mut gpui_kit::Context<gpui_kit::component::popover::PopoverState>| {
                div()
                    .id("gallery-popover-content")
                    .test_support()
                    .w(px(220.))
                    .rounded(tokens::RADIUS_MENU)
                    .border_1()
                    .border_color(tokens::BORDER)
                    .bg(tokens::POPOVER_BG)
                    .p(px(10.))
                    .child(
                        Label::new(i18n::translate("dialogs.record_shortcut.body"))
                            .text_size(tokens::FONT_SIZE_CAPTION)
                            .text_color(tokens::MUTED),
                    )
                    .into_any_element()
            };
        let trigger = UiButton::new("gallery-popover-trigger")
            .kind(ButtonKind::Secondary)
            .label(locale_label);
        let popover = UiPopover::new("gallery-popover", trigger, popover_content);

        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                Label::new("Dialogs & Popovers")
                    .text_size(tokens::FONT_SIZE_HEADING)
                    .font_weight(gpui_kit::FontWeight::SEMIBOLD),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(dialog_button)
                    .child(popover),
            )
            .child(
                Label::new("Dialog surface · #2A2A2DCC")
                    .text_size(tokens::FONT_SIZE_CAPTION)
                    .text_color(tokens::MUTED),
            )
    }

    fn icons_section(&self) -> impl IntoElement {
        let grid = div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .children(DESIGN_ICONS.iter().map(|icon| {
                div()
                    .w(px(128.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .rounded(tokens::RADIUS_SMALL_CONTROL)
                    .border_1()
                    .border_color(tokens::SUBTLE_BORDER)
                    .bg(tokens::GROUP_BOX_BG)
                    .px(px(8.))
                    .py(px(6.))
                    .child(
                        design_icon(icon.name)
                            .map(|icon| icon.size(px(20.)))
                            .unwrap_or_default(),
                    )
                    .child(
                        Label::new(SharedString::from(icon.name))
                            .text_size(tokens::FONT_SIZE_CAPTION)
                            .text_color(tokens::FOREGROUND),
                    )
            }));
        section("Icons · Lucide (41)", grid)
    }

    fn states_section(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let view = cx.entity();
        let view_checkbox = view.clone();
        let view_switch = view;
        let row = div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(UiButton::primary("gallery-state-default").label(i18n::translate("common.save")))
            .child(
                UiButton::new("gallery-state-selected")
                    .kind(ButtonKind::Secondary)
                    .label(i18n::translate("common.active"))
                    .selected(true),
            )
            .child(
                UiButton::new("gallery-state-disabled")
                    .kind(ButtonKind::Secondary)
                    .label(i18n::translate("common.default"))
                    .disabled(true),
            )
            .child(
                UiCheckbox::new("gallery-state-checkbox")
                    .label("Checked")
                    .checked(true)
                    .on_change(move |on: &bool, _, cx| {
                        let on = *on;
                        view_checkbox.update(cx, |this, cx| {
                            this.checkbox_on = on;
                            cx.notify();
                        });
                    }),
            )
            .child(
                UiSwitch::new("gallery-state-switch")
                    .label("On")
                    .checked(true)
                    .on_change(move |on: &bool, _, cx| {
                        let on = *on;
                        view_switch.update(cx, |this, cx| {
                            this.switch_on = on;
                            cx.notify();
                        });
                    }),
            );
        section(
            "States · default / selected / checked / disabled / focus",
            row,
        )
    }
}

fn section(title: &str, child: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(12.))
        .p(px(16.))
        .rounded(tokens::RADIUS_GROUP)
        .border_1()
        .border_color(tokens::BORDER)
        .bg(tokens::WINDOW_BG)
        .child(
            Label::new(SharedString::from(title.to_owned()))
                .text_size(tokens::FONT_SIZE_HEADING)
                .font_weight(gpui_kit::FontWeight::SEMIBOLD),
        )
        .child(child)
}

fn column(title: &str, child: impl IntoElement) -> impl IntoElement {
    div()
        .w(px(230.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            Label::new(SharedString::from(title.to_owned()))
                .text_size(tokens::FONT_SIZE_CAPTION)
                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                .text_color(tokens::MUTED),
        )
        .child(child)
}

fn locale_label_for(locale: i18n::Locale) -> SharedString {
    let _ = locale;
    SharedString::from("VI / EN")
}

/// Dựng một nút kiểm tra dialog nguy hiểm độc lập, dùng trong test ví dụ.
/// テスト用に危険ダイアログを開く独立ボタンを生成する。
pub fn open_restore_defaults_dialog(window: &mut Window, cx: &mut App) {
    let config = crate::components::AlertDialogConfig::new(
        i18n::translate("dialogs.restore_defaults.title"),
        i18n::translate("dialogs.restore_defaults.body"),
        i18n::translate("common.restore_defaults"),
        i18n::translate("common.cancel"),
    )
    .danger(true)
    .on_confirm(|_, _, _| true)
    .on_cancel(|_, _, _| true);
    open_alert_dialog(window, cx, config);
}
