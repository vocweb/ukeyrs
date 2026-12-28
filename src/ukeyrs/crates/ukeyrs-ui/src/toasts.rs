//! Mọi toast của app. Không tạo toast ở nơi khác.
use crate::{parts::small_button, tr, trn, trv};
use gpui_kit::{
    component::{WindowExt as _, notification::Notification},
    *,
};
use std::rc::Rc;

/// Mã nhận dạng để toast cùng loại thay thế nhau, không chồng lên nhau.
struct Id;

pub enum Toast<'a> {
    Copied,
    Imported { count: usize, skipped: usize },
    Exported(usize),
    HotkeySaved(&'a str),
    MethodSaved,
    CopyFailed,
}
pub fn show(toast: Toast, window: &mut Window, cx: &mut App) {
    let note = match toast {
        Toast::Copied => Notification::success(tr("ts_copied")).id1::<Id>("copied"),
        Toast::Imported { count, skipped: 0 } => {
            Notification::success(trn("ts_imported", count, &[])).id1::<Id>("imported")
        }
        Toast::Imported { count, skipped } => Notification::success(trn("ts_imported_b", skipped, &[]))
            .title(trn("ts_imported", count, &[]))
            .id1::<Id>("imported"),
        Toast::Exported(count) => Notification::success(trn("ts_exported", count, &[])).id1::<Id>("exported"),
        Toast::HotkeySaved(keys) => Notification::success(trv("ts_hotkey", &[("keys", keys)])).id1::<Id>("hotkey"),
        Toast::MethodSaved => Notification::success(tr("ts_method")).id1::<Id>("method"),
        // Toast lỗi không tự ẩn và nằm riêng ở góc dưới phải để không bị toast khác che.
        Toast::CopyFailed => Notification::error(tr("ts_err_b"))
            .title(tr("ts_err"))
            .autohide(false)
            .placement(Anchor::BottomRight)
            .id1::<Id>("copy-failed"),
    };
    window.push_notification(note, cx);
}
/// Toast sau khi khôi phục một trang, có nút Hoàn tác.
pub fn restored(page: &str, undo: impl Fn(&mut Window, &mut App) + 'static, window: &mut Window, cx: &mut App) {
    let undo = Rc::new(undo);
    let note = Notification::info(trv("ts_restored", &[("page", &tr(page))]))
        .id1::<Id>("restored")
        .action(move |_, _, cx| {
            let undo = undo.clone();
            small_button("undo", "ts_undo").on_click(cx.listener(move |this, _, window, cx| {
                undo(window, cx);
                this.dismiss(window, cx);
            }))
        })
        // action() tự tắt autohide, nên phải bật lại để toast vẫn ẩn sau 5 giây.
        .autohide(true);
    window.push_notification(note, cx);
}

pub fn show_named(name: &str, window: &mut Window, cx: &mut App) {
    match name {
        "toast-copied" => show(Toast::Copied, window, cx),
        "toast-imported" => show(Toast::Imported { count: 12, skipped: 2 }, window, cx),
        "toast-exported" => show(Toast::Exported(4), window, cx),
        "toast-hotkey" => {
            let keys = crate::prefs::hotkey_text(crate::prefs::get(cx));
            show(Toast::HotkeySaved(&keys), window, cx)
        }
        "toast-method" => show(Toast::MethodSaved, window, cx),
        "toast-error" => show(Toast::CopyFailed, window, cx),
        _ => restored("p_typing", |_, _| {}, window, cx),
    }
}
