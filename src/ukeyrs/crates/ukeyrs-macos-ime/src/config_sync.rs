//! 設定スナップショットを RAM に保持し、IPC 改訂番号と監視フォールバックを扱います。
//! Giữ ảnh chụp cấu hình trong RAM, xử lý bản sửa đổi IPC và theo dõi dự phòng.

use std::sync::{Arc, Mutex};

use ukeyrs_config::{
    AppConfig, ConfigChannel, ConfigError, ConfigIpcServer, ConfigPaths, ConfigStore,
    ConfigVersion, ConfigWatch, IpcError, RejectCode, RevisionGate,
};

use crate::BridgeError;

/// 設定同期の起動オプションです。
/// Tùy chọn khởi động đồng bộ cấu hình.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ConfigSyncOptions {
    /// IPC サーバーを待ち受けるか。
    /// Có lắng nghe máy chủ IPC hay không.
    pub start_ipc: bool,
    /// ファイル監視フォールバックを開始するか。
    /// Có bắt đầu theo dõi tệp dự phòng hay không.
    pub start_watch: bool,
}

impl Default for ConfigSyncOptions {
    fn default() -> Self {
        Self {
            start_ipc: true,
            start_watch: true,
        }
    }
}

/// 設定ストア・RAM チャネル・IPC・監視をまとめた実行時状態です。
/// Trạng thái chạy gồm kho cấu hình, kênh RAM, IPC và theo dõi.
pub struct ConfigRuntime {
    store: ConfigStore,
    channel: Arc<ConfigChannel>,
    ipc: Arc<Mutex<Option<ConfigIpcServer>>>,
    watch: Option<ConfigWatch>,
    cached: AppConfig,
    version: ConfigVersion,
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum LocalChannelUpdate {
    /// チャネルへ新しい改訂番号を適用しました。
    /// Đã áp dụng bản sửa đổi mới vào kênh.
    Applied,
    /// 監視経路が同じ改訂番号をすでに適用しています。
    /// Đường theo dõi đã áp dụng cùng bản sửa đổi.
    AlreadyCurrent,
    /// チャネルには別のより新しいスナップショットがあります。
    /// Kênh đang giữ ảnh chụp mới hơn.
    ChannelNewer(AppConfig),
    /// 設定値の検証などでチャネルが拒否しました。
    /// Kênh từ chối vì lý do xác thực hoặc dữ liệu.
    Rejected(RejectCode),
}

fn apply_local_to_channel(channel: &ConfigChannel, updated: &AppConfig) -> LocalChannelUpdate {
    match channel.apply(updated) {
        Ok(_) => LocalChannelUpdate::Applied,
        Err(RejectCode::StaleRevision) => {
            let snapshot = channel.snapshot();
            if snapshot == *updated {
                LocalChannelUpdate::AlreadyCurrent
            } else {
                LocalChannelUpdate::ChannelNewer(snapshot)
            }
        }
        Err(code) => LocalChannelUpdate::Rejected(code),
    }
}

impl ConfigRuntime {
    /// 設定を読み込み、IPC と監視フォールバックを開始します。
    /// Đọc cấu hình, bắt đầu IPC và theo dõi dự phòng.
    pub fn open(paths: ConfigPaths, options: ConfigSyncOptions) -> Result<Self, BridgeError> {
        let store = ConfigStore::new(paths.clone());
        let outcome = store.load()?;
        let cached = outcome.config;
        let channel = Arc::new(ConfigChannel::new(cached.clone()));
        let mut ipc = None;
        if options.start_ipc {
            match ConfigIpcServer::start(paths.ipc_endpoint(), Arc::clone(&channel)) {
                Ok(server) => ipc = Some(server),
                // 既に別プロセスがサーバーの場合は監視フォールバックで追従します。
                // Nếu tiến trình khác đã làm máy chủ thì theo dõi tệp dự phòng để bắt kịp.
                Err(IpcError::AlreadyRunning) => {}
                Err(error) => return Err(BridgeError::Ipc(error)),
            }
        }
        let ipc = Arc::new(Mutex::new(ipc));
        let mut watch = None;
        if options.start_watch {
            let gate = Arc::new(RevisionGate::new(cached.revision));
            let watch_channel = Arc::clone(&channel);
            let watch_ipc = Arc::clone(&ipc);
            let endpoint = paths.ipc_endpoint();
            // 監視はフォールバック経路であり、利用できなくても IPC で同期を継続します。
            // Theo dõi chỉ là đường dự phòng; không dùng được vẫn tiếp tục đồng bộ qua IPC.
            if let Ok(handle) = ConfigWatch::start(store.clone(), gate, move |outcome| {
                if !outcome.restarts_revisions() {
                    let _ = watch_channel.apply(&outcome.config);
                    return;
                }
                let _ = watch_channel.apply_recovered(&outcome.config);
                // ソケットは設定ディレクトリと一緒に消えるため、待ち受けを作り直します。
                // Socket mất cùng thư mục cấu hình nên phải lắng nghe lại.
                // 新しいディレクトリの設定が壊れていた場合は警告が置き換わるため、復旧時は常に作り直します。
                // Nếu cấu hình trong thư mục mới bị hỏng thì cảnh báo khác đi, nên lần phục hồi nào cũng lắng nghe lại.
                if options.start_ipc
                    && let Ok(mut server) = watch_ipc.lock()
                {
                    drop(server.take());
                    *server =
                        ConfigIpcServer::start(endpoint.clone(), Arc::clone(&watch_channel)).ok();
                }
            }) {
                watch = Some(handle);
            }
        }
        Ok(Self {
            store,
            channel,
            ipc,
            watch,
            version: ConfigVersion::initial(&cached),
            cached,
        })
    }

    /// RAM 上の最新設定を返します。改訂番号が変わった時だけスナップショットを複製します。
    /// Trả cấu hình mới nhất trong RAM; chỉ sao chép ảnh chụp khi bản sửa đổi đổi.
    pub fn refresh(&mut self) -> bool {
        let Some((version, config)) = self.channel.changed_since(self.version) else {
            return false;
        };
        self.version = version;
        self.cached = config;
        true
    }

    /// 現在キャッシュ済みの設定の版を返します。
    /// Trả phiên bản của cấu hình đang cache.
    #[must_use]
    pub fn version(&self) -> ConfigVersion {
        self.version.at(self.cached.revision)
    }

    /// 現在キャッシュ済みの設定を返します。
    /// Trả cấu hình đang cache.
    #[must_use]
    pub fn current(&self) -> &AppConfig {
        &self.cached
    }

    /// RAM チャネルの改訂番号を返します。
    /// Trả bản sửa đổi của kênh RAM.
    #[must_use]
    pub fn channel_revision(&self) -> u64 {
        self.channel.revision()
    }

    /// ローカル設定変更を原子的に保存し、RAM チャネルとキャッシュへ反映します。
    /// Ghi nguyên tử thay đổi cấu hình cục bộ rồi áp dụng vào kênh RAM và cache.
    pub fn update_config<F>(&mut self, mut mutate: F) -> Result<AppConfig, BridgeError>
    where
        F: FnMut(&mut AppConfig),
    {
        self.refresh();
        let mut attempts = 0_u8;
        loop {
            attempts += 1;
            let base_revision = self.cached.revision;
            match self.store.update(base_revision, |config| {
                mutate(config);
                Ok(())
            }) {
                Ok(updated) => match apply_local_to_channel(&self.channel, &updated) {
                    LocalChannelUpdate::Applied | LocalChannelUpdate::AlreadyCurrent => {
                        self.cached = updated.clone();
                        return Ok(updated);
                    }
                    LocalChannelUpdate::ChannelNewer(snapshot) => {
                        // 並行書き込みでチャネルが先に進んでいる場合は、古いスナップショットで上書きしません。
                        // Kênh đã tiến trước do ghi song song thì không ghi đè bằng ảnh chụp cũ.
                        self.cached = snapshot;
                        if attempts >= 3 {
                            return Err(BridgeError::Config(ConfigError::RevisionConflict {
                                expected: base_revision,
                                actual: self.cached.revision,
                            }));
                        }
                    }
                    LocalChannelUpdate::Rejected(code) => {
                        return Err(BridgeError::ConfigRejected(code));
                    }
                },
                Err(ConfigError::RevisionConflict { .. }) => {
                    let error = ConfigError::RevisionConflict {
                        expected: base_revision,
                        actual: self.store.load().map(|o| o.config.revision).unwrap_or(0),
                    };
                    self.reload_from_store()?;
                    if attempts >= 3 {
                        return Err(BridgeError::Config(error));
                    }
                }
                Err(error) => return Err(BridgeError::Config(error)),
            }
        }
    }

    fn reload_from_store(&mut self) -> Result<(), BridgeError> {
        let outcome = self.store.load()?;
        let recovered = outcome.restarts_revisions();
        let result = if recovered {
            self.channel.apply_recovered(&outcome.config)
        } else {
            self.channel.apply(&outcome.config)
        };
        match result {
            Ok(_) => {
                self.cached = outcome.config;
            }
            Err(RejectCode::StaleRevision) => {
                // RAM チャネルの方が新しい場合は、そちらを基準に次の試行へ進みます。
                // Nếu kênh RAM mới hơn thì lấy đó làm mốc cho lần thử tiếp theo.
                self.cached = self.channel.snapshot();
            }
            Err(code) => return Err(BridgeError::ConfigRejected(code)),
        }
        Ok(())
    }

    fn stop(&mut self) {
        // 監視は IPC を作り直すことがあるため、先に止めます。
        // Bộ theo dõi có thể tạo lại IPC nên phải dừng trước.
        let _ = self.watch.take();
        let server = self.ipc.lock().ok().and_then(|mut ipc| ipc.take());
        if let Some(server) = server {
            server.shutdown();
        }
    }

    /// IPC と監視を停止し、RAM チャネルを破棄します。
    /// Dừng IPC và theo dõi rồi hủy kênh RAM.
    pub fn shutdown(mut self) {
        self.stop();
    }
}

impl Drop for ConfigRuntime {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ukeyrs_config::InputMode;

    #[test]
    fn local_update_never_overwrites_newer_channel_snapshot() {
        let initial = AppConfig::default();
        let channel = ConfigChannel::new(initial.clone());
        let newer = AppConfig {
            revision: 5,
            mode: InputMode::Direct,
            ..initial.clone()
        };
        channel.apply(&newer).expect("apply newer");
        let stale = AppConfig {
            revision: 3,
            ..initial
        };
        let outcome = apply_local_to_channel(&channel, &stale);
        assert!(
            matches!(&outcome, LocalChannelUpdate::ChannelNewer(snapshot) if snapshot.revision == 5),
            "unexpected outcome: {outcome:?}"
        );
        assert_eq!(channel.revision(), 5);
        assert_eq!(channel.snapshot().mode, InputMode::Direct);
    }

    #[test]
    fn local_update_accepts_equal_revision_already_applied_by_watcher() {
        let initial = AppConfig::default();
        let channel = ConfigChannel::new(initial.clone());
        let updated = AppConfig {
            revision: 1,
            mode: InputMode::Direct,
            ..initial
        };
        channel.apply(&updated).expect("apply updated");
        assert_eq!(
            apply_local_to_channel(&channel, &updated),
            LocalChannelUpdate::AlreadyCurrent
        );
    }

    #[test]
    fn local_update_applies_monotonically() {
        let initial = AppConfig::default();
        let channel = ConfigChannel::new(initial.clone());
        let updated = AppConfig {
            revision: 1,
            mode: InputMode::Direct,
            ..initial
        };
        assert_eq!(
            apply_local_to_channel(&channel, &updated),
            LocalChannelUpdate::Applied
        );
        assert_eq!(channel.revision(), 1);
        assert_eq!(channel.snapshot().mode, InputMode::Direct);
    }
}
