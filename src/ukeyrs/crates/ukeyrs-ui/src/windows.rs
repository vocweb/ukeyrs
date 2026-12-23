//! Quản lý cửa sổ ứng dụng, kích thước oracle, tiêu đề i18n và đơn phiên.
//! アプリウィンドウ管理、オラクル寸法、i18n タイトル、単一インスタンス。

use std::sync::mpsc;
use std::time::Duration;

use gpui_kit::component::TitleBar;
use gpui_kit::{
    App, AppContext as _, Bounds, TaskExt as _, TitlebarOptions, WindowBounds, point, px, size,
};
use ukeyrs_config::SingleInstance;

use crate::app::{self, AppState, AppWindow, state, state_mut};
use crate::i18n;
use crate::routes::SettingsSection;
use crate::tokens::WindowPreset;

/// GPUI アプリが管理するウィンドウ種別。
/// Loại cửa sổ do ứng dụng GPUI quản lý.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WindowKind {
    /// メイン操作パネル（Main）。
    /// Bảng điều khiển chính (Main).
    Main,
    /// 初回オンボーディング。
    /// Onboarding lần đầu.
    Onboarding,
    /// 設定ウィンドウ。
    /// Cửa sổ Cài đặt.
    Settings,
}

impl WindowKind {
    /// オラクル準拠のサイズプリセット。
    /// Preset kích thước theo oracle.
    #[must_use]
    pub const fn preset(self) -> WindowPreset {
        match self {
            Self::Main => WindowPreset::Main,
            Self::Onboarding => WindowPreset::Onboarding,
            Self::Settings => WindowPreset::Settings,
        }
    }

    /// 論理サイズ（幅、高さ）。
    /// Kích thước logic (rộng, cao).
    #[must_use]
    pub const fn size(self) -> (gpui_kit::Pixels, gpui_kit::Pixels) {
        self.preset().size()
    }

    /// ウィンドウタイトルの i18n キー。
    /// Khóa i18n của tiêu đề cửa sổ.
    #[must_use]
    pub const fn title_key(self) -> &'static str {
        match self {
            Self::Main => "main.title",
            Self::Onboarding => "onboarding.title",
            Self::Settings => "settings.title",
        }
    }
}

/// コマンドラインから指定された起動対象です。
/// Đích khởi động được chỉ định từ dòng lệnh.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartupTarget {
    /// 操作パネル。
    /// Bảng điều khiển.
    Main,
    /// 設定ウィンドウ。
    /// Cửa sổ cài đặt.
    Settings,
    /// アプリ情報。
    /// Thông tin ứng dụng.
    About,
}

impl StartupTarget {
    /// シグナルファイルへ書く安定文字列を返します。
    /// Trả chuỗi ổn định ghi vào tệp tín hiệu.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Settings => "settings",
            Self::About => "about",
        }
    }

    /// 文字列から起動対象へ変換します。
    /// Chuyển chuỗi thành đích khởi động.
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "main" => Some(Self::Main),
            "settings" => Some(Self::Settings),
            "about" => Some(Self::About),
            _ => None,
        }
    }

    /// コマンドライン引数から `--open <target>` を解析します。
    /// Phân tích `--open <target>` từ tham số dòng lệnh.
    pub fn parse_args<I>(args: I) -> Option<Self>
    where
        I: IntoIterator<Item = String>,
    {
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            if arg == "--open" {
                return args.next().and_then(|value| Self::parse(&value));
            }
        }
        None
    }
}

/// 起動対象のウィンドウを開くか前面へ出します。
/// Mở hoặc đưa cửa sổ đích khởi động lên trước.
pub fn open_startup_target(cx: &mut App, target: StartupTarget) {
    match target {
        StartupTarget::Main => activate_main_window(cx),
        StartupTarget::Settings => app::open_settings(cx, SettingsSection::General),
        StartupTarget::About => app::open_settings(cx, SettingsSection::About),
    }
}

/// 既存インスタンスへの起動シグナルを処理します。
/// Xử lý tín hiệu khởi động gửi tới phiên bản đang chạy.
pub fn handle_activation_target(cx: &mut App, target: Option<&str>) {
    // IMK のメニューやホットキーが先に設定を書いていても、開く前に最新状態を取り込みます。
    // Nếu menu hoặc hotkey IMK đã ghi cấu hình trước, nạp lại trạng thái mới nhất trước khi mở.
    app::reload_config_from_store(cx);
    match target.and_then(StartupTarget::parse) {
        Some(target) => open_startup_target(cx, target),
        None => activate_main_window(cx),
    }
}

/// 種別でウィンドウを開き、既に開いていればアクティブ化する。
/// Mở cửa sổ theo loại, hoặc kích hoạt cửa sổ đã mở.
pub fn open_window(kind: WindowKind, cx: &mut App) {
    open_window_configured(kind, cx, |_| {});
}

/// Mở cửa sổ theo loại với hàm cấu hình view trước khung hình đầu tiên.
/// 最初の描画前にビューを設定するクロージャ付きでウィンドウを開く。
pub fn open_window_configured(
    kind: WindowKind,
    cx: &mut App,
    configure: impl FnOnce(&mut AppWindow) + 'static,
) {
    if let Some(entry) = AppState::window_entry(cx, kind) {
        let _ = entry.window.update(cx, |_, window, _| {
            window.activate_window();
        });
        cx.refresh_windows();
        return;
    }
    AppState::unregister_window(cx, kind);

    let title = i18n::translate(kind.title_key());
    let (width, height) = kind.size();
    let mut options = TitleBar::window_options();
    options.window_bounds = Some(WindowBounds::Windowed(Bounds::centered(
        None,
        size(width, height),
        cx,
    )));
    options.window_min_size = Some(size(width, height));
    options.titlebar = Some(TitlebarOptions {
        title: Some(title.clone().into()),
        appears_transparent: !cfg!(windows),
        traffic_light_position: cfg!(target_os = "macos").then(|| point(px(14.), px(13.))),
    });
    let title_for_register = title;
    gpui_kit::open_window(options, cx, move |window, cx| {
        let view = cx.new(|cx| {
            let mut view = AppWindow::new(kind, window, cx);
            configure(&mut view);
            view
        });
        let window_handle = window.window_handle();
        AppState::register_window(cx, kind, view.clone(), window_handle);
        window.set_window_title(&title_for_register);
        view
    })
    .detach_and_log_err(cx);
}

/// 開いている場合は種別でウィンドウを閉じる。
/// Đóng cửa sổ theo loại nếu đang mở.
pub fn close_window(kind: WindowKind, cx: &mut App) {
    if let Some(entry) = AppState::window_entry(cx, kind) {
        AppState::unregister_window(cx, kind);
        let handle = entry.window;
        cx.defer(move |cx| {
            let _ = handle.update(cx, |_, window, _| {
                window.remove_window();
            });
        });
        cx.refresh_windows();
    }
}

/// 現在のロケールに合わせて全ウィンドウのネイティブタイトルを更新する。
/// Cập nhật tiêu đề native của mọi cửa sổ theo locale hiện tại.
pub fn refresh_window_titles(cx: &mut App) {
    let handles = AppState::window_handles(cx);
    for (kind, handle) in handles {
        let title = i18n::translate(kind.title_key());
        let _ = handle.update(cx, |_, window, _| {
            window.set_window_title(&title);
        });
    }
}

/// 操作パネルを前面に出し、閉じていれば再度開く。
/// Đưa Bảng điều khiển lên trước, mở lại nếu đã đóng.
pub fn activate_main_window(cx: &mut App) {
    if let Some(entry) = AppState::window_entry(cx, WindowKind::Main) {
        let _ = entry.window.update(cx, |_, window, _| {
            window.activate_window();
        });
        cx.refresh_windows();
        return;
    }
    open_window(WindowKind::Main, cx);
}

/// 2 つ目のプロセスからの通知を監視してメインウィンドウを前面に出す。
/// Theo dõi tín hiệu từ tiến trình thứ hai để đưa cửa sổ chính lên trước.
pub fn watch_instance_activation(cx: &mut App) {
    let paths = state(cx).paths.clone();
    let (sender, receiver) = mpsc::channel::<Option<String>>();
    let watch = match SingleInstance::watch_activation_with_target(&paths, move |target| {
        let _ = sender.send(target);
    }) {
        Ok(watch) => watch,
        Err(_) => return,
    };
    state_mut(cx).set_activation_watch(watch);
    #[cfg(target_os = "macos")]
    let (config_watch, changes) = {
        use std::sync::Arc;
        use ukeyrs_config::{ConfigWatch, RevisionGate};

        cx.on_keyboard_layout_change(|cx| cx.refresh_windows())
            .detach();
        let (tx, rx) = mpsc::sync_channel(1);
        let gate = Arc::new(RevisionGate::new(state(cx).config.revision));
        let watch = ConfigWatch::start(state(cx).store.clone(), gate, move |_| {
            let _ = tx.try_send(());
        });
        (watch, rx)
    };
    cx.spawn(async move |cx| {
        #[cfg(target_os = "macos")]
        let _config_watch = config_watch;
        loop {
            while let Ok(target) = receiver.try_recv() {
                cx.update(|cx| handle_activation_target(cx, target.as_deref()));
            }
            #[cfg(target_os = "macos")]
            if changes.try_recv().is_ok() {
                cx.update(app::reload_config_from_store);
            }
            cx.background_executor()
                .timer(Duration::from_millis(120))
                .await;
        }
    })
    .detach();
}

/// Kích thước thiết kế của cửa sổ theo oracle.
/// オラクル由来のウィンドウ設計寸法。
#[must_use]
pub fn design_size(kind: WindowKind) -> (gpui_kit::Pixels, gpui_kit::Pixels) {
    kind.preset().size()
}
