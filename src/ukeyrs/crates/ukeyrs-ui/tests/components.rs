//! Kiểm tra component gallery: trạng thái, focus, dialog và đổi locale trực tiếp.
//! ギャラリーの状態・フォーカス・ダイアログ・即時ロケール切替を検証する。

extern crate gpui_kit as gpui;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::{Mutex, MutexGuard};

use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{
    AppContext as _, Context, ElementId, InteractiveElement as _, IntoElement, ParentElement as _,
    Render, Role, SharedString, Styled as _, TestAppContext, Window, div, px, size,
};
use ukeyrs_ui::components::UiToggleGroup;
use ukeyrs_ui::gallery::GalleryView;
use ukeyrs_ui::i18n::{self, Locale};

static SERIAL: Mutex<()> = Mutex::new(());

fn serial_guard() -> MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|error| error.into_inner())
}

struct ToggleHarness {
    events: Rc<RefCell<Vec<String>>>,
}

impl Render for ToggleHarness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let first = self.events.clone();
        let second = self.events.clone();
        div()
            .tab_group()
            .size_full()
            .flex()
            .gap(px(8.))
            .child(
                UiToggleGroup::new(
                    "toggle-a",
                    vec![SharedString::from("A0"), SharedString::from("A1")],
                )
                .selected(0)
                .on_change(move |ix, _, _| {
                    first.borrow_mut().push(format!("a:{ix}"));
                }),
            )
            .child(
                UiToggleGroup::new(
                    "toggle-b",
                    vec![SharedString::from("B0"), SharedString::from("B1")],
                )
                .selected(0)
                .on_change(move |ix, _, _| {
                    second.borrow_mut().push(format!("b:{ix}"));
                }),
            )
    }
}

#[gpui_kit::test]
fn gallery_renders_components_and_rebinds_locale_live(cx: &mut TestAppContext) {
    let _serial = serial_guard();
    cx.update(|cx| {
        ukeyrs_ui::init(cx);
        use gpui_kit::component::{ActiveTheme as _, Colorize as _};
        assert_eq!(cx.theme().background.to_hex().to_uppercase(), "#1E1E20");
    });
    let (_, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| GalleryView::new(window, cx));
        gpui_kit::base::Root::new(view, window, cx)
    });
    cx.simulate_resize(size(px(1600.), px(3000.)));
    cx.update(|window, cx| window.render_frame(cx));

    let primary = cx.update(|window, _| window.find("gallery-btn-primary"));
    assert_eq!(primary.label(), Some("Cài đặt…"));
    assert!(primary.visible());
    let disabled = cx.update(|window, _| window.find("gallery-btn-disabled"));
    assert_eq!(disabled.disabled(), Some(true));
    assert_eq!(disabled.role(), Some(Role::Button));
    let switch = cx.update(|window, _| window.find("gallery-switch"));
    assert_eq!(switch.checked(), Some(true));
    assert_eq!(switch.role(), Some(Role::Switch));
    let checkbox = cx.update(|window, _| window.find("gallery-checkbox"));
    assert_eq!(checkbox.checked(), Some(true));
    let icon_button = cx.update(|window, _| window.find("gallery-btn-icon"));
    assert_eq!(
        (
            icon_button.bounds().size.width,
            icon_button.bounds().size.height
        ),
        (px(26.), px(26.))
    );
    let disabled_switch = cx.update(|window, _| window.find("gallery-switch-disabled"));
    assert_eq!(disabled_switch.disabled(), Some(true));
    let input = cx.update(|window, _| window.find("gallery-input"));
    assert_eq!(input.role(), Some(Role::TextInput));
    let icons = cx.update(|window, _| window.elements().len());
    assert!(
        icons > 100,
        "gallery phải render đủ component và 41 icon: {icons}"
    );

    cx.update(|_, cx| i18n::set_locale(cx, Locale::En));
    cx.update(|window, cx| window.render_frame(cx));
    let primary_en = cx.update(|window, _| window.find("gallery-btn-primary"));
    assert_eq!(primary_en.label(), Some("Settings…"));
    let input_en = cx.update(|window, _| window.find("gallery-input"));
    assert_eq!(
        input_en.placeholder(),
        Some(i18n::translate_for(Locale::En, "settings.macros.find_placeholder").as_str())
    );

    cx.update(|_, cx| i18n::set_locale(cx, Locale::Vi));
    cx.update(|window, cx| window.render_frame(cx));
    let primary_vi = cx.update(|window, _| window.find("gallery-btn-primary"));
    assert_eq!(primary_vi.label(), Some("Cài đặt…"));
}

#[gpui_kit::test]
fn gallery_controls_toggle_and_disabled_controls_do_not_change(cx: &mut TestAppContext) {
    let _serial = serial_guard();
    cx.update(ukeyrs_ui::init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| GalleryView::new(window, cx));
        gpui_kit::base::Root::new(view, window, cx)
    });
    cx.simulate_resize(size(px(1600.), px(3000.)));
    cx.update(|window, cx| window.render_frame(cx));

    cx.update(|window, cx| window.click("gallery-switch", cx));
    let switch = cx.update(|window, _| window.find("gallery-switch"));
    assert_eq!(switch.checked(), Some(false));
    cx.update(|window, cx| window.click("gallery-checkbox", cx));
    let checkbox = cx.update(|window, _| window.find("gallery-checkbox"));
    assert_eq!(checkbox.checked(), Some(false));

    cx.update(|window, cx| window.click("gallery-btn-primary", cx));
    cx.update(|window, cx| window.click("gallery-btn-primary", cx));
    let texts = cx.update(|window, _| {
        gpui_kit::base::test_support::texts(window)
            .into_iter()
            .map(|text| text.text().to_string())
            .collect::<Vec<_>>()
    });
    assert!(
        texts.iter().any(|text| text.contains("Clicks: 2")),
        "{texts:?}"
    );

    cx.update(|window, cx| window.click("gallery-btn-disabled", cx));
    cx.update(|window, cx| window.click("gallery-switch-disabled", cx));
    let disabled_switch = cx.update(|window, _| window.find("gallery-switch-disabled"));
    assert_eq!(disabled_switch.checked(), Some(true));
    assert_eq!(disabled_switch.disabled(), Some(true));
}

#[gpui_kit::test]
fn gallery_focus_and_alert_dialog_have_safe_cancel_behavior(cx: &mut TestAppContext) {
    let _serial = serial_guard();
    cx.update(ukeyrs_ui::init);
    let (_, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| GalleryView::new(window, cx));
        gpui_kit::base::Root::new(view, window, cx)
    });
    cx.simulate_resize(size(px(1600.), px(3000.)));
    cx.update(|window, cx| window.render_frame(cx));

    let (reached, seen) = cx.update(|window, cx| {
        let mut seen = Vec::new();
        for _ in 0..120 {
            window.focus_next(cx);
            window.render_frame(cx);
            if let Some(focused) = window
                .elements()
                .into_iter()
                .find(|element| element.focused() == Some(true))
            {
                let path = format!("{:?}", focused.path().last());
                if path.contains("gallery-open-dialog") {
                    return (true, seen);
                }
                if !seen.contains(&path) {
                    seen.push(path);
                }
            }
        }
        (false, seen)
    });
    assert!(
        reached,
        "nút mở dialog phải nhận focus bằng bàn phím; seen={seen:?}"
    );
    cx.update(|window, cx| window.press("enter", cx));

    let title = i18n::translate("dialogs.restore_defaults.title");
    let cancel = i18n::translate("common.cancel");
    assert!(
        cx.update(|window, _| window.try_find_by_label(&title).is_some()),
        "AlertDialog phải mở sau click; observed paths: {}",
        cx.update(|window, _| gpui_kit::base::test_support::registered_paths(window))
    );
    let cancel_focused = cx.update(|window, _| {
        window
            .try_find_by_label(&cancel)
            .and_then(|element| element.focused())
    });
    assert_eq!(
        cancel_focused,
        Some(true),
        "nút Hủy phải được focus mặc định (an toàn) khi AlertDialog mở"
    );
    let confirm = i18n::translate("common.restore_defaults");
    cx.update(|window, cx| {
        window.press("tab", cx);
    });
    let confirm_focused = cx.update(|window, _| {
        window
            .find_all_by_label(&confirm)
            .into_iter()
            .find(|element| {
                element
                    .path()
                    .iter()
                    .any(|id| format!("{id:?}") == "Name(\"ok\")")
            })
            .map(|element| element.focused() == Some(true))
    });
    assert_eq!(
        confirm_focused,
        Some(true),
        "Tab phải chuyển từ Hủy sang nút xác nhận"
    );

    cx.update(|window, cx| {
        window.press("escape", cx);
    });
    assert!(
        cx.update(|window, _| window.try_find_by_label(&title).is_none()),
        "Escape phải đóng AlertDialog"
    );

    cx.update(|window, cx| window.click("gallery-popover-trigger", cx));
    let expanded = cx.update(|window, _| window.try_find("gallery-popover-content").is_some());
    assert!(expanded, "Popover phải mở sau click trigger");
    cx.update(|window, cx| window.press("escape", cx));
    let closed = cx.update(|window, _| window.try_find("gallery-popover-content").is_none());
    assert!(closed, "Escape phải đóng Popover");
}

#[gpui_kit::test]
fn toggle_groups_with_distinct_ids_keep_independent_state(cx: &mut TestAppContext) {
    let _serial = serial_guard();
    cx.update(ukeyrs_ui::init);
    let events = Rc::new(RefCell::new(Vec::new()));
    let (_, cx) = cx.add_window_view({
        let events = events.clone();
        move |_, _| ToggleHarness { events }
    });
    cx.simulate_resize(size(px(400.), px(120.)));
    cx.update(|window, cx| window.render_frame(cx));

    let a1 = ElementId::from((ElementId::from("toggle-a"), SharedString::from("toggle-1")));
    let b1 = ElementId::from((ElementId::from("toggle-b"), SharedString::from("toggle-1")));
    cx.update(|window, cx| window.click(a1, cx));
    cx.update(|window, cx| window.click(b1, cx));
    assert_eq!(events.borrow().as_slice(), ["a:1", "b:1"]);
}
