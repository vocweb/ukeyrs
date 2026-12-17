//! 統合テスト用のモック OS ホストとアプリケーションハーネスです。
//! Mock OS host và harness ứng dụng dùng chung cho kiểm thử tích hợp.
#![allow(dead_code)]

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AnyWindowHandle, TestAppContext, VisualTestContext};
use ukeyrs_config::{AppConfig, ConfigChannel, ConfigIpcServer, ConfigPaths, ConfigStore};
use ukeyrs_platform::{
    AppMetadata, PlatformHost, PlatformOutcome, ShortcutCheck, ShortcutConflict, SourceStatus,
};
use ukeyrs_ui::app::{self, AppState, AppStateInit, BridgeSyncState, DEFAULT_IPC_TIMEOUT, state};
use ukeyrs_ui::windows::WindowKind;

/// テスト用 OS ホスト。状態と操作呼び出しを記録します。
/// OS host giả lập cho kiểm thử, theo dõi trạng thái và lời gọi thao tác.
pub struct MockPlatform {
    source: AtomicU8,
    conflict_combo: Mutex<Option<String>>,
    unverified_shortcuts: AtomicBool,
    pub open_keyboard_calls: AtomicUsize,
    pub reveal_calls: AtomicUsize,
    pub open_url_calls: Mutex<Vec<String>>,
    pub revealed_paths: Mutex<Vec<std::path::PathBuf>>,
    metadata: Mutex<AppMetadata>,
}

impl MockPlatform {
    /// 指定ソース状態でモックを作ります。
    /// Tạo mock với trạng thái nguồn chỉ định.
    pub fn new(source: SourceStatus) -> Self {
        let platform = Self {
            source: AtomicU8::new(0),
            conflict_combo: Mutex::new(None),
            unverified_shortcuts: AtomicBool::new(false),
            open_keyboard_calls: AtomicUsize::new(0),
            reveal_calls: AtomicUsize::new(0),
            open_url_calls: Mutex::new(Vec::new()),
            revealed_paths: Mutex::new(Vec::new()),
            metadata: Mutex::new(AppMetadata {
                name: "UKeyRs".into(),
                version: "0.1.0".into(),
                build: "test-build".into(),
                arch: "test-arch".into(),
                license: "MIT".into(),
                source_url: "https://github.com/vocweb/ukeyrs".into(),
                notices_url: "https://github.com/vocweb/ukeyrs/blob/develop/NOTICE".into(),
            }),
        };
        platform.set_source(source);
        platform
    }

    /// ソース状態を変更します。
    /// Đổi trạng thái nguồn nhập.
    pub fn set_source(&self, source: SourceStatus) {
        let value = match source {
            SourceStatus::Active => 0,
            SourceStatus::Inactive => 1,
            SourceStatus::Unavailable => 2,
            SourceStatus::Unverified => 3,
        };
        self.source.store(value, Ordering::SeqCst);
    }

    /// 指定の正規表記組み合わせだけ衝突させます。
    /// Chỉ gây xung đột cho tổ hợp có biểu diễn chuẩn chỉ định.
    pub fn set_conflict(&self, combo: Option<&str>) {
        *self.conflict_combo.lock().expect("conflict lock") = combo.map(str::to_string);
    }

    /// すべてのショートカット確認を `Unverified` にします。
    /// Đặt mọi lần kiểm tra tổ hợp phím thành `Unverified`.
    pub fn set_unverified(&self, unverified: bool) {
        self.unverified_shortcuts
            .store(unverified, Ordering::SeqCst);
    }

    /// メタデータを差し替えます。
    /// Thay thế siêu dữ liệu build cho kiểm thử.
    pub fn set_metadata(&self, metadata: AppMetadata) {
        *self.metadata.lock().expect("metadata lock") = metadata;
    }

    /// 開かれた URL の記録を返します。
    /// Trả về danh sách URL đã mở.
    pub fn opened_urls(&self) -> Vec<String> {
        self.open_url_calls.lock().expect("url lock").clone()
    }
}

impl PlatformHost for MockPlatform {
    fn source_status(&self) -> SourceStatus {
        match self.source.load(Ordering::SeqCst) {
            0 => SourceStatus::Active,
            1 => SourceStatus::Inactive,
            2 => SourceStatus::Unavailable,
            _ => SourceStatus::Unverified,
        }
    }

    fn check_shortcut(&self, combo: &ukeyrs_config::KeyCombo) -> ShortcutCheck {
        if self.unverified_shortcuts.load(Ordering::SeqCst) {
            return ShortcutCheck::Unverified;
        }
        let conflict = self.conflict_combo.lock().expect("conflict lock").clone();
        if conflict.as_deref() == Some(combo.canonical().as_str()) {
            ShortcutCheck::Conflict(ShortcutConflict::OsReserved)
        } else {
            ShortcutCheck::Available
        }
    }

    fn open_keyboard_settings(&self) -> PlatformOutcome {
        self.open_keyboard_calls.fetch_add(1, Ordering::SeqCst);
        PlatformOutcome::Performed
    }

    fn reveal_config_file(&self, path: &Path) -> PlatformOutcome {
        self.reveal_calls.fetch_add(1, Ordering::SeqCst);
        self.revealed_paths
            .lock()
            .expect("reveal path lock")
            .push(path.to_path_buf());
        PlatformOutcome::Performed
    }

    fn open_url(&self, url: &str) -> PlatformOutcome {
        self.open_url_calls
            .lock()
            .expect("url lock")
            .push(url.to_string());
        PlatformOutcome::Performed
    }

    fn app_metadata(&self) -> AppMetadata {
        self.metadata.lock().expect("metadata lock").clone()
    }
}

/// テスト環境の設定。プリセットとブリッジ有無を指定します。
/// Cấu hình môi trường kiểm thử với preset và lựa chọn bridge.
pub type ConfigPreset = Box<dyn FnOnce(&mut AppConfig)>;

pub struct HarnessOptions {
    pub source: SourceStatus,
    pub preset: Option<ConfigPreset>,
    pub ipc_timeout: Duration,
    pub with_bridge: bool,
}

impl HarnessOptions {
    /// 既定値のオプションです。
    /// Tùy chọn mặc định.
    pub fn new(source: SourceStatus) -> Self {
        Self {
            source,
            preset: None,
            ipc_timeout: DEFAULT_IPC_TIMEOUT,
            with_bridge: true,
        }
    }

    /// 設定プリセットを指定します。
    /// Chỉ định preset cấu hình.
    pub fn preset(mut self, preset: impl FnOnce(&mut AppConfig) + 'static) -> Self {
        self.preset = Some(Box::new(preset));
        self
    }

    /// IPC タイムアウトを指定します。
    /// Chỉ định thời gian chờ IPC.
    pub fn ipc_timeout(mut self, timeout: Duration) -> Self {
        self.ipc_timeout = timeout;
        self
    }

    /// モックブリッジを起動するか指定します。
    /// Chỉ định có khởi động bridge giả lập hay không.
    pub fn with_bridge(mut self, with_bridge: bool) -> Self {
        self.with_bridge = with_bridge;
        self
    }
}

/// アプリ状態と設定ストアを保持するテストハーネスです。
/// Harness giữ trạng thái ứng dụng và kho cấu hình cho kiểm thử.
pub struct Harness {
    _serial: std::sync::MutexGuard<'static, ()>,
    pub _dir: tempfile::TempDir,
    pub _server: Option<ConfigIpcServer>,
    pub paths: ConfigPaths,
    pub store: ConfigStore,
    pub platform: Arc<MockPlatform>,
    pub channel: Arc<ConfigChannel>,
}

impl Harness {
    /// テストアプリをインストールし、初期ウィンドウを開きます。
    /// Cài đặt ứng dụng thử nghiệm và mở cửa sổ đầu tiên.
    pub fn new(cx: &mut TestAppContext, options: HarnessOptions) -> Self {
        static SERIAL: Mutex<()> = Mutex::new(());
        let serial = SERIAL.lock().unwrap_or_else(|error| error.into_inner());
        cx.update(ukeyrs_ui::init);
        let dir = tempfile::tempdir().expect("tempdir");
        let paths = ConfigPaths::from_dir(dir.path().join("profile"));
        let store = ConfigStore::new(paths.clone());
        let loaded = if let Some(preset) = options.preset {
            store
                .update(0, |config| {
                    preset(config);
                    Ok(())
                })
                .expect("preset config")
        } else {
            store.load().expect("load default").config
        };
        let channel = Arc::new(ConfigChannel::new(loaded));
        let server = options.with_bridge.then(|| {
            ConfigIpcServer::start(paths.ipc_endpoint(), Arc::clone(&channel)).expect("server")
        });
        let platform = Arc::new(MockPlatform::new(options.source));
        let platform_dyn: Arc<dyn PlatformHost> = platform.clone();
        let paths_for_install = paths.clone();
        cx.update(|cx| {
            AppState::install(
                cx,
                AppStateInit {
                    paths: paths_for_install,
                    platform: platform_dyn,
                    ipc_timeout: options.ipc_timeout,
                    instance_guard: None,
                },
            )
            .expect("install state");
            app::open_initial_window(cx);
        });
        cx.run_until_parked();
        Self {
            _serial: serial,
            _dir: dir,
            _server: server,
            paths,
            store,
            platform,
            channel,
        }
    }

    /// 指定種別のウィンドウハンドルを返します。
    /// Trả về handle cửa sổ theo loại chỉ định.
    pub fn entry(&self, cx: &mut TestAppContext, kind: WindowKind) -> AnyWindowHandle {
        cx.update(|cx| {
            AppState::window_entry(cx, kind)
                .expect("window open")
                .window
        })
    }

    /// Mở cửa sổ Cài đặt tại mục chỉ định.
    /// Mở cửa sổ Cài đặt tại mục được chọn.
    pub fn open_settings(
        &self,
        cx: &mut TestAppContext,
        section: ukeyrs_ui::routes::SettingsSection,
    ) {
        cx.update(|cx| app::open_settings(cx, section));
        cx.run_until_parked();
    }

    /// 指定種別のウィンドウ用テストコンテキストを返します。
    /// Trả về ngữ cảnh kiểm thử cho cửa sổ theo loại.
    pub fn visual(&self, cx: &mut TestAppContext, kind: WindowKind) -> VisualTestContext {
        VisualTestContext::from_window(self.entry(cx, kind), cx)
    }
}

/// ウィンドウ内のテキストをすべて取り出します。
/// Lấy toàn bộ văn bản trong cửa sổ.
pub fn window_texts(vcx: &mut VisualTestContext) -> Vec<String> {
    vcx.update(|window, cx| {
        window.render_frame(cx);
        gpui_kit::base::test_support::texts(window)
            .into_iter()
            .map(|text| text.text().to_string())
            .collect()
    })
}

/// テキスト一覧に完全一致の断片が含まれるか判定します。
/// Kiểm tra danh sách văn bản có chứa đúng đoạn khớp hoàn toàn hay không.
pub fn texts_contain(texts: &[String], needle: &str) -> bool {
    texts
        .iter()
        .any(|text| text == needle || text.contains(needle))
}

/// ブリッジ同期が Applied/Failed に確定するまで待ちます。
/// Chờ trạng thái đồng bộ bridge chuyển sang Applied/Failed.
pub fn wait_for_sync(cx: &mut TestAppContext) -> BridgeSyncState {
    let deadline = Instant::now() + Duration::from_secs(3);
    loop {
        cx.run_until_parked();
        let sync = cx.update(|cx| state(cx).bridge_sync.clone());
        if matches!(
            sync,
            BridgeSyncState::Applied(_) | BridgeSyncState::Failed { .. }
        ) {
            return sync;
        }
        if Instant::now() >= deadline {
            return sync;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// 設定変更がブリッジへ ACK されるまで待ち、最終 revision を返します。
/// Chờ thay đổi cấu hình được bridge ACK và trả về bản sửa đổi cuối.
pub fn wait_for_applied(cx: &mut TestAppContext) -> u64 {
    let sync = wait_for_sync(cx);
    match sync {
        BridgeSyncState::Applied(revision) => revision,
        other => panic!("expected Applied bridge sync, got {other:?}"),
    }
}

/// 現在の設定 revision を返します。
/// Trả về bản sửa đổi cấu hình hiện tại.
pub fn current_revision(cx: &mut TestAppContext) -> u64 {
    cx.update(|cx| state(cx).config.revision)
}
