//! Hướng dẫn gỡ cài đặt.
use crate::{parts::*, tr};
use gpui_kit::{
    assets::IconName,
    component::{button::Button, h_flex, v_flex},
    *,
};

/// Cửa sổ hướng dẫn gỡ cài đặt.
/// アンインストール手順を表示するウィンドウ。
pub struct Uninstall;
impl Uninstall {
    /// Tạo cửa sổ gỡ cài đặt.
    /// アンインストールウィンドウを生成する。
    pub fn new(_: &str, _: &mut Window, _: &mut Context<Self>) -> Self {
        Self
    }
}
impl Render for Uninstall {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let package_icon = if cfg!(target_os = "linux") {
            IconName::Copy
        } else {
            IconName::FolderOpen
        };
        let link = |id, key: &str, icon| -> Button { small_button(id, key).icon(icon) };
        let actions = h_flex()
            .gap_2()
            .flex_wrap()
            .child(
                link("keyboard", "g_open_kb", IconName::ExternalLink)
                    .on_click(|_, _, cx| crate::bridge::open_keyboard_settings(cx)),
            )
            .child(
                link("package", "un_reveal", package_icon)
                    .on_click(|_, window, cx| crate::bridge::package_action(window, cx)),
            )
            .child(
                link("config", "un_cfg", IconName::FolderOpen)
                    .on_click(|_, _, cx| crate::bridge::reveal_config(cx)),
            );
        let body = v_flex()
            .p_5()
            .gap_4()
            .child(numbered(&["un_1", "un_2", "un_3", "un_4"], cx))
            .child(notice("uninstall-note", false, None, tr("un_note"), cx))
            .child(actions);
        frame("un_title", body, cx)
    }
}
