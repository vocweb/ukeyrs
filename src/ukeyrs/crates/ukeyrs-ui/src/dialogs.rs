//! Mọi hộp thoại của app. Không tạo hộp thoại ở nơi khác.
use crate::{router::Kind, settings, tr, trn, trv};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme, Icon, WindowExt as _,
        button::{Button, ButtonVariant, ButtonVariants},
        dialog::DialogFooter,
    },
    *,
};
use std::rc::Rc;

type Action = Rc<dyn Fn(&mut Window, &mut App)>;
fn action(run: impl Fn(&mut Window, &mut App) + 'static) -> Action {
    Rc::new(run)
}
fn nothing() -> Action {
    Rc::new(|_, _| {})
}

#[derive(Clone, Copy)]
enum Icons {
    Warning,
    Info,
    Delete,
}
/// Một nút của hộp thoại: khóa chuỗi, kiểu nút, việc cần làm. Nhấn nút nào cũng đóng hộp thoại.
type Choice = (&'static str, ButtonVariant, Action);

/// Khung chung: rộng 360px, icon bên trái, nút ở góc phải dưới. Ba nút thì rộng 420px.
/// `buttons` theo thứ tự nút chính trước. Windows xếp đúng thứ tự này, macOS và Linux xếp ngược lại.
fn show(
    icon: Icons,
    title: SharedString,
    body: SharedString,
    buttons: Vec<Choice>,
    danger: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let width = if buttons.len() > 2 { 420. } else { 360. };
    let safe = cx.focus_handle();
    let first = safe.clone();
    let main = buttons[0].2.clone();
    window.open_alert_dialog(cx, move |dialog, _, cx| {
        let (icon, color) = match icon {
            Icons::Warning => (IconName::TriangleAlert, cx.theme().yellow),
            Icons::Info => (IconName::Info, cx.theme().link),
            Icons::Delete => (IconName::Trash, cx.theme().red),
        };
        let last = buttons.len() - 1;
        let mut row = buttons
            .iter()
            .enumerate()
            .map(|(ix, (key, variant, run))| {
                let run = run.clone();
                let button = Button::new(*key)
                    .label(tr(key))
                    .with_variant(*variant)
                    .on_click(move |_, window, cx| {
                        window.close_dialog(cx);
                        run(window, cx);
                    });
                let button = if ix == 0 { button } else { button.outline() };
                if ix == last {
                    button.track_focus(&safe)
                } else {
                    button
                }
            })
            .collect::<Vec<_>>();
        if !cfg!(target_os = "windows") {
            row.reverse();
        }
        let main = main.clone();
        dialog
            .width(px(width))
            .icon(Icon::new(icon).text_color(color))
            .title(title.clone())
            .description(body.clone())
            .footer(DialogFooter::new().children(row))
            .on_ok(move |_, window, cx| {
                if !danger {
                    main(window, cx);
                }
                !danger
            })
    });
    // Enter mặc định chạy nút chính. Với thao tác xóa, đặt focus vào Hủy để Enter không xóa nhầm.
    if danger {
        window.defer(cx, move |window, cx| first.focus(window, cx));
    }
}

/// Hàm thử lại do hộp thoại gọi; trả về true khi thao tác thành công.
/// ダイアログが呼ぶ再試行処理。成功時に true を返す。
pub type Retry = Rc<dyn Fn(&mut Window, &mut App) -> bool>;

/// Hộp xung đột phím tắt, cho phép chọn lại phím khác.
/// ショートカット競合ダイアログ。別のキーを選び直せる。
pub fn conflict(
    retry: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let buttons = vec![
        ("d_choose", ButtonVariant::Primary, action(retry)),
        ("cancel", ButtonVariant::Default, nothing()),
    ];
    show(
        Icons::Warning,
        tr("d_conflict_h"),
        tr("d_conflict_b"),
        buttons,
        false,
        window,
        cx,
    );
}
/// Hộp xác nhận xóa một dòng gõ tắt.
/// 省略入力行の削除確認ダイアログ。
pub fn delete_macro(
    abbr: &str,
    remove: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let buttons = vec![
        ("d_delete", ButtonVariant::Danger, action(remove)),
        ("cancel", ButtonVariant::Default, nothing()),
    ];
    show(
        Icons::Delete,
        trv("d_del_h", &[("abbr", abbr)]),
        tr("d_del_b"),
        buttons,
        true,
        window,
        cx,
    );
}
/// Tệp gõ tắt sai định dạng. Không dòng nào được nhập.
pub fn import_failed(
    file: &str,
    line: usize,
    retry: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let buttons = vec![
        ("d_imp_ok", ButtonVariant::Primary, action(retry)),
        ("cancel", ButtonVariant::Default, nothing()),
    ];
    let body = trv("d_imp_b", &[("file", file), ("line", &line.to_string())]);
    show(
        Icons::Warning,
        tr("d_imp_h"),
        body,
        buttons,
        false,
        window,
        cx,
    );
}
/// Tệp nhập có viết tắt trùng danh sách hiện có.
pub fn import_duplicates(
    abbrs: &[&str],
    keep: impl Fn(&mut Window, &mut App) + 'static,
    replace: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let mut list = abbrs
        .iter()
        .take(3)
        .map(|a| format!("“{a}”"))
        .collect::<Vec<_>>()
        .join(", ");
    if abbrs.len() > 3 {
        list.push('…');
    }
    let buttons = vec![
        ("d_dup_keep", ButtonVariant::Primary, action(keep)),
        ("d_dup_over", ButtonVariant::Default, action(replace)),
        ("cancel", ButtonVariant::Default, nothing()),
    ];
    let title = trn("d_dup_h", abbrs.len(), &[]);
    show(
        Icons::Warning,
        title,
        trv("d_dup_b", &[("list", &list)]),
        buttons,
        false,
        window,
        cx,
    );
}
/// Hộp báo xuất tệp gõ tắt thất bại, cho phép thử lại.
/// 省略入力の書き出し失敗ダイアログ。再試行できる。
pub fn export_failed(
    retry: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let buttons = vec![
        ("d_exp_ok", ButtonVariant::Primary, action(retry)),
        ("cancel", ButtonVariant::Default, nothing()),
    ];
    show(
        Icons::Warning,
        tr("d_exp_h"),
        tr("d_exp_b"),
        buttons,
        false,
        window,
        cx,
    );
}
/// Tệp cấu hình hỏng. Hiện khi mở Cài đặt, một lần cho mỗi tệp lỗi.
pub fn config_damaged(window: &mut Window, cx: &mut App) {
    let buttons = vec![
        ("ok", ButtonVariant::Primary, nothing()),
        (
            "d_cfg_show",
            ButtonVariant::Default,
            action(|_, cx| crate::bridge::reveal_config(cx)),
        ),
    ];
    show(
        Icons::Warning,
        tr("d_cfg_h"),
        tr("d_cfg_b"),
        buttons,
        false,
        window,
        cx,
    );
}
/// Hộp báo không lưu được cấu hình, có nút thử lại.
/// 設定を保存できないことを伝えるダイアログ。再試行できる。
pub fn save_failed(window: &mut Window, cx: &mut App) {
    let retry: Retry = Rc::new(|_, cx| crate::bridge::retry_save(cx).is_ok());
    save_failed_with(retry, window, cx);
}

/// Hộp lỗi lưu với thao tác thử lại riêng; thử lại lỗi thì mở lại hộp.
/// 保存エラーダイアログ。再試行用の処理を受け取り、失敗時は再表示する。
pub fn save_failed_with(retry: Retry, window: &mut Window, cx: &mut App) {
    let again = retry.clone();
    let buttons = vec![
        (
            "retry",
            ButtonVariant::Primary,
            action(move |window, cx| {
                if !retry(window, cx) {
                    save_failed_with(again.clone(), window, cx);
                }
            }),
        ),
        ("close", ButtonVariant::Default, nothing()),
    ];
    show(
        Icons::Warning,
        tr("d_disk_h"),
        tr("d_disk_b"),
        buttons,
        false,
        window,
        cx,
    );
}
/// Nhấn Enter khi phím vừa gán đang dùng cho dấu khác.
pub fn reassign(
    key: &str,
    old_mark: &str,
    new_mark: &str,
    run: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let buttons = vec![
        ("d_reassign", ButtonVariant::Primary, action(run)),
        ("cancel", ButtonVariant::Default, nothing()),
    ];
    let args = [("key", key), ("old", old_mark), ("new", new_mark)];
    show(
        Icons::Info,
        trv("d_custom_h", &args),
        trv("d_custom_b", &args),
        buttons,
        false,
        window,
        cx,
    );
}
/// Đóng cửa sổ kiểu gõ khi còn thay đổi chưa lưu.
pub fn unsaved(
    save: impl Fn(&mut Window, &mut App) + 'static,
    discard: impl Fn(&mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) {
    let buttons = vec![
        ("save", ButtonVariant::Primary, action(save)),
        ("d_uns_no", ButtonVariant::Default, action(discard)),
        ("cancel", ButtonVariant::Default, nothing()),
    ];
    show(
        Icons::Info,
        tr("d_uns_h"),
        tr("d_uns_b"),
        buttons,
        false,
        window,
        cx,
    );
}

/// Cửa sổ sở hữu từng hộp thoại.
pub fn owner(name: &str) -> (Kind, &'static str) {
    match name {
        "reassign" | "unsaved" => (Kind::CustomMethod, "custom"),
        "conflict" => (Kind::Settings, "settings-shortcuts"),
        "config" | "disk" => (Kind::Settings, "settings-general"),
        _ => (Kind::Settings, "settings-macro"),
    }
}
/// Mở hộp thoại với dữ liệu mẫu để chụp màn.
pub fn open_named(name: &str, window: &mut Window, cx: &mut App) {
    match name {
        "conflict" => conflict(|_, _| {}, window, cx),
        "delete" => delete_macro("vn", |_, _| {}, window, cx),
        "import" => import_failed("macros.txt", 14, |_, _| {}, window, cx),
        "duplicates" => import_duplicates(&["vn", "ko"], |_, _| {}, |_, _| {}, window, cx),
        "export" => export_failed(|_, _| {}, window, cx),
        "config" => config_damaged(window, cx),
        "disk" => save_failed(window, cx),
        "reassign" => reassign("s", &tr("cm_acute"), &tr("cm_clear"), |_, _| {}, window, cx),
        "unsaved" => unsaved(|_, _| {}, |_, _| {}, window, cx),
        "macro-add" => settings::open_filled(window, cx),
        "macro-edit" => settings::open_duplicate_error(window, cx),
        _ => {}
    }
}
