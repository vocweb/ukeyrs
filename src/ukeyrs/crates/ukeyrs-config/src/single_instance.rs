//! 単一インスタンスのロックと既存ウィンドウ起動シグナルです。
//! Khóa một phiên bản và tín hiệu đánh thức cửa sổ đang chạy.

use std::fs;
use std::io;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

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
        Self::signal_existing_target(paths, "main")
    }

    /// 既存インスタンスへ開く対象を指定したシグナルを送ります。
    /// Gửi tín hiệu chỉ định cửa sổ cần mở tới phiên bản đang chạy.
    pub fn signal_existing_target(paths: &ConfigPaths, target: &str) -> io::Result<()> {
        if target.is_empty()
            || target.len() > 32
            || !target
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "invalid activation target",
            ));
        }
        paths.ensure_dir()?;
        let signal = paths.config_dir().join(ACTIVATE_SIGNAL_FILE);
        let temporary = activate_temp_path(paths);
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_nanos())
            .unwrap_or(0);
        if let Err(error) = fs::write(
            &temporary,
            format!("{target}\n{}-{nonce}\n", std::process::id()),
        ) {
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
        Self::watch_activation_with_target(paths, move |_target| on_activate())
    }

    /// シグナルファイルの変更を監視し、対象文字列をコールバックへ渡します。
    /// Theo dõi thay đổi tệp tín hiệu và truyền chuỗi đích tới callback.
    pub fn watch_activation_with_target<F>(
        paths: &ConfigPaths,
        on_target: F,
    ) -> io::Result<ActivationWatch>
    where
        F: Fn(Option<String>) + Send + 'static,
    {
        paths.ensure_dir()?;
        let watch_dir = paths.config_dir().to_path_buf();
        let watched_dir = watch_dir.clone();
        let signal_name = ACTIVATE_SIGNAL_FILE.to_string();
        let signal_path = paths.config_dir().join(ACTIVATE_SIGNAL_FILE);
        let mut last_content = String::new();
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
                    let content = fs::read_to_string(&signal_path).unwrap_or_default();
                    if content.is_empty() || content == last_content {
                        return;
                    }
                    last_content = content.clone();
                    let target = content
                        .lines()
                        .next()
                        .map(str::trim)
                        .filter(|text| !text.is_empty())
                        .map(str::to_string);
                    on_target(target);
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
