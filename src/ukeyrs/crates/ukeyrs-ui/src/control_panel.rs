//! Bảng điều khiển, màn hình chính của app.
use crate::{
    parts::*,
    prefs::{self, CHARSETS, CHARSETS_BASIC, METHODS, METHODS_BASIC, Prefs, System, TONES},
    router::{self, Kind},
    tr,
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme, Icon, IndexPath, Sizable, StyledExt as _,
        button::{Button, ButtonVariants},
        group_box::{GroupBox, GroupBoxVariants},
        h_flex,
        live_region::LiveRegion,
        select::{Select, SelectEvent, SelectState},
        switch::Switch,
        v_flex,
    },
    *,
};

/// Bảng điều khiển chính, nơi đổi nhanh chế độ, kiểu gõ và bảng mã.
/// メインの操作パネル。モード・入力方式・文字コードをすばやく切り替える。
pub struct ControlPanel {
    method: Entity<Grouped>,
    charset: Entity<Grouped>,
    tone: Entity<Plain>,
}
impl ControlPanel {
    /// Tạo bảng điều khiển và đồng bộ với cấu hình RAM hiện tại.
    /// 操作パネルを生成し、現在の RAM 設定と同期する。
    pub fn new(_: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let extended = prefs::extended(cx);
        let method = cx.new(|cx| {
            SelectState::new(
                grouped_items(&METHODS, METHODS_BASIC, extended),
                None,
                window,
                cx,
            )
        });
        let charset = cx.new(|cx| {
            SelectState::new(
                grouped_items(&CHARSETS, CHARSETS_BASIC, extended),
                None,
                window,
                cx,
            )
        });
        let tone = cx.new(|cx| SelectState::new(Vec::<SharedString>::new(), None, window, cx));
        cx.subscribe(&method, |_, _, event, cx| {
            let SelectEvent::Confirm(Some(value)) = event else {
                return;
            };
            let Some(ix) = position(&METHODS, value) else {
                return;
            };
            prefs::update(cx, |p| p.method = ix);
        })
        .detach();
        cx.subscribe(&charset, |_, _, event, cx| {
            let SelectEvent::Confirm(Some(value)) = event else {
                return;
            };
            let Some(ix) = position(&CHARSETS, value) else {
                return;
            };
            prefs::update(cx, |p| p.charset = ix);
        })
        .detach();
        cx.subscribe(&tone, |_, _, event, cx| {
            let SelectEvent::Confirm(Some(value)) = event else {
                return;
            };
            let Some(ix) = position(&TONES, value) else {
                return;
            };
            prefs::update(cx, |p| p.tone = ix);
        })
        .detach();
        // Cài đặt đổi giá trị thì bảng này đổi theo ngay.
        cx.observe_global_in::<Prefs>(window, |this, window, cx| this.sync(window, cx))
            .detach();
        // Trạng thái nguồn nhập đổi thì chiều cao cửa sổ đổi theo.
        cx.observe_global_in::<System>(window, |_, window, cx| {
            window.resize(router::control_panel_size(cx));
            cx.notify();
        })
        .detach();
        let mut this = Self {
            method,
            charset,
            tone,
        };
        this.sync(window, cx);
        this
    }
    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let prefs = prefs::get(cx).clone();
        let extended = prefs::extended(cx);
        self.method.update(cx, |s, cx| {
            s.set_items(grouped_items(&METHODS, METHODS_BASIC, extended), window, cx);
            s.set_selected_index(Some(grouped_index(prefs.method, METHODS_BASIC)), window, cx);
        });
        self.charset.update(cx, |s, cx| {
            s.set_items(
                grouped_items(&CHARSETS, CHARSETS_BASIC, extended),
                window,
                cx,
            );
            s.set_selected_index(
                Some(grouped_index(prefs.charset, CHARSETS_BASIC)),
                window,
                cx,
            );
        });
        self.tone.update(cx, |s, cx| {
            s.set_items(TONES.map(tr).to_vec(), window, cx);
            s.set_selected_index(Some(IndexPath::new(prefs.tone)), window, cx);
        });
        cx.notify();
    }
}
impl Render for ControlPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let active = cx.global::<System>().source_active;
        let extended = prefs::extended(cx);
        let prefs = prefs::get(cx).clone();
        let row = |key: &str, field: AnyElement| {
            h_flex()
                .justify_between()
                .gap_3()
                .child(tr(key))
                .child(field)
        };
        let field = |select: AnyElement| div().w(px(190.)).child(select).into_any_element();
        let status = tr(if active { "mp_on" } else { "mp_off" });
        let header = h_flex().gap_3().child(app_icon(44.)).child(
            v_flex()
                .gap_1()
                .child(div().text_base().font_semibold().child(tr("app")))
                .child(
                    h_flex().gap_2().child(status_dot(active, cx)).child(
                        LiveRegion::new("source-status", status)
                            .text_sm()
                            .text_color(cx.theme().muted_foreground),
                    ),
                ),
        );
        let warning = (!active).then(|| {
            notice_with(
                notice("source-off", true, None, tr("mp_off_b"), cx),
                small_button("guide", "mp_guide")
                    .on_click(|_, _, cx| router::open_at(Kind::Onboarding, "onboarding2", cx)),
            )
        });
        let mode = v_flex()
            .gap_2()
            .child(
                h_flex()
                    .justify_between()
                    .child(muted(tr("g_mode"), cx))
                    .child(
                        h_flex()
                            .gap_2()
                            .child(muted(tr("mp_hotkey"), cx))
                            .child(hotkey(cx)),
                    ),
            )
            .child(choice_bar(
                "mode",
                [tr("im_v"), tr("im_e")],
                if prefs.vietnamese { 0 } else { 1 },
                true,
                active,
                |ix, _, cx| {
                    let vietnamese = *ix == 0;
                    prefs::update(cx, |p| p.vietnamese = vietnamese);
                },
            ));
        let options = GroupBox::new()
            .fill()
            .child(row(
                "t_method",
                field(
                    Select::new(&self.method)
                        .small()
                        .accessibility_label(tr("t_method"))
                        .into_any_element(),
                ),
            ))
            .children(extended.then(|| {
                row(
                    "p_charset",
                    field(
                        Select::new(&self.charset)
                            .small()
                            .accessibility_label(tr("p_charset"))
                            .into_any_element(),
                    ),
                )
            }))
            .child(row(
                "t_tone_pos",
                field(
                    Select::new(&self.tone)
                        .small()
                        .accessibility_label(tr("t_tone_pos"))
                        .into_any_element(),
                ),
            ))
            .child(row(
                "mp_flex",
                Switch::new("flex")
                    .checked(prefs.flex)
                    .accessibility_label(tr("mp_flex"))
                    .on_click(|on, _, cx| {
                        let on = *on;
                        prefs::update(cx, |p| p.flex = on);
                    })
                    .into_any_element(),
            ));
        let language = choice_bar(
            "lang",
            ["VI".into(), "EN".into()],
            if &*rust_i18n::locale() == "vi" { 0 } else { 1 },
            false,
            true,
            |ix, _, cx| crate::settings::set_language(if *ix == 0 { "vi" } else { "en" }, cx),
        );
        let footer = h_flex()
            .justify_between()
            .child(
                h_flex()
                    .gap_2()
                    .child(Icon::new(IconName::Languages).text_color(cx.theme().muted_foreground))
                    .child(language),
            )
            .child(
                h_flex()
                    .gap_2()
                    .children(extended.then(|| {
                        small_button("convert", "mp_conv")
                            .icon(IconName::ArrowLeftRight)
                            .on_click(|_, _, cx| router::open(Kind::Converter, cx))
                    }))
                    .child(
                        Button::new("settings")
                            .primary()
                            .small()
                            .label(tr("mp_settings"))
                            .on_click(|_, _, cx| router::open(Kind::Settings, cx)),
                    ),
            );
        let body = v_flex()
            .p_5()
            .gap_4()
            .child(header)
            .children(warning)
            .child(mode)
            .child(options)
            .child(footer);
        frame("mp_title", body, cx)
    }
}
