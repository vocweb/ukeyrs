//! Thông báo bản quyền.
use crate::{parts::*, tr};
use gpui_kit::{
    base::SelectableText,
    component::{
        ActiveTheme, StyledExt as _, ThemeStyled as _, clipboard::Clipboard, h_flex, v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};

/// Tên, giấy phép, toàn văn. Danh sách thật sinh từ phụ thuộc khi build, giữ đúng thứ tự: lõi UniKey đứng đầu.
fn entries() -> Vec<(SharedString, &'static str, &'static str)> {
    if crate::fixtures::on() {
        return vec![
            (
                tr("lc_core"),
                "[GIẤY PHÉP]",
                "Copyright (C) Phạm Kim Long\n\n[TOÀN VĂN GIẤY PHÉP]",
            ),
            ("GPUI Kit".into(), "Apache-2.0", "[TOÀN VĂN GIẤY PHÉP]"),
            ("GPUI".into(), "Apache-2.0", "[TOÀN VĂN GIẤY PHÉP]"),
            ("Lucide".into(), "ISC", "[TOÀN VĂN GIẤY PHÉP]"),
        ];
    }
    const APACHE: &str = include_str!("../../../../../third_party/gpui-component/LICENSE-APACHE");
    const CORE_LICENSE: &str = concat!(
        include_str!("../../../../../LICENSE"),
        "\n\n",
        include_str!("../../../../../NOTICE")
    );
    vec![
        (tr("lc_core"), "MIT", CORE_LICENSE),
        ("GPUI Kit".into(), "Apache-2.0", APACHE),
        ("GPUI".into(), "Apache-2.0", APACHE),
        (
            "Lucide".into(),
            "ISC",
            include_str!("../assets/licenses/LICENSE-LUCIDE"),
        ),
    ]
}

/// Cửa sổ thông báo bản quyền và giấy phép thành phần.
/// コンポーネントの著作権とライセンスを表示するウィンドウ。
pub struct Licenses {
    selected: usize,
    focus: Vec<FocusHandle>,
}
impl Licenses {
    /// Tạo cửa sổ bản quyền, mỗi dòng có focus riêng cho điều hướng bàn phím.
    /// ライセンスウィンドウを生成し、各行にキーボード操作用のフォーカスを割り当てる。
    pub fn new(_: &str, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let focus = (0..entries().len())
            .map(|_| cx.focus_handle().tab_stop(true))
            .collect();
        Self { selected: 0, focus }
    }
}
impl Render for Licenses {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entries = entries();
        let (name, _, text) = entries[self.selected].clone();
        let list = entries
            .into_iter()
            .enumerate()
            .map(|(ix, (name, license, _))| {
                let on = ix == self.selected;
                let focused = self.focus[ix].is_focused(window) && window.last_input_was_keyboard();
                v_flex()
                    .id(ix)
                    .test_support()
                    .track_focus(&self.focus[ix])
                    .role(Role::Button)
                    .aria_selected(on)
                    .px_2()
                    .py_1()
                    .rounded(cx.theme().radius)
                    .when(on, |this| this.bg(cx.theme().sidebar_accent))
                    .when(!on, |this| this.hover(|style| style.bg(rgba(0xFFFFFF0F))))
                    .when(focused, |this| this.focus_ring_style(window, cx))
                    .child(name)
                    .child(muted(license, cx))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.selected = ix;
                        cx.notify();
                    }))
            });
        let sidebar = v_flex()
            .w(px(190.))
            .h_full()
            .p_2()
            .gap_1()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().border)
            .children(list.collect::<Vec<_>>());
        let head = h_flex()
            .justify_between()
            .child(div().text_base().font_semibold().child(name))
            .child(
                h_flex()
                    .gap_1()
                    .child(muted(tr("lc_copy"), cx))
                    // Icon đổi thành dấu tích trong 2 giây sau khi chép.
                    .child(
                        Clipboard::new("copy-license")
                            .tooltip(tr("lc_copy"))
                            .value(text),
                    ),
            );
        let body = div()
            // Id theo mục đang xem, để đổi mục thì cuộn về đầu.
            .id(("license-text", self.selected))
            .flex_1()
            .min_h_0()
            .p_3()
            .rounded(cx.theme().radius)
            .border_1()
            .border_color(cx.theme().input)
            .bg(cx.theme().input_background())
            .overflow_y_scroll()
            .font_family(cx.theme().mono_font_family.clone())
            .child(SelectableText::new("license", text));
        let detail = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .p_4()
            .gap_3()
            .child(head)
            .child(body);
        frame(
            "lc_title",
            h_flex().size_full().child(sidebar).child(detail),
            cx,
        )
    }
}
