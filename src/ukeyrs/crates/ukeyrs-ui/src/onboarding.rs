//! Hướng dẫn bắt đầu, 4 bước.
use crate::{
    parts::*,
    prefs::System,
    router::{self, Goto, Kind},
    tr,
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme, Icon, Sizable, StyledExt as _,
        button::{Button, ButtonVariants},
        group_box::{GroupBox, GroupBoxVariants},
        h_flex,
        live_region::LiveRegion,
        spinner::Spinner,
        stepper::{Stepper, StepperItem},
        v_flex,
    },
    *,
};

const STEPS: [&str; 4] = ["ob_step0", "ob_step1", "ob_step2", "ob_step3"];

/// Bước trong tên như `onboarding2`, tính từ 0.
fn step_of(screen: &str) -> Option<usize> {
    let digit = screen
        .strip_prefix("onboarding")?
        .chars()
        .next()?
        .to_digit(10)?;
    Some((digit as usize).saturating_sub(1))
}

/// Cửa sổ hướng dẫn bắt đầu sử dụng lần đầu.
/// 初回利用の案内ウィンドウ。
pub struct Onboarding {
    step: usize,
}
impl Onboarding {
    /// Tạo hướng dẫn ở bước tương ứng tên màn hình mở đầu.
    /// 初期画面名に対応するステップで案内を生成する。
    pub fn new(screen: &str, _: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe_global::<Goto>(|this, cx| {
            if let Some(step) = step_of(&cx.global::<Goto>().0) {
                this.go(step, cx);
            }
        })
        .detach();
        cx.observe_global::<System>(|_, cx| cx.notify()).detach();
        Self {
            step: step_of(screen).unwrap_or(0),
        }
    }
    fn go(&mut self, step: usize, cx: &mut Context<Self>) {
        self.step = step;
        cx.notify();
    }
    fn heading(key: &str) -> Div {
        div().text_xl().font_bold().child(tr(key))
    }
    fn welcome(&self, cx: &App) -> Div {
        let point = |icon, key: &str| {
            h_flex()
                .gap_3()
                .child(icon_tile(icon, Tone::Success, cx))
                .child(tr(key))
        };
        v_flex()
            .gap_4()
            .child(Self::heading("ob0_h"))
            .child(tr("ob0_p"))
            .child(point(IconName::Lock, "ob0_a"))
            .child(point(IconName::WifiOff, "ob0_b"))
            .child(point(IconName::Keyboard, "ob0_c"))
    }
    fn add_source(&self, cx: &App) -> Div {
        let added = cx.global::<System>().source_added;
        let mark = if added {
            Icon::new(IconName::CircleCheck)
                .small()
                .text_color(cx.theme().green)
                .into_any_element()
        } else {
            Spinner::new().small().into_any_element()
        };
        let text = LiveRegion::new(
            "source-added-status",
            tr(if added { "ob1_ok" } else { "ob1_wait" }),
        );
        let text = if added {
            text.text_color(cx.theme().green)
        } else {
            text.text_sm().text_color(cx.theme().muted_foreground)
        };
        let state = h_flex().gap_2().child(mark).child(text);
        let open = small_button("keyboard", "g_open_kb")
            .icon(IconName::ExternalLink)
            .on_click(|_, _, cx| crate::bridge::open_keyboard_settings(cx));
        v_flex()
            .gap_4()
            .child(Self::heading("ob1_h"))
            .child(numbered(&["ob1_1", "ob1_2", "ob1_3", "ob1_4"], cx))
            .child(h_flex().gap_3().child(open).child(state))
    }
    fn switching(&self, cx: &App) -> Div {
        let card = |icon, tone, name: &str, keys: Div, desc: &str| {
            GroupBox::new().fill().child(
                h_flex()
                    .items_start()
                    .gap_3()
                    .child(icon_tile(icon, tone, cx))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_2()
                            .child(div().font_semibold().child(tr(name)))
                            .child(keys)
                            .child(muted(tr(desc), cx)),
                    ),
            )
        };
        v_flex()
            .gap_4()
            .child(Self::heading("ob2_h"))
            .child(card(
                IconName::Languages,
                Tone::Neutral,
                "ob2_src",
                keys(&source_keys()),
                "ob2_src_d",
            ))
            .child(card(
                IconName::Keyboard,
                Tone::Accent,
                "ob2_ve",
                hotkey(cx),
                "ob2_ve_d",
            ))
    }
    fn security(&self, cx: &App) -> Div {
        v_flex()
            .gap_4()
            .child(Self::heading("ob3_h"))
            .child(tr("ob3_p"))
            .child(notice(
                "terminal",
                true,
                Some(tr("pv_term_t")),
                tr("pv_term_b"),
                cx,
            ))
            .child(muted(tr("ob3_undo"), cx))
    }
}
impl Render for Onboarding {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let step = self.step;
        let last = step == STEPS.len() - 1;
        let content = match step {
            0 => self.welcome(cx),
            1 => self.add_source(cx),
            2 => self.switching(cx),
            _ => self.security(cx),
        };
        let stepper = Stepper::new("steps")
            .vertical()
            .small()
            .selected_index(step)
            .items(STEPS.iter().enumerate().map(|(ix, key)| {
                let item = StepperItem::new().pb_6().child(tr(key));
                if ix < step {
                    item.icon(IconName::Check)
                } else {
                    item
                }
            }))
            .on_click(cx.listener(|this, ix, _, cx| this.go(*ix, cx)));
        let rail = v_flex()
            .w(px(210.))
            .h_full()
            .p_4()
            .gap_5()
            .bg(cx.theme().sidebar)
            .border_r_1()
            .border_color(cx.theme().border)
            .child(
                h_flex()
                    .gap_2()
                    .child(app_icon(32.))
                    .child(div().text_base().font_semibold().child(tr("app"))),
            )
            .child(stepper);
        let back = (step > 0).then(|| {
            small_button("back", "ob_back")
                .on_click(cx.listener(move |this, _, _, cx| this.go(step - 1, cx)))
        });
        let next = Button::new("next")
            .primary()
            .small()
            .label(tr(if last { "ob_finish" } else { "ob_next" }))
            .on_click(cx.listener(move |this, _, window, cx| {
                if last {
                    // Đánh dấu đã xem hướng dẫn, đóng cửa sổ này và mở Bảng điều khiển.
                    if crate::bridge::complete_onboarding(cx).is_ok() {
                        router::replace(Kind::ControlPanel, window, cx);
                    }
                } else {
                    this.go(step + 1, cx);
                }
            }));
        let footer = h_flex()
            .px_6()
            .py_3()
            .justify_between()
            .border_t_1()
            .border_color(cx.theme().border)
            .child(muted(
                format!("{} {}/{}", tr("ob_step_of"), step + 1, STEPS.len()),
                cx,
            ))
            .child(h_flex().gap_2().children(back).child(next));
        let main = v_flex()
            .flex_1()
            .min_w_0()
            .h_full()
            .child(div().flex_1().p_6().child(content))
            .child(footer);
        frame(
            "ob_title",
            h_flex().size_full().items_start().child(rail).child(main),
            cx,
        )
    }
}
