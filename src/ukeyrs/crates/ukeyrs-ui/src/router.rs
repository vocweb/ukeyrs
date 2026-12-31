//! Mở cửa sổ. Mỗi loại cửa sổ chỉ có một bản, mở lại thì đưa cửa sổ đang có lên trước.
use crate::{
    control_panel::ControlPanel, converter::Converter, custom_method::CustomMethod, dialogs, hud,
    licenses::Licenses, onboarding::Onboarding, prefs::System, settings::SettingsWindow, toasts,
    tr, uninstall::Uninstall,
};
use gpui_kit::{component::TitleBar, *};
use std::collections::HashMap;

/// Loại cửa sổ mà router có thể mở.
/// ルーターが開けるウィンドウの種類。
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind {
    /// Bảng điều khiển.
    /// 操作パネル。
    ControlPanel,
    /// Cài đặt.
    /// 設定。
    Settings,
    /// Chuyển mã.
    /// 文字コード変換。
    Converter,
    /// Kiểu gõ tự định nghĩa.
    /// カスタム入力方式。
    CustomMethod,
    /// Hướng dẫn bắt đầu.
    /// 初回案内。
    Onboarding,
    /// Thông báo bản quyền.
    /// ライセンス表示。
    Licenses,
    /// Hướng dẫn gỡ cài đặt.
    /// アンインストール案内。
    Uninstall,
}
#[derive(Default)]
struct Opened(HashMap<Kind, AnyWindowHandle>);
impl Global for Opened {}
/// Yêu cầu một cửa sổ đang mở chuyển tới trang khác.
pub struct Goto(pub String);
impl Global for Goto {}
/// Khởi tạo bảng cửa sổ đang mở.
/// 開いているウィンドウの管理表を初期化する。
pub fn init(cx: &mut App) {
    cx.set_global(Opened::default());
}

/// Cập nhật tiêu đề hệ điều hành của mọi cửa sổ đang mở sau khi đổi ngôn ngữ.
/// 言語変更後に開いている全ウィンドウの OS 側タイトルを更新する。
pub fn refresh_window_titles(cx: &mut App) {
    if !cx.has_global::<Opened>() {
        return;
    }
    let handles = cx
        .global::<Opened>()
        .0
        .iter()
        .map(|(&kind, &handle)| (kind, handle))
        .collect::<Vec<_>>();
    cx.defer(move |cx| {
        for (kind, handle) in handles {
            let title = tr(title_key(kind));
            let _ = handle.update(cx, |_, window, _| window.set_window_title(&title));
        }
    });
}

/// Bảng điều khiển cao thêm khi có cảnh báo, thấp đi khi không có dòng Bảng mã.
pub fn control_panel_size(cx: &App) -> Size<Pixels> {
    let base = if crate::prefs::extended(cx) {
        420.
    } else {
        385.
    };
    let warning = if cx.global::<System>().source_active {
        0.
    } else {
        80.
    };
    size(px(460.), px(base + warning))
}
/// Cỡ mở đầu và cỡ tối thiểu. Có cỡ tối thiểu nghĩa là cửa sổ đổi cỡ được.
fn sizes(kind: Kind, cx: &App) -> (Size<Pixels>, Option<Size<Pixels>>) {
    let s = |w, h| size(px(w), px(h));
    match kind {
        Kind::ControlPanel => (control_panel_size(cx), None),
        Kind::Settings => (s(820., 740.), Some(s(680., 480.))),
        Kind::Converter => (s(720., 520.), Some(s(600., 420.))),
        Kind::CustomMethod => (s(600., 600.), None),
        Kind::Onboarding => (s(680., 534.), None),
        Kind::Licenses => (s(680., 460.), Some(s(520., 360.))),
        Kind::Uninstall => (s(560., 370.), None),
    }
}
fn title_key(kind: Kind) -> &'static str {
    match kind {
        Kind::ControlPanel => "mp_title",
        Kind::Settings => "settings_title",
        Kind::Converter => "cv_title",
        Kind::CustomMethod => "cm_title",
        Kind::Onboarding => "ob_title",
        Kind::Licenses => "lc_title",
        Kind::Uninstall => "un_title",
    }
}

/// Mở cửa sổ theo loại, nếu đã mở thì đưa lên trước.
/// 種類に応じてウィンドウを開き、既に開いていれば前面へ出す。
pub fn open(kind: Kind, cx: &mut App) {
    open_at(kind, "", cx);
}
/// `screen` chọn trang hoặc trạng thái mở đầu, để trống thì mở như bình thường.
pub fn open_at(kind: Kind, screen: &str, cx: &mut App) {
    if let Some(handle) = cx.global::<Opened>().0.get(&kind).copied()
        && handle
            .update(cx, |_, window, _| window.activate_window())
            .is_ok()
    {
        if !screen.is_empty() {
            cx.set_global(Goto(screen.to_string()));
        }
        return;
    }
    let screen = screen.to_string();
    let title = tr(title_key(kind));
    macro_rules! show {
        ($view:ident) => {
            show(
                kind,
                title,
                move |window, cx| cx.new(|cx| $view::new(&screen, window, cx)),
                cx,
            )
        };
    }
    match kind {
        Kind::ControlPanel => show!(ControlPanel),
        Kind::Settings => show!(SettingsWindow),
        Kind::Converter => show!(Converter),
        Kind::CustomMethod => show!(CustomMethod),
        Kind::Onboarding => show!(Onboarding),
        Kind::Licenses => show!(Licenses),
        Kind::Uninstall => show!(Uninstall),
    }
}
/// Mở cửa sổ khác rồi mới đóng cửa sổ này. Đóng ngay thì app có thể thoát vì không còn cửa sổ nào.
pub fn replace(kind: Kind, window: &mut Window, cx: &mut App) {
    open(kind, cx);
    window
        .spawn(cx, async move |cx| {
            loop {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(30))
                    .await;
                let closed = cx.update(|window, cx| {
                    let handle = cx.global::<Opened>().0.get(&kind).copied();
                    let ready =
                        handle.is_some_and(|handle| handle.update(cx, |_, _, _| ()).is_ok());
                    if ready {
                        window.remove_window();
                    }
                    ready
                });
                if closed.unwrap_or(true) {
                    break;
                }
            }
        })
        .detach();
}
fn show<V: Render>(
    kind: Kind,
    title: SharedString,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
    cx: &mut App,
) {
    let (size, min) = sizes(kind, cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::centered(None, size, cx)),
        window_min_size: min,
        is_resizable: min.is_some(),
        ..TitleBar::window_options()
    };
    gpui_kit::open_window(options, cx, move |window, cx| {
        window.set_window_title(&title);
        let handle = window.window_handle();
        cx.global_mut::<Opened>().0.insert(kind, handle);
        build(window, cx)
    })
    .detach_and_log_err(cx);
}

/// Mở một màn hình theo tên, dùng cho design-check. Danh sách tên nằm trong SCREENS.md.
pub fn open_screen(screen: &str, cx: &mut App) {
    if screen.starts_with("hud") {
        return hud::show(true, cx);
    }
    if let Some(name) = screen.strip_prefix("dlg-") {
        // Hộp thoại nằm trên cửa sổ sở hữu nó.
        let (kind, page) = dialogs::owner(name);
        open_at(kind, page, cx);
        return after_open(kind, screen, cx);
    }
    if screen.starts_with("toast-") {
        open_at(Kind::Settings, "settings-typing", cx);
        return after_open(Kind::Settings, screen, cx);
    }
    let kind = match screen {
        s if s.starts_with("settings") => Kind::Settings,
        s if s.starts_with("converter") => Kind::Converter,
        s if s.starts_with("custom") => Kind::CustomMethod,
        s if s.starts_with("onboarding") => Kind::Onboarding,
        "licenses" => Kind::Licenses,
        "uninstall" => Kind::Uninstall,
        _ => Kind::ControlPanel,
    };
    open_at(kind, screen, cx);
}
fn after_open(kind: Kind, screen: &str, cx: &mut App) {
    let screen = screen.to_string();
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(50))
                .await;
            let handle = cx.update(|cx| cx.global::<Opened>().0.get(&kind).copied());
            let Some(handle) = handle else { continue };
            let _ = handle.update(cx, |_, window, cx| {
                if let Some(name) = screen.strip_prefix("dlg-") {
                    dialogs::open_named(name, window, cx);
                } else {
                    toasts::show_named(&screen, window, cx);
                }
            });
            break;
        }
    })
    .detach();
}
