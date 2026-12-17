//! ファイル変更監視によるフォールバック再読み込みです。
//! Đọc lại dự phòng bằng theo dõi thay đổi tệp.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use notify::{RecommendedWatcher, RecursiveMode, Watcher};

use crate::store::{ConfigError, ConfigStore, LoadOutcome};

/// 改訂番号が単調増加する場合だけ受け入れるゲートです。
/// Cổng chỉ chấp nhận khi bản sửa đổi tăng đơn điệu.
#[derive(Debug)]
pub struct RevisionGate {
    last: AtomicU64,
}

impl RevisionGate {
    /// 初期改訂番号でゲートを作ります。
    /// Tạo cổng với bản sửa đổi ban đầu.
    #[must_use]
    pub fn new(initial_revision: u64) -> Self {
        Self {
            last: AtomicU64::new(initial_revision),
        }
    }

    /// 最後に受け入れた改訂番号を返します。
    /// Trả về bản sửa đổi được chấp nhận gần nhất.
    #[must_use]
    pub fn last(&self) -> u64 {
        self.last.load(Ordering::Acquire)
    }

    /// 破損復旧後に基準改訂番号を設定し直します。
    /// Đặt lại bản sửa đổi mốc sau khi phục hồi tệp hỏng.
    pub fn reset(&self, revision: u64) {
        self.last.store(revision, Ordering::Release);
    }

    /// より新しい改訂番号だけを受け入れます。
    /// Chỉ chấp nhận bản sửa đổi mới hơn.
    pub fn accept(&self, revision: u64) -> bool {
        let mut current = self.last.load(Ordering::Acquire);
        loop {
            if revision <= current {
                return false;
            }
            match self.last.compare_exchange_weak(
                current,
                revision,
                Ordering::AcqRel,
                Ordering::Acquire,
            ) {
                Ok(_) => return true,
                Err(observed) => current = observed,
            }
        }
    }
}

/// 生きたファイル監視ハンドルで、破棄すると監視を停止します。
/// Handle theo dõi tệp đang sống, bị dừng khi bỏ đối tượng.
pub struct ConfigWatch {
    _watcher: RecommendedWatcher,
}

impl ConfigWatch {
    /// 設定ディレクトリの監視を開始し、より新しい設定だけを通知します。
    /// Bắt đầu theo dõi thư mục cấu hình và chỉ thông báo cấu hình mới hơn.
    pub fn start<F>(
        store: ConfigStore,
        gate: Arc<RevisionGate>,
        on_change: F,
    ) -> Result<Self, ConfigError>
    where
        F: Fn(LoadOutcome) + Send + 'static,
    {
        store.paths().ensure_dir()?;
        let watch_dir = store.paths().config_dir().to_path_buf();
        let watched_dir = watch_dir.clone();
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                let Ok(event) = event else {
                    return;
                };
                if event.kind.is_access() || event.kind.is_other() {
                    return;
                }
                // 監視ディレクトリ配下のイベント時だけ再読み込みします。
                // Chỉ đọc lại khi có sự kiện trong thư mục cấu hình được theo dõi.
                if !event.paths.is_empty()
                    && !event.paths.iter().any(|path| {
                        path.parent() == Some(watched_dir.as_path())
                            || path == &watched_dir
                            || path.starts_with(&watched_dir)
                    })
                {
                    return;
                }
                let Ok(outcome) = store.load() else {
                    return;
                };
                if matches!(
                    outcome.warning,
                    Some(crate::store::ConfigWarning::CorruptFileQuarantined { .. })
                ) {
                    gate.reset(outcome.config.revision);
                    on_change(outcome);
                } else if gate.accept(outcome.config.revision) {
                    on_change(outcome);
                }
            })
            .map_err(|error| ConfigError::Io(std::io::Error::other(error)))?;
        watcher
            .watch(&watch_dir, RecursiveMode::NonRecursive)
            .map_err(|error| ConfigError::Io(std::io::Error::other(error)))?;
        Ok(Self { _watcher: watcher })
    }
}
