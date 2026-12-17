//! Màn hình Onboarding 4 bước theo thiết kế oracle.
//! オラクルデザイン準拠の 4 ステップオンボーディング画面。

use gpui_kit::component::label::Label;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    AnyElement, ClickEvent, Context, InteractiveElement as _, IntoElement, ParentElement as _,
    Role, SharedString, StatefulInteractiveElement as _, Styled as _, TestSupportExt as _, Window,
    div, px,
};
use ukeyrs_config::KeyCombo;

use crate::app::{AppWindow, finish_onboarding, state};
use crate::assets::design_icon;
use crate::components::{ButtonKind, UiButton, UiKbd};
use crate::routes;
use crate::tokens;

const STEP_COUNT: usize = 4;

fn step_label_key(index: usize) -> &'static str {
    match index {
        0 => "onboarding.steps.welcome",
        1 => "onboarding.steps.add_source",
        2 => "onboarding.steps.switch_modes",
        _ => "onboarding.steps.security",
    }
}

fn sidebar(view: &AppWindow, cx: &mut Context<AppWindow>) -> impl IntoElement {
    let current = view.onboarding_step.min(STEP_COUNT - 1);
    let steps = (0..STEP_COUNT).map(|index| {
        let done = index < current;
        let cur = index == current;
        let label = i18n_label(step_label_key(index));
        let circle_color = if cur {
            tokens::LINK
        } else if done {
            tokens::PRIMARY
        } else {
            tokens::INPUT_BORDER
        };
        let number_color = if cur { tokens::LINK } else { tokens::MUTED };
        let circle = if done {
            div()
                .size(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(tokens::PRIMARY)
                .flex_shrink_0()
                .child(
                    Label::new("✓")
                        .text_size(px(12.))
                        .font_weight(gpui_kit::FontWeight::BOLD)
                        .text_color(tokens::PRIMARY_FOREGROUND),
                )
        } else {
            let number = index + 1;
            div()
                .size(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .when(cur, |this| this.border_2())
                .when(!cur, |this| this.border_1())
                .border_color(circle_color)
                .flex_shrink_0()
                .child(
                    Label::new(SharedString::from(number.to_string()))
                        .text_size(px(12.))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(number_color),
                )
        };
        div()
            .id(SharedString::from(format!("onboarding-step-{index}")))
            .test_support()
            .role(Role::Button)
            .aria_label(label.clone())
            .h(px(36.))
            .flex()
            .items_center()
            .gap(px(10.))
            .px(px(8.))
            .rounded(px(6.))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                this.onboarding_step = index;
                cx.notify();
            }))
            .child(circle)
            .child(
                Label::new(label)
                    .text_size(px(13.))
                    .font_weight(if cur {
                        gpui_kit::FontWeight::SEMIBOLD
                    } else {
                        gpui_kit::FontWeight::NORMAL
                    })
                    .text_color(tokens::FOREGROUND),
            )
    });

    div()
        .w(tokens::ONBOARDING_SIDEBAR_WIDTH)
        .h_full()
        .flex()
        .flex_shrink_0()
        .flex_col()
        .gap(px(22.))
        .px(px(14.))
        .py(px(18.))
        .bg(tokens::SIDEBAR_BG_BLENDED)
        .border_r_1()
        .border_color(tokens::HAIRLINE)
        // Chừa chỗ cho đèn giao thông native của cửa sổ macOS.
        // macOS のネイティブ信号機用の余白を確保する。
        .child(div().h(px(12.)).w_full())
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.))
                .child(
                    div()
                        .size(px(32.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(7.))
                        .bg(tokens::PRIMARY)
                        .border_1()
                        .border_color(tokens::BRAND_TILE_BORDER)
                        .flex_shrink_0()
                        .child(
                            Label::new("Ư")
                                .text_size(px(16.))
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(tokens::PRIMARY_FOREGROUND),
                        ),
                )
                .child(
                    Label::new(i18n_label("app.name"))
                        .text_size(px(15.))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(tokens::FOREGROUND),
                ),
        )
        .child(div().flex().flex_col().gap(px(2.)).children(steps))
}

fn i18n_label(key: &str) -> String {
    crate::i18n::translate(key)
}

fn heading(key: &str) -> impl IntoElement {
    Label::new(i18n_label(key))
        .text_size(tokens::FONT_SIZE_HEADING)
        .font_weight(gpui_kit::FontWeight::BOLD)
        .line_height(px(26.))
        .text_color(tokens::FOREGROUND)
}

fn fact_row(icon: &str, text: String) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(px(10.))
        .child(
            div()
                .size(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .bg(tokens::ONBOARDING_FACT_BG)
                .flex_shrink_0()
                .child(
                    design_icon(icon)
                        .unwrap_or_default()
                        .size(px(14.))
                        .text_color(tokens::PRIMARY_FOREGROUND),
                ),
        )
        .child(
            Label::new(text)
                .text_size(tokens::FONT_SIZE_BODY)
                .line_height(px(18.))
                .text_color(tokens::FOREGROUND),
        )
}

fn kbd_tokens(tokens_list: &[String]) -> impl IntoElement {
    div().flex().items_center().gap(tokens::SPACE_4).children(
        tokens_list
            .iter()
            .map(|token| UiKbd::label(SharedString::from(token.clone()))),
    )
}

fn numbered_step(index: usize, text: String) -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .gap(tokens::SPACE_12)
        .px(px(14.))
        .py(px(10.))
        .when(index > 0, |this| {
            this.border_t_1().border_color(tokens::BORDER)
        })
        .child(
            div()
                .size(px(24.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(tokens::SECONDARY_BG)
                .flex_shrink_0()
                .child(
                    Label::new(SharedString::from((index + 1).to_string()))
                        .text_size(px(12.))
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(tokens::FOREGROUND),
                ),
        )
        .child(
            Label::new(text)
                .text_size(tokens::FONT_SIZE_BODY)
                .line_height(px(18.))
                .text_color(tokens::FOREGROUND),
        )
}

fn switch_card(
    icon: &str,
    tile_color: gpui_kit::Rgba,
    title: String,
    shortcut: Vec<String>,
    description: String,
) -> impl IntoElement {
    div()
        .flex()
        .items_start()
        .gap(tokens::SPACE_12)
        .p(px(14.))
        .rounded(tokens::RADIUS_GROUP)
        .bg(tokens::GROUP_BOX_BG)
        .border_1()
        .border_color(tokens::BORDER)
        .child(
            div()
                .size(px(28.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(7.))
                .bg(tile_color)
                .flex_shrink_0()
                .child(
                    design_icon(icon)
                        .unwrap_or_default()
                        .size(px(15.))
                        .text_color(tokens::PRIMARY_FOREGROUND),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(tokens::SPACE_8)
                .min_w_0()
                .child(
                    Label::new(title)
                        .text_size(tokens::FONT_SIZE_BODY)
                        .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                        .text_color(tokens::FOREGROUND),
                )
                .child(kbd_tokens(&shortcut))
                .child(
                    Label::new(description)
                        .text_size(tokens::FONT_SIZE_SMALL)
                        .line_height(px(16.))
                        .text_color(tokens::MUTED),
                ),
        )
}

fn welcome_step(is_macos: bool) -> impl IntoElement {
    let title_key = if is_macos {
        "onboarding.welcome.title"
    } else {
        "onboarding.other.welcome.title"
    };
    let body_key = if is_macos {
        "onboarding.welcome.body"
    } else {
        "onboarding.other.welcome.body"
    };
    let permissions_key = if is_macos {
        "onboarding.welcome.facts.permissions"
    } else {
        "onboarding.other.welcome.fact_permissions"
    };
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(heading(title_key))
        .child(
            Label::new(i18n_label(body_key))
                .text_size(tokens::FONT_SIZE_BODY)
                .line_height(px(20.))
                .text_color(tokens::SUBTLE_TEXT),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .mt(px(4.))
                .child(fact_row("lock", i18n_label(permissions_key)))
                .child(fact_row(
                    "wifi-off",
                    i18n_label("onboarding.welcome.facts.privacy"),
                ))
                .child(fact_row(
                    "keyboard",
                    i18n_label("onboarding.welcome.facts.marks"),
                )),
        )
}

fn add_source_step(is_macos: bool) -> impl IntoElement {
    let title_key = if is_macos {
        "onboarding.add_source.title"
    } else {
        "onboarding.other.add_source.title"
    };
    let steps: Vec<String> = (1..=4)
        .map(|index| {
            let key = if is_macos {
                format!("onboarding.add_source.step_{index}")
            } else {
                format!("onboarding.other.add_source.step_{index}")
            };
            i18n_label(&key)
        })
        .collect();
    let keyboard_label = if is_macos {
        i18n_label("actions.open_keyboard_settings")
    } else {
        i18n_label("actions.open_keyboard_settings_other")
    };
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(heading(title_key))
        .child(
            div()
                .flex()
                .flex_col()
                .rounded(tokens::RADIUS_GROUP)
                .bg(tokens::GROUP_BOX_BG)
                .border_1()
                .border_color(tokens::BORDER)
                .children(
                    steps
                        .into_iter()
                        .enumerate()
                        .map(|(index, text)| numbered_step(index, text)),
                ),
        )
        .when(cfg!(not(target_os = "linux")), |this| {
            this.child(
                UiButton::secondary("onboarding-open-keyboard-settings")
                    .icon(design_icon("external-link").unwrap_or_default())
                    .label(keyboard_label)
                    .on_click(|_, _, cx| {
                        let host = state(cx).platform.clone();
                        let _ = host.open_keyboard_settings();
                    }),
            )
        })
}

fn switch_modes_step(
    is_macos: bool,
    shortcut: &KeyCombo,
    shortcut_enabled: bool,
) -> impl IntoElement {
    let source_title_key = if is_macos {
        "onboarding.switch_modes.source_switch.title"
    } else {
        "onboarding.other.switch_modes.source_switch.title"
    };
    let source_desc_key = if is_macos {
        "onboarding.switch_modes.source_switch.description"
    } else {
        "onboarding.other.switch_modes.source_switch.description"
    };
    let source_tokens: Vec<String> = if is_macos {
        vec!["⌃".into(), "Space".into()]
    } else if cfg!(target_os = "windows") {
        vec!["Win".into(), "Space".into()]
    } else {
        vec!["Super".into(), "Space".into()]
    };
    let ve_tokens = if shortcut_enabled {
        routes::shortcut_tokens(shortcut)
    } else {
        Vec::new()
    };
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(heading("onboarding.switch_modes.title"))
        .child(switch_card(
            "languages",
            tokens::SIDEBAR_ICON_SHORTCUTS,
            i18n_label(source_title_key),
            source_tokens,
            i18n_label(source_desc_key),
        ))
        .child(switch_card(
            "keyboard",
            tokens::SIDEBAR_ICON_TYPING,
            i18n_label("onboarding.switch_modes.ve_switch.title"),
            ve_tokens,
            i18n_label("onboarding.switch_modes.ve_switch.description"),
        ))
}

fn security_step(is_macos: bool) -> impl IntoElement {
    let title_key = if is_macos {
        "onboarding.password.title"
    } else {
        "onboarding.other.password.title"
    };
    let body_key = if is_macos {
        "onboarding.password.body"
    } else {
        "onboarding.other.password.body"
    };
    let warning_title_key = if is_macos {
        "settings.privacy.terminal_warning.title"
    } else {
        "onboarding.other.password.warning_title"
    };
    let warning_body_key = if is_macos {
        "settings.privacy.terminal_warning.body"
    } else {
        "onboarding.other.password.warning_body"
    };
    div()
        .flex()
        .flex_col()
        .gap(tokens::SPACE_16)
        .child(heading(title_key))
        .child(
            Label::new(i18n_label(body_key))
                .text_size(tokens::FONT_SIZE_BODY)
                .line_height(px(20.))
                .text_color(tokens::SUBTLE_TEXT),
        )
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(10.))
                .px(px(12.))
                .py(px(10.))
                .rounded(px(8.))
                .bg(tokens::WARNING_SOFT_BG)
                .border_1()
                .border_color(tokens::WARNING_SOFT_BORDER)
                .child(
                    div()
                        .flex()
                        .items_center()
                        .mt(px(1.))
                        .flex_shrink_0()
                        .child(
                            design_icon("terminal")
                                .unwrap_or_default()
                                .size(px(16.))
                                .text_color(tokens::WARNING_ICON),
                        ),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            Label::new(i18n_label(warning_title_key))
                                .text_size(tokens::FONT_SIZE_BODY)
                                .font_weight(gpui_kit::FontWeight::SEMIBOLD)
                                .line_height(px(16.))
                                .text_color(tokens::FOREGROUND),
                        )
                        .child(
                            Label::new(i18n_label(warning_body_key))
                                .text_size(tokens::FONT_SIZE_SMALL)
                                .line_height(px(16.))
                                .text_color(tokens::SUBTLE_TEXT),
                        ),
                ),
        )
        .child(
            Label::new(i18n_label("onboarding.password.undo"))
                .text_size(tokens::FONT_SIZE_SMALL)
                .line_height(px(16.))
                .text_color(tokens::MUTED),
        )
}

/// Render màn hình Onboarding.
/// オンボーディング画面を描画する。
pub fn render(
    view: &mut AppWindow,
    _window: &mut Window,
    cx: &mut Context<AppWindow>,
) -> impl IntoElement {
    let step = view.onboarding_step.min(STEP_COUNT - 1);
    view.onboarding_step = step;
    let is_macos = cfg!(target_os = "macos");
    let app_state = state(cx);
    let shortcut = app_state.config.shortcut.combo.clone();
    let shortcut_enabled = app_state.config.shortcut.enabled;

    let content: AnyElement = match step {
        0 => welcome_step(is_macos).into_any_element(),
        1 => add_source_step(is_macos).into_any_element(),
        2 => switch_modes_step(is_macos, &shortcut, shortcut_enabled).into_any_element(),
        _ => security_step(is_macos).into_any_element(),
    };

    let footer = div()
        .flex()
        .items_center()
        .justify_between()
        .px(px(28.))
        .py(px(14.))
        .border_t_1()
        .border_color(tokens::BORDER)
        .child(
            Label::new(format!(
                "{} {}/{}",
                i18n_label("onboarding.step_counter.label"),
                step + 1,
                STEP_COUNT
            ))
            .text_size(tokens::FONT_SIZE_SMALL)
            .text_color(tokens::MUTED),
        )
        .child(
            div()
                .flex()
                .gap(tokens::SPACE_8)
                .when(step > 0, |this| {
                    this.child(
                        UiButton::secondary("onboarding-back")
                            .label(i18n_label("onboarding.actions.back"))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                if this.onboarding_step > 0 {
                                    this.onboarding_step -= 1;
                                }
                                cx.notify();
                            })),
                    )
                })
                .when(step < STEP_COUNT - 1, |this| {
                    this.child(
                        UiButton::primary("onboarding-next")
                            .kind(ButtonKind::Primary)
                            .label(i18n_label("onboarding.actions.next"))
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                                if this.onboarding_step < STEP_COUNT - 1 {
                                    this.onboarding_step += 1;
                                }
                                cx.notify();
                            })),
                    )
                })
                .when(step == STEP_COUNT - 1, |this| {
                    this.child(
                        UiButton::primary("onboarding-finish")
                            .kind(ButtonKind::Primary)
                            .label(i18n_label("onboarding.actions.finish"))
                            .on_click(|_, _, cx| {
                                let _ = finish_onboarding(cx);
                            }),
                    )
                }),
        );

    div()
        .size_full()
        .flex()
        .overflow_hidden()
        .rounded(tokens::RADIUS_WINDOW)
        .border_1()
        .border_color(tokens::BORDER)
        .bg(tokens::WINDOW_BG)
        .text_color(tokens::FOREGROUND)
        .child(sidebar(view, cx))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h_full()
                .flex()
                .flex_col()
                .child(
                    div()
                        .id("onboarding-content-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .px(px(28.))
                        .pt(px(36.))
                        .pb(px(20.))
                        .child(div().flex().flex_col().gap(tokens::SPACE_16).child(content)),
                )
                .child(footer),
        )
}
