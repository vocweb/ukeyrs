//! Trang Framework, chỉ có trên Linux.
use super::custom_item;
use crate::{fixtures, parts::*, prefs::System, tr};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme, Icon, Sizable, StyledExt as _,
        button::{Button, ButtonVariants},
        clipboard::Clipboard,
        h_flex,
        setting::{SettingGroup, SettingItem, SettingPage},
        v_flex,
    },
    *,
};

/// Dòng lệnh cần thêm cho ứng dụng XWayland.
const XMODIFIERS: &str = "XMODIFIERS=@im=fcitx";

/// Kết quả một mục kiểm tra.
fn check(ok: bool, cx: &App) -> Div {
    let (icon, color, text) = if ok {
        (IconName::CircleCheck, cx.theme().green, "fw_ok")
    } else {
        (IconName::TriangleAlert, cx.theme().yellow, "fw_warn")
    };
    h_flex()
        .gap_2()
        .text_color(color)
        .child(Icon::new(icon).small())
        .child(tr(text))
}
/// Thẻ lỗi ở đầu trang. `n` từ 1 đến 6, trùng với khóa ld_<n>.
fn problem(n: usize, cx: &App) -> Div {
    let action: AnyElement = match n {
        1 => primary("problem-start", "ld_1a", |_, cx| {
            crate::bridge::start_framework(cx)
        })
        .into_any_element(),
        2 => primary("problem-install", "ld_2a", |window, cx| {
            crate::bridge::copy_text(window, cx, crate::bridge::framework_install_command());
        })
        .icon(IconName::Copy)
        .into_any_element(),
        3 => primary("problem-configure", "fw_cfg_b", |_, cx| {
            crate::bridge::open_framework_config(cx)
        })
        .into_any_element(),
        5 => primary("problem-copy", "cv_copy", |window, cx| {
            crate::bridge::copy_text(window, cx, XMODIFIERS)
        })
        .icon(IconName::Copy)
        .into_any_element(),
        _ => primary("problem-guide", "ld_4a", |_, cx| {
            crate::bridge::open_framework_guide(cx)
        })
        .into_any_element(),
    };
    let code = (n == 5).then(|| {
        div()
            .px_3()
            .py_2()
            .rounded(cx.theme().radius)
            .bg(cx.theme().input_background())
            .border_1()
            .border_color(cx.theme().input)
            .font_family(cx.theme().mono_font_family.clone())
            .child(XMODIFIERS)
    });
    v_flex()
        .w_full()
        .gap_3()
        .text_sm()
        .child(
            h_flex()
                .items_start()
                .gap_3()
                .child(icon_tile(IconName::TriangleAlert, Tone::Warning, cx))
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap_1()
                        .child(div().font_semibold().child(tr(&format!("ld_{n}h"))))
                        .child(muted(tr(&format!("ld_{n}b")), cx)),
                ),
        )
        .children(code)
        .child(h_flex().gap_2().child(action).child(recheck()))
}
fn primary(id: &'static str, key: &str, run: impl Fn(&mut Window, &mut App) + 'static) -> Button {
    Button::new(id)
        .primary()
        .small()
        .label(tr(key))
        .on_click(move |_, window, cx| run(window, cx))
}
fn recheck() -> Button {
    small_button("recheck", "fw_recheck")
        .icon(IconName::RefreshCw)
        .on_click(|_, _, cx| crate::bridge::refresh_framework(cx))
}

pub fn page() -> SettingPage {
    let card = SettingItem::render(|_, _, cx| match cx.global::<System>().problem {
        Some(n) => problem(n, cx).into_any_element(),
        // Không có lỗi: dòng này chỉ còn nút kiểm tra lại và sao chép chẩn đoán.
        None => h_flex()
            .gap_2()
            .child(recheck())
            .child(
                h_flex()
                    .gap_1()
                    .child(
                        Clipboard::new("copy-diagnostics")
                            .value(fixtures::text("[CHẨN ĐOÁN]", || {
                                crate::bridge::framework_info(cx).diagnostics.into()
                            })),
                    )
                    .child(muted(tr("fw_copy"), cx)),
            )
            .into_any_element(),
    });
    SettingPage::new(tr("p_framework"))
        .icon(IconName::Puzzle)
        .resettable(false)
        .group(SettingGroup::new().item(card))
        .group(
            SettingGroup::new()
                .title(tr("fw_cur"))
                .item(custom_item("fw_name", Some("fw_name_d"), |_, cx| {
                    h_flex()
                        .gap_2()
                        .child(fixtures::text("Fcitx5 [BẢN]", || {
                            let info = crate::bridge::framework_info(cx);
                            if info.name.is_empty() {
                                tr("ld_2h")
                            } else if info.version.is_empty() {
                                info.name.into()
                            } else {
                                format!("{} {}", info.name, info.version).into()
                            }
                        }))
                        .child(success_tag(tr("active")))
                }))
                .item(custom_item("fw_sess", Some("fw_sess_d"), |_, cx| {
                    div().child(fixtures::text("KDE Plasma · Wayland", || {
                        crate::bridge::framework_info(cx).session.into()
                    }))
                }))
                .item(custom_item("fw_cfg", Some("fw_cfg_d"), |_, _| {
                    small_button("configure", "fw_cfg_b")
                        .icon(IconName::ExternalLink)
                        .on_click(|_, _, cx| crate::bridge::open_framework_config(cx))
                })),
        )
        .group(
            SettingGroup::new()
                .title(tr("fw_chk"))
                .footer(|_, _| tr("fw_f"))
                // Bốn kết quả kiểm tra lấy từ trạng thái framework hiện tại.
                // 四つのチェック結果を現在のフレームワーク状態から取得する。
                .item(custom_item("fw_c1", None, |_, cx| {
                    let ok = if fixtures::on() {
                        true
                    } else {
                        crate::bridge::framework_info(cx).running
                    };
                    check(ok, cx)
                }))
                .item(custom_item("fw_c2", None, |_, cx| {
                    let ok = if fixtures::on() {
                        true
                    } else {
                        crate::bridge::framework_info(cx).component_loaded
                    };
                    check(ok, cx)
                }))
                .item(custom_item("fw_c3", Some("fw_c3_d"), |_, cx| {
                    let ok = if fixtures::on() {
                        false
                    } else {
                        crate::bridge::framework_info(cx).xwayland
                    };
                    h_flex().gap_2().child(check(ok, cx)).child(
                        small_button("how-to-fix", "fw_howto").on_click(|_, _, cx| {
                            cx.global_mut::<System>().problem = Some(5);
                            cx.refresh_windows();
                        }),
                    )
                }))
                .item(custom_item("fw_c4", None, |_, cx| {
                    let ok = if fixtures::on() {
                        true
                    } else {
                        crate::bridge::framework_info(cx).preedit
                    };
                    check(ok, cx)
                })),
        )
}
