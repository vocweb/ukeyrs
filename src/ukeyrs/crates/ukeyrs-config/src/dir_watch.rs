//! 設定ディレクトリの変更を専用スレッドで処理する監視です。
//! Theo dõi thư mục cấu hình và xử lý thay đổi trên luồng riêng.

use std::io;
use std::path::Path;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use notify::event::ModifyKind;
use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};

use crate::paths::ConfigPaths;

/// 再登録に失敗したときの再試行間隔です。通常時は待機だけでポーリングしません。
/// Khoảng chờ để đăng ký lại khi thất bại. Lúc bình thường chỉ chờ sự kiện, không thăm dò định kỳ.
const RETRY: Duration = Duration::from_secs(1);

enum Message {
    Changed,
    /// 監視中のディレクトリ自体が消えたか移動しました。
    /// Chính thư mục đang theo dõi đã bị xóa hoặc dời đi.
    Replaced,
    Stop,
}

/// 破棄すると監視を停止し、実行中のコールバックの終了を待ちます。DLL のアンロード後にコードが動くことを防ぎます。
/// Bỏ đối tượng này sẽ dừng theo dõi và chờ callback đang chạy kết thúc, để không còn mã nào chạy sau khi DLL bị gỡ.
pub(crate) struct DirWatch {
    sender: Sender<Message>,
    worker: Option<JoinHandle<()>>,
}

impl Drop for DirWatch {
    fn drop(&mut self) {
        let _ = self.sender.send(Message::Stop);
        // コールバック内で破棄された場合、自分自身は待てません。
        // Nếu bị bỏ ngay trong callback thì luồng không thể tự chờ chính nó.
        if let Some(worker) = self.worker.take()
            && worker.thread().id() != thread::current().id()
        {
            let _ = worker.join();
        }
    }
}

impl DirWatch {
    /// 変更のたびに `on_change` を呼びます。登録前の書き込みを逃さないよう、開始直後にも 1 回呼びます。引数はディレクトリが作り直されたかどうかです。
    /// Gọi `on_change` sau mỗi thay đổi, và một lần ngay khi bắt đầu để không bỏ sót lần ghi trước khi đăng ký xong. Tham số cho biết thư mục có vừa được tạo lại không.
    pub(crate) fn start(
        paths: ConfigPaths,
        mut on_change: impl FnMut(bool) + Send + 'static,
    ) -> io::Result<Self> {
        paths.ensure_dir()?;
        let (sender, receiver) = mpsc::channel();
        let mut watched = identity(paths.config_dir());
        let mut watcher = Some(register(&paths, sender.clone())?);
        let events = sender.clone();
        let worker = thread::Builder::new()
            .name("UKeyRs-watch".into())
            .spawn(move || {
                let mut replaced = false;
                loop {
                    on_change(std::mem::take(&mut replaced));
                    let message = if watcher.is_some() {
                        receiver.recv().unwrap_or(Message::Stop)
                    } else {
                        match receiver.recv_timeout(RETRY) {
                            Ok(message) => message,
                            Err(RecvTimeoutError::Timeout) => Message::Changed,
                            Err(RecvTimeoutError::Disconnected) => Message::Stop,
                        }
                    };
                    // 続けて届いた通知は 1 回の読み直しにまとめます。
                    // Gộp các thông báo liên tiếp thành một lần đọc lại.
                    for message in std::iter::once(message).chain(receiver.try_iter()) {
                        match message {
                            Message::Changed => {}
                            Message::Replaced => replaced = true,
                            Message::Stop => return,
                        }
                    }
                    // 監視はパスではなく実体に付くため、ディレクトリが消えて作り直されたら登録し直します。
                    // Theo dõi gắn với thư mục thật chứ không với đường dẫn, nên thư mục bị xóa rồi tạo lại phải đăng ký lại.
                    let current = identity(paths.config_dir());
                    replaced |= current.is_none() || current != watched;
                    if replaced || watcher.is_none() {
                        drop(watcher.take());
                        if paths.ensure_dir().is_ok() {
                            watched = identity(paths.config_dir());
                            watcher = register(&paths, events.clone()).ok();
                        }
                    }
                }
            })?;
        Ok(Self {
            sender,
            worker: Some(worker),
        })
    }
}

#[cfg(unix)]
fn identity(path: &Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    let metadata = std::fs::metadata(path).ok()?;
    Some((metadata.dev(), metadata.ino()))
}

/// Windows では安定した識別子を標準 API で得られないため、存在だけを確認します。
/// Trên Windows, API chuẩn không cho định danh ổn định nên chỉ kiểm tra thư mục còn tồn tại.
#[cfg(not(unix))]
fn identity(path: &Path) -> Option<(u64, u64)> {
    path.is_dir().then_some((0, 0))
}

fn register(paths: &ConfigPaths, sender: Sender<Message>) -> io::Result<RecommendedWatcher> {
    let lock_file = paths.lock_file();
    let directory = paths.config_dir().to_path_buf();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<notify::Event>| {
        // 設定の読み込みはロックファイルの権限を整えるため、それ自体に反応すると終わりなく読み直します。
        // Việc đọc cấu hình có chỉnh quyền tệp khóa, nên phản ứng với chính tệp đó sẽ đọc lại vô hạn.
        let Ok(event) = event else {
            return;
        };
        let moved = matches!(
            event.kind,
            EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(_))
        );
        // 親ディレクトリも監視する OS では、無関係な隣のファイルのイベントが届きます。
        // Trên hệ điều hành phải theo dõi cả thư mục cha, sự kiện của các tệp không liên quan cũng được gửi tới.
        let unrelated =
            !event.paths.is_empty() && !event.paths.iter().any(|path| path.starts_with(&directory));
        if unrelated {
            return;
        }
        if moved && event.paths.contains(&directory) {
            let _ = sender.send(Message::Replaced);
        } else if may_change_content(&event.kind)
            && (event.paths.is_empty()
                || event
                    .paths
                    .iter()
                    .any(|path| path.file_name() != lock_file.file_name()))
        {
            let _ = sender.send(Message::Changed);
        }
    })
    .map_err(io::Error::other)?;
    // kqueue の非再帰監視はディレクトリの変更だけを通知し、ファイルへの直接の上書きを見逃します。
    // Theo dõi không đệ quy của kqueue chỉ báo thay đổi thư mục, bỏ sót khi tệp bị ghi đè tại chỗ.
    let mode = if cfg!(target_os = "macos") {
        RecursiveMode::Recursive
    } else {
        RecursiveMode::NonRecursive
    };
    watcher
        .watch(paths.config_dir(), mode)
        .map_err(io::Error::other)?;
    // Windows は監視中のディレクトリ自体の名前変更を通知しません。親を監視できない環境でも通常の監視は続けます。
    // Windows không báo khi chính thư mục đang theo dõi bị đổi tên. Nếu không theo dõi được thư mục cha thì vẫn giữ bộ theo dõi chính.
    if cfg!(windows)
        && let Some(parent) = paths.config_dir().parent()
    {
        let _ = watcher.watch(parent, RecursiveMode::NonRecursive);
    }
    Ok(watcher)
}

/// 内容が変わり得るイベントかどうか。
/// Sự kiện có thể làm đổi nội dung hay không.
fn may_change_content(kind: &EventKind) -> bool {
    !kind.is_access()
        && !kind.is_other()
        && !matches!(kind, EventKind::Modify(ModifyKind::Metadata(_)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::ConfigStore;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn a_directory_recreated_at_once_is_still_watched() {
        for _ in 0..20 {
            let dir = tempfile::tempdir().unwrap();
            let paths = ConfigPaths::from_dir(dir.path().join("profile"));
            let (sender, receiver) = mpsc::channel();
            let probe = paths.config_dir().join("probe");
            let _watch = DirWatch::start(paths.clone(), move |_| {
                let _ = sender.send(probe.exists());
            })
            .unwrap();
            std::fs::rename(paths.config_dir(), dir.path().join("moved")).unwrap();
            paths.ensure_dir().unwrap();
            thread::sleep(Duration::from_millis(50));
            std::fs::write(paths.config_dir().join("probe"), "x").unwrap();
            while !receiver.recv_timeout(Duration::from_secs(5)).unwrap() {}
        }
    }

    #[test]
    fn no_callback_runs_after_drop_returns() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ConfigPaths::from_dir(dir.path().join("profile"));
        let (started, running) = mpsc::channel();
        let active = Arc::new(AtomicUsize::new(0));
        let inside = Arc::clone(&active);
        let watch = DirWatch::start(paths, move |_| {
            inside.fetch_add(1, Ordering::SeqCst);
            let _ = started.send(());
            thread::sleep(Duration::from_millis(100));
            inside.fetch_sub(1, Ordering::SeqCst);
        })
        .unwrap();
        running.recv().unwrap();
        drop(watch);
        assert_eq!(active.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn loading_from_the_callback_does_not_trigger_itself() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ConfigPaths::from_dir(dir.path().join("profile"));
        let store = ConfigStore::new(paths.clone());
        store.update(0, |_| Ok(())).unwrap();
        let calls = Arc::new(AtomicUsize::new(0));
        let (counter, loader) = (Arc::clone(&calls), store.clone());
        let _watch = DirWatch::start(paths, move |_| {
            counter.fetch_add(1, Ordering::SeqCst);
            let _ = loader.load();
        })
        .unwrap();
        store.update(1, |_| Ok(())).unwrap();
        thread::sleep(Duration::from_millis(500));
        let calls = calls.load(Ordering::SeqCst);
        assert!((2..=20).contains(&calls), "{calls} reloads");
    }
}
