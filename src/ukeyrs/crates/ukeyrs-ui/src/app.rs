//! Cấu hình, kho lưu và IPC thật dùng chung cho UI tham chiếu.
//! 参照 UI と共有する実設定・ストア・IPC。

use std::sync::Arc;
use std::time::Duration;

use gpui_kit::{App, Global};
use ukeyrs_config::{
    AppConfig, ConfigError, ConfigIpcClient, ConfigPaths, ConfigStore, ConfigWarning, IpcEndpoint,
    SingleInstance,
};
use ukeyrs_platform::PlatformHost;

/// Thời gian chờ IPC ACK mặc định của UI.
/// UI の既定 IPC ACK 待ち時間。
pub const DEFAULT_IPC_TIMEOUT: Duration = Duration::from_millis(600);

/// Lỗi khởi tạo trạng thái ứng dụng.
/// アプリ状態の初期化エラー。
#[derive(Debug)]
pub enum AppStartError {
    /// Không đọc được cấu hình khởi động.
    /// 起動設定の読み込みエラー。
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

/// Đối số khởi tạo `AppState`.
/// `AppState` の初期化引数。
pub struct AppStateInit {
    /// Đường dẫn cấu hình và IPC.
    /// 設定パス。
    pub paths: ConfigPaths,
    /// OS host thật hoặc mock.
    /// 実 OS ホストまたはモック。
    pub platform: Arc<dyn PlatformHost>,
    /// Thời gian chờ IPC ACK.
    /// IPC ACK 待ち時間。
    pub ipc_timeout: Duration,
    /// Khóa đơn phiên (nếu có).
    /// 単一インスタンスロック（任意）。
    pub instance_guard: Option<SingleInstance>,
}

/// Trạng thái đồng bộ cấu hình với bridge.
/// ブリッジとの設定同期状態。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BridgeSyncState {
    /// Chưa có thay đổi cần gửi.
    /// 送信が必要な変更なし。
    Idle,
    /// Đã ghi cấu hình, đang chờ bridge ACK.
    /// 設定を保存済みでブリッジ ACK 待ち。
    Pending(u64),
    /// Bridge đã ACK đúng revision.
    /// ブリッジが正しいリビジョンを ACK 済み。
    Applied(u64),
    /// Gửi IPC thất bại hoặc hết thời gian chờ.
    /// IPC 送信失敗またはタイムアウト。
    Failed {
        /// Revision đã ghi nhưng chưa được xác nhận.
        /// 書き込み済みだが未確認のリビジョン。
        revision: u64,
        /// Mô tả lỗi đồng bộ.
        /// 同期エラーの説明。
        message: String,
    },
}

/// Trạng thái thật của ứng dụng: cấu hình, kho lưu, OS host và trạng thái IPC.
/// アプリの実状態：設定、ストア、OS ホスト、IPC 状態。
pub struct AppState {
    /// Kho cấu hình cục bộ.
    /// ローカル設定ストア。
    pub store: ConfigStore,
    /// Đường dẫn cấu hình và IPC.
    /// 設定・IPC パス。
    pub paths: ConfigPaths,
    /// Điểm cuối IPC mặc định.
    /// 既定の IPC エンドポイント。
    pub endpoint: IpcEndpoint,
    /// Cấu hình hiện tại đã validate.
    /// 検証済みの現在設定。
    pub config: AppConfig,
    /// OS host.
    /// OS ホスト。
    pub platform: Arc<dyn PlatformHost>,
    /// Trạng thái đồng bộ bridge.
    /// ブリッジ同期状態。
    pub bridge_sync: BridgeSyncState,
    /// Thời gian chờ IPC.
    /// IPC 待ち時間。
    pub ipc_timeout: Duration,
    /// Cảnh báo lúc đọc cấu hình (nếu có).
    /// 設定読込時の警告（任意）。
    pub startup_warning: Option<ConfigWarning>,
    _instance_guard: Option<SingleInstance>,
}

impl Global for AppState {}

/// Lấy trạng thái ứng dụng để đọc.
/// インストール済みアプリ状態を取得する。
#[must_use]
pub fn state(cx: &App) -> &AppState {
    cx.global::<AppState>()
}

/// Lấy trạng thái ứng dụng để sửa.
/// 更新用にアプリ状態を取得する。
pub fn state_mut(cx: &mut App) -> &mut AppState {
    cx.global_mut::<AppState>()
}

impl AppState {
    /// Nạp kho cấu hình và cài trạng thái vào GPUI App.
    /// 設定ストアを読み込み、GPUI App に状態を登録する。
    pub fn install(cx: &mut App, init: AppStateInit) -> Result<(), AppStartError> {
        let store = ConfigStore::new(init.paths.clone());
        let outcome = store.load()?;
        let config = outcome.config;
        let endpoint = init.paths.ipc_endpoint();
        cx.set_global(Self {
            store,
            paths: init.paths,
            endpoint,
            config,
            platform: init.platform,
            bridge_sync: BridgeSyncState::Idle,
            ipc_timeout: init.ipc_timeout,
            startup_warning: outcome.warning,
            _instance_guard: init.instance_guard,
        });
        Ok(())
    }

    /// Trạng thái đồng bộ bridge hiện tại.
    /// 現在のブリッジ同期状態。
    #[must_use]
    pub fn bridge_sync(&self) -> &BridgeSyncState {
        &self.bridge_sync
    }
}

/// Nạp lại cấu hình do tiến trình khác ghi vào kho và vẽ lại cửa sổ.
/// 他プロセスが書いた設定をストアから読み直して再描画する。
pub fn reload_config_from_store(cx: &mut App) {
    let store = state(cx).store.clone();
    let Ok(outcome) = store.load() else {
        return;
    };
    let loaded = outcome.config;
    if loaded == state(cx).config {
        return;
    }
    state_mut(cx).config = loaded;
    cx.refresh_windows();
}

/// Áp dụng thay đổi cấu hình, ghi nguyên tử và gửi IPC tới bridge.
/// 設定変更を適用し、原子的に保存して IPC を送る。
pub fn apply_config<F>(cx: &mut App, mut mutate: F) -> Result<AppConfig, ConfigError>
where
    F: FnMut(&mut AppConfig) -> Result<(), ConfigError>,
{
    let store = cx.global::<AppState>().store.clone();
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
                let loaded = store.load()?.config;
                state_mut(cx).config = loaded;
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
    let (endpoint, timeout) = {
        let app_state = state_mut(cx);
        app_state.config = updated.clone();
        app_state.bridge_sync = BridgeSyncState::Pending(updated.revision);
        (app_state.endpoint.clone(), app_state.ipc_timeout)
    };
    cx.refresh_windows();
    spawn_bridge_notify(cx, endpoint, updated.clone(), timeout);
    Ok(updated)
}

/// Áp dụng thay đổi cấu hình không trả lỗi nghiệp vụ từ closure.
/// 業務エラーを返さない閉包で設定変更を適用する。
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
