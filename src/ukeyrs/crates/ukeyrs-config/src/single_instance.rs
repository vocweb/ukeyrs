//! 単一インスタンスのロックと既存ウィンドウ起動シグナルです。
//! Khóa một phiên bản và tín hiệu đánh thức cửa sổ đang chạy.

use std::fs;
use std::io;
use std::path::PathBuf;

use notify::{RecommendedWatcher, RecursiveMode, Watcher};

use crate::fs_security::{open_lock_file, try_lock_exclusive};
use crate::paths::ConfigPaths;

/// 単一インスタンスロックのファイル名です。
/// Tên tệp khóa một phiên bản.
pub const INSTANCE_LOCK_FILE: &str = "app-instance.lock";
/// 既存インスタンスへ起動を伝えるシグナルファイル名です。
/// Tên tệp tín hiệu báo khởi động tới phiên bản đang chạy.
pub const ACTIVATE_SIGNAL_FILE: &str = "app-activate.signal";

/// 最初のインスタンスが保持する排他ロックです。
/// Khóa loại trừ do phiên bản đầu tiên giữ.
#[derive(Debug)]
pub struct SingleInstance {
    _file: fs::File,
}

impl SingleInstance {
    /// ロックを取得できたら `Some`、既存インスタンスがあれば `None` を返します。
    /// Trả `Some` khi giành được khóa, `None` khi đã có phiên bản khác.
    pub fn try_acquire(paths: &ConfigPaths) -> io::Result<Option<Self>> {
        paths.ensure_dir()?;
        let lock_path = paths.config_dir().join(INSTANCE_LOCK_FILE);
        let file = open_lock_file(&lock_path)?;
        if try_lock_exclusive(&file)? {
            Ok(Some(Self { _file: file }))
        } else {
            Ok(None)
        }
    }

    /// 既存インスタンスへウィンドウを前面へ出すシグナルを送ります。
    /// Gửi tín hiệu yêu cầu phiên bản đang chạy đưa cửa sổ lên trước.
    pub fn signal_existing(paths: &ConfigPaths) -> io::Result<()> {
        paths.ensure_dir()?;
        let signal = paths.config_dir().join(ACTIVATE_SIGNAL_FILE);
        let temporary = activate_temp_path(paths);
        if let Err(error) = fs::write(&temporary, format!("{}\n", std::process::id())) {
            let _ = fs::remove_file(&temporary);
            return Err(error);
        }
        if let Err(error) = fs::rename(&temporary, &signal) {
            let _ = fs::remove_file(&temporary);
            return Err(error);
        }
        Ok(())
    }

    /// シグナルファイルの変更を監視し、届いたらコールバックを呼びます。
    /// Theo dõi thay đổi tệp tín hiệu và gọi callback khi nhận được.
    pub fn watch_activation<F>(paths: &ConfigPaths, on_activate: F) -> io::Result<ActivationWatch>
    where
        F: Fn() + Send + 'static,
    {
        paths.ensure_dir()?;
        let watch_dir = paths.config_dir().to_path_buf();
        let watched_dir = watch_dir.clone();
        let signal_name = ACTIVATE_SIGNAL_FILE.to_string();
        let mut watcher =
            notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
                let Ok(event) = event else {
                    return;
                };
                if event.kind.is_access() || event.kind.is_other() {
                    return;
                }
                let matches_signal = event.paths.is_empty()
                    || event.paths.iter().any(|path| {
                        path.file_name().and_then(|name| name.to_str())
                            == Some(signal_name.as_str())
                            || path == &watched_dir
                    });
                if matches_signal {
                    on_activate();
                }
            })
            .map_err(io::Error::other)?;
        watcher
            .watch(&watch_dir, RecursiveMode::NonRecursive)
            .map_err(io::Error::other)?;
        Ok(ActivationWatch { _watcher: watcher })
    }
}

fn activate_temp_path(paths: &ConfigPaths) -> PathBuf {
    paths
        .config_dir()
        .join(format!(".activate.tmp.{}", std::process::id()))
}

/// 起動シグナル監視を破棄すると監視を停止します。
/// Bỏ đối tượng theo dõi tín hiệu khởi động sẽ dừng theo dõi.
pub struct ActivationWatch {
    _watcher: RecommendedWatcher,
}
