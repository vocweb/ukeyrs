//! Trạng thái dùng chung của ứng dụng, cửa sổ gốc và lệnh cấu hình.
//! アプリ共有状態、ルートウィンドウ、設定コマンド。

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::Subscription;
use gpui_kit::component::input::InputState;
use gpui_kit::component::searchable_list::SearchableVec;
use gpui_kit::component::select::SelectEvent;
use gpui_kit::{
    AnyElement, AnyView, AnyWindowHandle, App, Context, Entity, FocusHandle, Global, IntoElement,
    ParentElement as _, Render, Styled as _, Window, WindowId, div,
};
use ukeyrs_config::{
    ActivationWatch, AppConfig, ConfigError, ConfigIpcClient, ConfigPaths, ConfigStore,
    ConfigWarning, IpcEndpoint, Language, SingleInstance,
};
use ukeyrs_platform::PlatformHost;

use crate::components::{UiSelectState, new_select_state};
use crate::i18n::{self, Locale};
use crate::routes::{self, SettingsSection};
use crate::windows::{self, WindowKind};

/// UI の既定 IPC ACK 待ち時間。
/// Thời gian chờ ACK IPC mặc định của UI.
pub const DEFAULT_IPC_TIMEOUT: Duration = Duration::from_millis(600);

/// アプリ状態の初期化エラー。
/// Lỗi khi khởi tạo trạng thái ứng dụng.
#[derive(Debug)]
pub enum AppStartError {
    /// 起動設定の読み込みエラー。
    /// Lỗi đọc cấu hình khởi động.
    Config(ConfigError),
}

impl std::fmt::Display for AppStartError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Config(error) => write!(f, "cannot load configuration: {error}"),
        }
    }
}

impl std::error::Error for AppStartError {}

impl From<ConfigError> for AppStartError {
    fn from(value: ConfigError) -> Self {
        Self::Config(value)
    }
}

/// 開いているウィンドウのルートエンティティとプラットフォームハンドルです。
/// Một cửa sổ đang mở: entity gốc và handle cửa sổ nền tảng.
#[derive(Clone)]
pub struct WindowEntry {
    /// ウィンドウのルートエンティティです。
    /// Entity gốc của cửa sổ.
    pub entity: Entity<AppWindow>,
    /// GPUI のウィンドウハンドルです。
    /// Handle cửa sổ của GPUI.
    pub window: AnyWindowHandle,
}

/// `AppState` の初期化引数です。
/// Đối số khởi tạo `AppState`.
pub struct AppStateInit {
    /// 設定パス。
    /// Đường dẫn cấu hình.
    pub paths: ConfigPaths,
    /// 実 OS ホストまたはモック。
    /// OS host thật hoặc mock.
    pub platform: Arc<dyn PlatformHost>,
    /// IPC ACK 待ち時間。
    /// Thời gian chờ ACK IPC.
    pub ipc_timeout: Duration,
    /// 単一インスタンスロック（任意）。
    /// Khóa đơn phiên (nếu có).
    pub instance_guard: Option<SingleInstance>,
}

/// ブリッジとの設定同期状態。
/// Trạng thái đồng bộ cấu hình với bridge.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BridgeSyncState {
    /// 送信が必要な変更なし。
    /// Chưa có thay đổi nào cần gửi.
    Idle,
    /// 設定を保存済みでブリッジ ACK 待ち。
    /// Đã ghi cấu hình, đang chờ bridge ACK.
    Pending(u64),
    /// ブリッジが正しいリビジョンを ACK 済み。
    /// Bridge đã ACK đúng revision.
    Applied(u64),
    /// IPC 送信失敗またはタイムアウト。
    /// Gửi IPC thất bại hoặc hết thời gian chờ.
    Failed {
        /// Revision đã ghi nhưng chưa được bridge xác nhận.
        /// Bản sửa đổi đã ghi nhưng chưa được bridge xác nhận.
        revision: u64,
        /// 同期エラーの説明。
        /// Mô tả lỗi đồng bộ.
        message: String,
    },
}

/// アプリ全体の状態（設定、OS ホスト、ウィンドウ）。
/// Trạng thái toàn ứng dụng (cấu hình, OS host, cửa sổ).
pub struct AppState {
    /// ローカル設定ストア。
    /// Kho cấu hình cục bộ.
    pub store: ConfigStore,
    /// 設定と IPC のパス。
    /// Đường dẫn cấu hình và IPC.
    pub paths: ConfigPaths,
    /// 既定の IPC エンドポイント。
    /// Điểm cuối IPC mặc định.
    pub endpoint: IpcEndpoint,
    /// 検証済みの現在設定。
    /// Cấu hình đã validate hiện tại.
    pub config: AppConfig,
    /// OS ホスト。
    /// OS host.
    pub platform: Arc<dyn PlatformHost>,
    /// 現在の設定項目。
    /// Mục Cài đặt hiện tại.
    pub settings_section: SettingsSection,
    /// Sync state với bridge.
    /// Trạng thái đồng bộ với bridge.
    pub bridge_sync: BridgeSyncState,
    /// IPC 待ち時間。
    /// Thời gian chờ IPC.
    pub ipc_timeout: Duration,
    /// 設定読み込み時の警告（任意）。
    /// Cảnh báo lúc đọc cấu hình (nếu có).
    pub startup_warning: Option<ConfigWarning>,
    windows: HashMap<WindowKind, WindowEntry>,
    _instance_guard: Option<SingleInstance>,
    _activation_watch: Option<ActivationWatch>,
}

impl Global for AppState {}

/// インストール済みアプリ状態を取得する。
/// Lấy trạng thái ứng dụng đã cài đặt.
#[must_use]
pub fn state(cx: &App) -> &AppState {
    cx.global::<AppState>()
}

/// アプリ状態を更新用に取得する。
/// Lấy trạng thái ứng dụng để cập nhật.
pub fn state_mut(cx: &mut App) -> &mut AppState {
    cx.global_mut::<AppState>()
}

/// 設定言語を i18n ロケールへ変換する。
/// Chuyển ngôn ngữ cấu hình sang locale i18n.
#[must_use]
pub fn locale_of(language: Language) -> Locale {
    match language {
        Language::Vi => Locale::Vi,
        Language::En => Locale::En,
    }
}

/// i18n ロケールを設定言語へ変換する。
/// Chuyển locale i18n sang ngôn ngữ cấu hình.
#[must_use]
pub fn language_of(locale: Locale) -> Language {
    match locale {
        Locale::Vi => Language::Vi,
        Locale::En => Language::En,
    }
}

impl AppState {
    /// GPUI App にアプリ状態をインストールする。
    /// Cài đặt trạng thái ứng dụng vào GPUI App.
    pub fn install(cx: &mut App, init: AppStateInit) -> Result<(), AppStartError> {
        let store = ConfigStore::new(init.paths.clone());
        let outcome = store.load()?;
        let config = outcome.config;
        let endpoint = init.paths.ipc_endpoint();
        i18n::set_locale(cx, locale_of(config.ui_language));
        cx.set_global(Self {
            store,
            paths: init.paths,
            endpoint,
            config,
            platform: init.platform,
            settings_section: SettingsSection::General,
            bridge_sync: BridgeSyncState::Idle,
            ipc_timeout: init.ipc_timeout,
            startup_warning: outcome.warning,
            windows: HashMap::new(),
            _instance_guard: init.instance_guard,
            _activation_watch: None,
        });
        cx.on_window_closed(|cx, window_id| {
            if cx.has_global::<AppState>() {
                cx.global_mut::<AppState>().remove_window_by_id(window_id);
            }
        })
        .detach();
        Ok(())
    }

    /// 現在設定から最初に開くべきウィンドウ種別を返す。
    /// Trả về loại cửa sổ nên mở đầu tiên từ cấu hình hiện tại.
    #[must_use]
    pub fn initial_window_kind(cx: &App) -> WindowKind {
        if state(cx).config.onboarding_completed {
            WindowKind::Main
        } else {
            WindowKind::Onboarding
        }
    }

    /// ウィンドウ種別にエンティティとハンドルを登録する。
    /// Đăng ký entity và handle cửa sổ cho loại cửa sổ.
    pub fn register_window(
        cx: &mut App,
        kind: WindowKind,
        entity: Entity<AppWindow>,
        window: AnyWindowHandle,
    ) {
        if cx.has_global::<AppState>() {
            cx.global_mut::<AppState>()
                .windows
                .insert(kind, WindowEntry { entity, window });
        }
    }

    fn remove_window_by_id(&mut self, window_id: WindowId) {
        self.windows
            .retain(|_, entry| entry.window.window_id() != window_id);
    }

    /// ウィンドウが生存している場合、開いているエントリを返す。
    /// Trả về entry cửa sổ đang mở nếu cửa sổ còn sống.
    #[must_use]
    pub fn window_entry(cx: &mut App, kind: WindowKind) -> Option<WindowEntry> {
        let entry = cx.try_global::<AppState>()?.windows.get(&kind).cloned()?;
        let alive = cx
            .windows()
            .iter()
            .any(|window| window.window_id() == entry.window.window_id());
        if alive {
            Some(entry)
        } else {
            AppState::unregister_window(cx, kind);
            None
        }
    }

    /// 固定順の開いているウィンドウ種別一覧。
    /// Danh sách loại cửa sổ đang mở theo thứ tự cố định.
    #[must_use]
    pub fn open_window_kinds(cx: &mut App) -> Vec<WindowKind> {
        let entries = cx
            .try_global::<AppState>()
            .map(|app_state| {
                app_state
                    .windows
                    .iter()
                    .map(|(kind, entry)| (*kind, entry.window))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        let open_ids: Vec<WindowId> = cx.windows().iter().map(|w| w.window_id()).collect();
        let mut kinds: Vec<WindowKind> = entries
            .into_iter()
            .filter(|(_, window)| open_ids.contains(&window.window_id()))
            .map(|(kind, _)| kind)
            .collect();
        kinds.sort_by_key(|kind| match kind {
            WindowKind::Onboarding => 0,
            WindowKind::Main => 1,
            WindowKind::Settings => 2,
        });
        kinds
    }

    /// 種別でウィンドウハンドルを表から削除する。
    /// Gỡ handle cửa sổ khỏi bảng theo loại.
    pub fn unregister_window(cx: &mut App, kind: WindowKind) {
        if cx.has_global::<AppState>() {
            cx.global_mut::<AppState>().windows.remove(&kind);
        }
    }

    /// タイトル更新用に開いているウィンドウを返す。
    /// Trả về các cửa sổ đang mở để cập nhật tiêu đề.
    #[must_use]
    pub fn window_handles(cx: &App) -> Vec<(WindowKind, AnyWindowHandle)> {
        cx.try_global::<AppState>()
            .map(|app_state| {
                app_state
                    .windows
                    .iter()
                    .map(|(kind, entry)| (*kind, entry.window))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// 単一インスタンス watcher の警告を寿命維持のため保持する。
    /// Lưu cảnh báo đơn phiên watcher để giữ vòng đời.
    pub fn set_activation_watch(&mut self, watch: ActivationWatch) {
        self._activation_watch = Some(watch);
    }

    /// 現在のブリッジ同期状態。
    /// Trạng thái đồng bộ bridge hiện tại.
    #[must_use]
    pub fn bridge_sync(&self) -> &BridgeSyncState {
        &self.bridge_sync
    }
}

/// 外部プロセスが書いた設定をストアから取り込みます。
/// Nạp lại cấu hình do tiến trình khác ghi từ kho.
pub fn reload_config_from_store(cx: &mut App) {
    let store = state(cx).store.clone();
    let Ok(outcome) = store.load() else {
        return;
    };
    let loaded = outcome.config;
    if loaded == state(cx).config {
        return;
    }
    let previous_language = state(cx).config.ui_language;
    let language_changed = loaded.ui_language != previous_language;
    state_mut(cx).config = loaded.clone();
    if language_changed {
        i18n::set_locale(cx, locale_of(loaded.ui_language));
        windows::refresh_window_titles(cx);
    }
    cx.refresh_windows();
}

/// 設定変更を適用し、原子的に保存し、即座にロケールを変更して IPC 送信する。
/// Áp dụng thay đổi cấu hình, ghi nguyên tử, đổi locale ngay và gửi IPC.
pub fn apply_config<F>(cx: &mut App, mut mutate: F) -> Result<AppConfig, ConfigError>
where
    F: FnMut(&mut AppConfig) -> Result<(), ConfigError>,
{
    let store = cx.global::<AppState>().store.clone();
    let mut previous_language = state(cx).config.ui_language;
    let mut attempts = 0_u8;
    let updated = loop {
        attempts += 1;
        let current_revision = state(cx).config.revision;
        match store.update(current_revision, |config| {
            mutate(config)?;
            config.validate()?;
            Ok(())
        }) {
            Ok(updated) => break updated,
            Err(ConfigError::RevisionConflict { actual, .. }) => {
                // IMK など別プロセスが先に書いた場合は、最新設定を取り込んでからやり直します。
                // Nếu tiến trình khác như IMK đã ghi trước, nạp cấu hình mới nhất rồi thử lại.
                let loaded = store.load()?.config;
                let language_changed = loaded.ui_language != previous_language;
                previous_language = loaded.ui_language;
                {
                    let app_state = state_mut(cx);
                    app_state.config = loaded;
                }
                if language_changed {
                    i18n::set_locale(cx, locale_of(previous_language));
                    windows::refresh_window_titles(cx);
                }
                cx.refresh_windows();
                if attempts >= 3 {
                    return Err(ConfigError::RevisionConflict {
                        expected: current_revision,
                        actual,
                    });
                }
            }
            Err(error) => return Err(error),
        }
    };
    let language_changed = updated.ui_language != previous_language;
    let (endpoint, timeout) = {
        let app_state = state_mut(cx);
        app_state.config = updated.clone();
        app_state.bridge_sync = BridgeSyncState::Pending(updated.revision);
        (app_state.endpoint.clone(), app_state.ipc_timeout)
    };
    if language_changed {
        i18n::set_locale(cx, locale_of(updated.ui_language));
        windows::refresh_window_titles(cx);
    }
    cx.refresh_windows();
    spawn_bridge_notify(cx, endpoint, updated.clone(), timeout);
    Ok(updated)
}

/// closure の業務エラーを返さずに設定変更を適用する。
/// Áp dụng thay đổi cấu hình không trả lỗi nghiệp vụ từ closure.
pub fn update_config(
    cx: &mut App,
    mut mutate: impl FnMut(&mut AppConfig),
) -> Result<AppConfig, ConfigError> {
    apply_config(cx, |config| {
        mutate(config);
        Ok(())
    })
}

fn spawn_bridge_notify(cx: &mut App, endpoint: IpcEndpoint, config: AppConfig, timeout: Duration) {
    let revision = config.revision;
    cx.spawn(async move |cx| {
        let result = cx
            .background_executor()
            .spawn(async move { ConfigIpcClient::notify(&endpoint, &config, timeout) })
            .await;
        cx.update(|cx| {
            if !cx.has_global::<AppState>() {
                return;
            }
            let app_state = state_mut(cx);
            if app_state.bridge_sync != BridgeSyncState::Pending(revision) {
                return;
            }
            app_state.bridge_sync = match result {
                Ok(ack) if ack == revision => BridgeSyncState::Applied(ack),
                Ok(ack) => BridgeSyncState::Failed {
                    revision,
                    message: format!("bridge acknowledged revision {ack}"),
                },
                Err(error) => BridgeSyncState::Failed {
                    revision,
                    message: error.to_string(),
                },
            };
            cx.refresh_windows();
        });
    })
    .detach();
}

/// Khôi phục chỉ các trường của trang Kiểu gõ về mặc định.
/// 入力方式ページの項目だけを既定値に戻す。
pub fn restore_typing_defaults(cx: &mut App) -> Result<AppConfig, ConfigError> {
    let defaults = AppConfig::default();
    update_config(cx, |config| {
        config.typing_method = defaults.typing_method;
        config.tone_style = defaults.tone_style;
        config.flexible_marks = defaults.flexible_marks;
        config.repeat_key_removes_mark = defaults.repeat_key_removes_mark;
    })
}

/// Khôi phục chỉ cấu hình phím tắt V/E về mặc định.
/// V/E ショートカット設定だけを既定値に戻す。
pub fn restore_shortcut_defaults(cx: &mut App) -> Result<AppConfig, ConfigError> {
    let defaults = ukeyrs_config::ShortcutConfig::default();
    update_config(cx, |config| {
        config.shortcut = defaults.clone();
    })
}

/// Lưu tổ hợp phím mới đã xác minh và bật phím tắt.
/// 確認済みの新しい組み合わせを保存してショートカットを有効にする。
pub fn apply_shortcut_combo(
    cx: &mut App,
    combo: ukeyrs_config::KeyCombo,
) -> Result<AppConfig, ConfigError> {
    update_config(cx, |config| {
        config.shortcut.combo = combo.clone();
        config.shortcut.enabled = true;
    })
}

/// Bật/tắt phím tắt V/E và gửi bridge.
/// V/E ショートカットの有効／無効を保存しブリッジへ送る。
pub fn set_shortcut_enabled(cx: &mut App, enabled: bool) -> Result<AppConfig, ConfigError> {
    update_config(cx, |config| {
        config.shortcut.enabled = enabled;
    })
}

/// オンボーディングを完了し、フラグを保存して操作パネルへ切り替える。
/// Hoàn tất onboarding, lưu cờ và chuyển sang Bảng điều khiển.
pub fn finish_onboarding(cx: &mut App) -> Result<(), ConfigError> {
    update_config(cx, |config| {
        config.onboarding_completed = true;
    })?;
    windows::close_window(WindowKind::Onboarding, cx);
    windows::open_window(WindowKind::Main, cx);
    Ok(())
}

/// 設定項目へ切り替え、必要ならウィンドウを開く。
/// Chuyển sang một mục Cài đặt và mở cửa sổ nếu cần.
pub fn open_settings(cx: &mut App, section: SettingsSection) {
    state_mut(cx).settings_section = section;
    windows::open_window(WindowKind::Settings, cx);
    cx.refresh_windows();
}

/// Cửa sổ gốc dùng chung cho mọi loại của sổ của ứng dụng.
/// Cửa sổ gốc dùng chung cho mọi loại cửa sổ của ứng dụng.
pub struct AppWindow {
    kind: WindowKind,
    /// 現在のオンボーディング手順（0..=3）。
    /// Bước onboarding hiện tại (0..=3).
    pub onboarding_step: usize,
    /// キー組み合わせ記録ポップオーバーの状態。
    /// Trạng thái popover ghi tổ hợp phím.
    pub recorder_open: bool,
    /// Ô giữ focus bàn phím cho trình ghi tổ hợp.
    /// ショートカット記録用のフォーカスハンドル。
    pub recorder_focus: FocusHandle,
    /// Tổ hợp chưa xác minh được với hệ thống (hiển thị cảnh báo trong popover).
    /// システムで未確認の組み合わせ（ポップオーバーに警告表示）。
    pub recorder_unverified: bool,
    /// 記録済みだが未保存のキー組み合わせ。
    /// Tổ hợp đã ghi nhưng chưa lưu.
    pub pending_shortcut: Option<ukeyrs_config::KeyCombo>,
    /// ショートカット競合ダイアログが開いている。
    /// Hộp thoại xung đột phím tắt đang mở.
    pub conflict_dialog_open: bool,
    /// 直近に競合したキー組み合わせ。
    /// Tổ hợp gây xung đột gần nhất.
    pub conflict_combo: Option<ukeyrs_config::KeyCombo>,
    /// 既定値復元の確認ダイアログが開いている。
    /// Hộp thoại xác nhận khôi phục mặc định đang mở.
    pub restore_dialog_open: bool,
    /// 設定ウィンドウの検索ボックス状態。
    /// State ô tìm kiếm của cửa sổ Cài đặt.
    pub search_state: Option<Entity<InputState>>,
    /// 入力方式選択状態。
    /// State chọn kiểu gõ.
    pub method_state: Option<Entity<UiSelectState>>,
    /// 文字コード表選択状態。
    /// State chọn bảng mã.
    pub charset_state: Option<Entity<UiSelectState>>,
    /// 声調記号位置選択状態。
    /// State chọn vị trí dấu thanh.
    pub tone_state: Option<Entity<UiSelectState>>,
    /// インターフェース言語選択状態。
    /// State chọn ngôn ngữ giao diện.
    pub language_state: Option<Entity<UiSelectState>>,
    selects_locale: Locale,
    _subscriptions: Vec<Subscription>,
    last_locale: Locale,
}

impl AppWindow {
    /// 種別 `kind` のウィンドウ用ルートビューを生成する。
    /// Tạo view gốc cho cửa sổ thuộc loại `kind`.
    pub fn new(kind: WindowKind, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let config = cx
            .try_global::<AppState>()
            .map(|app_state| app_state.config.clone())
            .unwrap_or_default();
        let search_state = (kind == WindowKind::Settings).then(|| {
            crate::components::new_input_state(window, cx, i18n::translate("common.search"))
        });
        let mut subscriptions = Vec::new();
        if let Some(search) = search_state.clone() {
            subscriptions.push(cx.subscribe(
                &search,
                |_this, _state, event: &gpui_kit::component::input::InputEvent, cx| {
                    if matches!(event, gpui_kit::component::input::InputEvent::Change) {
                        cx.notify();
                    }
                },
            ));
        }
        let (method_state, charset_state, tone_state, language_state) = if kind
            == WindowKind::Onboarding
        {
            (None, None, None, None)
        } else {
            let method_items: Vec<gpui_kit::SharedString> =
                routes::method_items().into_iter().map(Into::into).collect();
            let method_state = new_select_state(
                method_items,
                Some(routes::method_index(config.typing_method)),
                window,
                cx,
            );
            let charset_items: Vec<gpui_kit::SharedString> = routes::charset_items()
                .into_iter()
                .map(Into::into)
                .collect();
            let charset_state = new_select_state(charset_items, Some(0), window, cx);
            let tone_items: Vec<gpui_kit::SharedString> =
                routes::tone_items().into_iter().map(Into::into).collect();
            let tone_state = new_select_state(
                tone_items,
                Some(routes::tone_index(config.tone_style)),
                window,
                cx,
            );
            let language_items: Vec<gpui_kit::SharedString> = routes::language_items()
                .into_iter()
                .map(Into::into)
                .collect();
            let language_state = new_select_state(
                language_items,
                Some(routes::language_index(config.ui_language)),
                window,
                cx,
            );

            subscriptions.push(cx.subscribe(
                &method_state,
                |_this, _state, event: &SelectEvent<SearchableVec<gpui_kit::SharedString>>, cx| {
                    if let SelectEvent::Confirm(Some(value)) = event {
                        let telex = i18n::translate("input_method.telex");
                        let method = if value.as_ref() == telex {
                            ukeyrs_config::TypingMethod::Telex
                        } else {
                            ukeyrs_config::TypingMethod::Vni
                        };
                        let current = cx
                            .try_global::<AppState>()
                            .map(|state| state.config.typing_method);
                        if current != Some(method) {
                            let _ = update_config(cx, |config| {
                                config.typing_method = method;
                            });
                        }
                    }
                },
            ));
            subscriptions.push(cx.subscribe(
                &charset_state,
                |_this, _state, event: &SelectEvent<SearchableVec<gpui_kit::SharedString>>, cx| {
                    if let SelectEvent::Confirm(Some(_)) = event {
                        let current = cx
                            .try_global::<AppState>()
                            .map(|state| state.config.charset);
                        if current != Some(ukeyrs_config::Charset::UnicodeNfc) {
                            let _ = update_config(cx, |config| {
                                config.charset = ukeyrs_config::Charset::UnicodeNfc;
                            });
                        }
                    }
                },
            ));
            subscriptions.push(cx.subscribe(
                &tone_state,
                |_this, _state, event: &SelectEvent<SearchableVec<gpui_kit::SharedString>>, cx| {
                    if let SelectEvent::Confirm(Some(value)) = event {
                        let modern = i18n::translate("tone_placement.modern");
                        let style = if value.as_ref() == modern {
                            ukeyrs_config::ToneStyle::Modern
                        } else {
                            ukeyrs_config::ToneStyle::Classic
                        };
                        let current = cx
                            .try_global::<AppState>()
                            .map(|state| state.config.tone_style);
                        if current != Some(style) {
                            let _ = update_config(cx, |config| {
                                config.tone_style = style;
                            });
                        }
                    }
                },
            ));
            subscriptions.push(cx.subscribe(
                &language_state,
                |_this, _state, event: &SelectEvent<SearchableVec<gpui_kit::SharedString>>, cx| {
                    if let SelectEvent::Confirm(Some(value)) = event {
                        let vietnamese = i18n::translate("language.vietnamese");
                        let language = if value.as_ref() == vietnamese {
                            Language::Vi
                        } else {
                            Language::En
                        };
                        let current = cx
                            .try_global::<AppState>()
                            .map(|state| state.config.ui_language);
                        if current != Some(language) {
                            let _ = update_config(cx, |config| {
                                config.ui_language = language;
                            });
                        }
                    }
                },
            ));
            (
                Some(method_state),
                Some(charset_state),
                Some(tone_state),
                Some(language_state),
            )
        };
        let last_locale = i18n::current(cx);
        let recorder_focus = cx.focus_handle();
        Self {
            kind,
            onboarding_step: 0,
            recorder_open: false,
            recorder_focus,
            recorder_unverified: false,
            pending_shortcut: None,
            conflict_dialog_open: false,
            conflict_combo: None,
            restore_dialog_open: false,
            search_state,
            method_state,
            charset_state,
            tone_state,
            language_state,
            selects_locale: last_locale,
            _subscriptions: subscriptions,
            last_locale,
        }
    }

    /// ルートビューのウィンドウ種別。
    /// Loại cửa sổ của view gốc.
    #[must_use]
    pub fn kind(&self) -> WindowKind {
        self.kind
    }

    pub(crate) fn sync_selects(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let config = cx
            .try_global::<AppState>()
            .map(|app_state| app_state.config.clone())
            .unwrap_or_default();
        let locale = i18n::current(cx);
        let rebuild_items = locale != self.selects_locale;
        if rebuild_items {
            self.selects_locale = locale;
            if let Some(state) = self.method_state.clone() {
                let items: Vec<gpui_kit::SharedString> =
                    routes::method_items().into_iter().map(Into::into).collect();
                state.update(cx, |state, cx| {
                    state.set_items(SearchableVec::new(items), window, cx);
                });
            }
            if let Some(state) = self.charset_state.clone() {
                let items: Vec<gpui_kit::SharedString> = routes::charset_items()
                    .into_iter()
                    .map(Into::into)
                    .collect();
                state.update(cx, |state, cx| {
                    state.set_items(SearchableVec::new(items), window, cx);
                });
            }
            if let Some(state) = self.tone_state.clone() {
                let items: Vec<gpui_kit::SharedString> =
                    routes::tone_items().into_iter().map(Into::into).collect();
                state.update(cx, |state, cx| {
                    state.set_items(SearchableVec::new(items), window, cx);
                });
            }
            if let Some(state) = self.language_state.clone() {
                let items: Vec<gpui_kit::SharedString> = routes::language_items()
                    .into_iter()
                    .map(Into::into)
                    .collect();
                state.update(cx, |state, cx| {
                    state.set_items(SearchableVec::new(items), window, cx);
                });
            }
        }
        let method_label =
            routes::method_items()[routes::method_index(config.typing_method)].clone();
        let charset_label = routes::charset_items()[0].clone();
        let tone_label = routes::tone_items()[routes::tone_index(config.tone_style)].clone();
        let language_label =
            routes::language_items()[routes::language_index(config.ui_language)].clone();
        sync_select(&self.method_state, &method_label, window, cx);
        sync_select(&self.charset_state, &charset_label, window, cx);
        sync_select(&self.tone_state, &tone_label, window, cx);
        sync_select(&self.language_state, &language_label, window, cx);
    }

    fn sync_locale(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let locale = i18n::current(cx);
        if locale == self.last_locale {
            return;
        }
        self.last_locale = locale;
        window.set_window_title(&i18n::translate(self.kind.title_key()));
        if let Some(search_state) = self.search_state.clone() {
            let placeholder = i18n::translate("common.search");
            search_state.update(cx, |state, cx| {
                state.set_placeholder(placeholder, window, cx);
            });
        }
    }
}

fn sync_select(
    state: &Option<Entity<UiSelectState>>,
    desired: &str,
    window: &mut Window,
    cx: &mut Context<AppWindow>,
) {
    let Some(state) = state.clone() else {
        return;
    };
    state.update(cx, |select, cx| {
        let current = select.selected_value().map(|value| value.to_string());
        if current.as_deref() != Some(desired) {
            select.set_selected_value(
                &gpui_kit::SharedString::from(desired.to_string()),
                window,
                cx,
            );
        }
    });
}

impl Render for AppWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_locale(window, cx);
        let element: AnyElement = match self.kind {
            WindowKind::Main => crate::views::main::render(self, window, cx).into_any_element(),
            WindowKind::Onboarding => {
                crate::views::onboarding::render(self, window, cx).into_any_element()
            }
            WindowKind::Settings => {
                crate::views::settings::render(self, window, cx).into_any_element()
            }
        };
        div().size_full().child(element)
    }
}

/// 必要に応じて現在ビューを `AnyView` に変換するユーティリティ。
/// Tiện ích chuyển view hiện tại thành `AnyView` khi cần.
#[allow(dead_code)]
pub(crate) fn any_view(entity: gpui_kit::Entity<AppWindow>) -> AnyView {
    entity.into()
}

/// アプリ起動時に最初に開くウィンドウ。
/// Cửa sổ đầu tiên mở khi khởi động ứng dụng.
pub fn open_initial_window(cx: &mut App) {
    let kind = AppState::initial_window_kind(cx);
    windows::open_window(kind, cx);
}
