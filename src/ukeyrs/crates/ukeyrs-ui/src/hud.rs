//! HUD V/E. Cửa sổ PopUp không nhận focus, nền mờ do hệ điều hành làm. Linux không dùng HUD này, framework tự vẽ.
use crate::{parts::muted, prefs, tr, trv};
use gpui_kit::{
    component::{ActiveTheme, StyledExt as _, v_flex},
    *,
};
use std::time::Duration;

/// Giữ 1 giây rồi đóng. Đổi liên tiếp thì thay nội dung và tính lại 1 giây.
const HOLD: Duration = Duration::from_secs(1);

#[derive(Default)]
struct Current(Option<(AnyWindowHandle, WeakEntity<Hud>)>);
impl Global for Current {}

/// HUD hiển thị chế độ V/E hiện tại trong thời gian ngắn.
/// 現在の V/E モードを短時間表示する HUD。
pub struct Hud {
    pinned: bool,
    _timer: Option<Task<()>>,
}
impl Hud {
    fn restart(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.pinned {
            return;
        }
        self._timer = Some(cx.spawn_in(window, async move |_, cx| {
            cx.background_executor().timer(HOLD).await;
            let _ = cx.update(|window, _| window.remove_window());
        }));
    }
}
impl Render for Hud {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let prefs = prefs::get(cx);
        let (letter, name, sub) = if prefs.vietnamese {
            (
                "V",
                "mode_v",
                trv("hud_v_sub", &[("method", &prefs::method_name(prefs))]),
            )
        } else {
            ("E", "mode_e", tr("hud_e_sub"))
        };
        v_flex()
            .id("hud")
            .size_full()
            .items_center()
            .justify_center()
            .gap_2()
            .rounded(px(20.))
            .bg(rgba(0x242426CC))
            .border_1()
            .border_color(rgba(0xFFFFFF1F))
            .text_color(cx.theme().foreground)
            .on_click(|_, window, _| window.remove_window())
            .child(
                div()
                    .w(px(64.))
                    .h(px(48.))
                    .rounded(px(9.))
                    .border(px(3.))
                    .border_color(white())
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_size(px(26.))
                    .font_bold()
                    .child(letter),
            )
            .child(div().text_size(px(15.)).font_semibold().child(tr(name)))
            .child(muted(sub, cx))
    }
}

/// `pinned` giữ HUD mở, chỉ dùng khi chụp màn.
pub fn show(pinned: bool, cx: &mut App) {
    // HUD đang mở thì dùng lại: đổi nội dung và tính lại 1 giây.
    if let Some((window, hud)) = cx.default_global::<Current>().0.clone()
        && window
            .update(cx, |_, window, cx| {
                hud.update(cx, |hud, cx| {
                    hud.restart(window, cx);
                    cx.notify();
                })
            })
            .is_ok_and(|updated| updated.is_ok())
    {
        return;
    }
    let options = WindowOptions {
        // Màn hình đang chứa con trỏ chữ. Truyền display_id của màn hình đó khi nối thật.
        window_bounds: Some(WindowBounds::centered(None, size(px(168.), px(168.)), cx)),
        titlebar: None,
        focus: false,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        window_background: WindowBackgroundAppearance::Blurred,
        ..Default::default()
    };
    gpui_kit::open_window(options, cx, move |window, cx| {
        let hud = cx.new(|cx| {
            let mut hud = Hud {
                pinned,
                _timer: None,
            };
            hud.restart(window, cx);
            hud
        });
        cx.set_global(Current(Some((window.window_handle(), hud.downgrade()))));
        hud
    })
    .detach_and_log_err(cx);
}
