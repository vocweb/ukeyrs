//! 単一インスタンスロックと起動シグナルのテストです。
//! Kiểm thử khóa một phiên bản và tín hiệu khởi động.

use std::sync::mpsc;
use std::time::Duration;

use ukeyrs_config::{ConfigPaths, SingleInstance};

/// fork から exec までの間、子プロセスは開いているロックの複製を持ち、解放の確認が失敗します。
/// Từ fork tới exec, tiến trình con còn giữ bản sao của khóa đang mở nên ca kiểm tra nhả khóa có thể thất bại.
static FORK_GUARD: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn paths_for(dir: &std::path::Path) -> ConfigPaths {
    ConfigPaths::from_dir(dir.join("profile"))
}

#[test]
fn second_acquire_fails_while_first_holds_lock_and_succeeds_after_drop() {
    let _fork = FORK_GUARD.lock().unwrap_or_else(|error| error.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let paths = paths_for(dir.path());
    let first = SingleInstance::try_acquire(&paths)
        .expect("acquire")
        .expect("first instance lock");
    let second = SingleInstance::try_acquire(&paths).expect("second attempt");
    assert!(second.is_none(), "second instance must not acquire lock");
    drop(first);
    let third = SingleInstance::try_acquire(&paths)
        .expect("third attempt")
        .expect("lock released after drop");
    drop(third);
}

#[test]
fn signal_existing_wakes_activation_watcher() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths_for(dir.path());
    let _guard = SingleInstance::try_acquire(&paths).unwrap().unwrap();
    let (sender, receiver) = mpsc::channel::<()>();
    let watch = SingleInstance::watch_activation(&paths, move || {
        let _ = sender.send(());
    })
    .expect("watch activation");

    SingleInstance::signal_existing(&paths).expect("signal existing");
    receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("activation signal delivered");

    SingleInstance::signal_existing(&paths).expect("second signal");
    receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("second activation signal delivered");
    drop(watch);
}

const MULTI_PROCESS_ENV: &str = "UKEYRS_SINGLE_INSTANCE_CHILD";
const MULTI_PROCESS_DIR: &str = "UKEYRS_SINGLE_INSTANCE_DIR";

#[test]
fn second_process_signals_first_and_exits() {
    if std::env::var(MULTI_PROCESS_ENV).as_deref() == Ok("second") {
        let dir = std::env::var(MULTI_PROCESS_DIR).expect("child dir");
        let paths = ConfigPaths::from_dir(dir);
        let acquired = SingleInstance::try_acquire(&paths).expect("child try_acquire");
        assert!(
            acquired.is_none(),
            "second process must not acquire instance lock"
        );
        SingleInstance::signal_existing(&paths).expect("child signal_existing");
        return;
    }

    let _fork = FORK_GUARD.lock().unwrap_or_else(|error| error.into_inner());
    let dir = tempfile::tempdir().unwrap();
    let profile = dir.path().join("profile");
    let paths = ConfigPaths::from_dir(profile.clone());
    let _guard = SingleInstance::try_acquire(&paths).unwrap().unwrap();
    let (sender, receiver) = mpsc::channel::<()>();
    let _watch = SingleInstance::watch_activation(&paths, move || {
        let _ = sender.send(());
    })
    .unwrap();

    let exe = std::env::current_exe().expect("test binary");
    let status = std::process::Command::new(exe)
        .args([
            "--exact",
            "second_process_signals_first_and_exits",
            "--nocapture",
        ])
        .env(MULTI_PROCESS_ENV, "second")
        .env(MULTI_PROCESS_DIR, &profile)
        .status()
        .expect("spawn second process");
    assert!(status.success(), "second process must exit cleanly");
    receiver
        .recv_timeout(Duration::from_secs(10))
        .expect("first instance received activation signal from second process");
}

#[test]
fn signal_target_delivers_validated_target_and_rejects_invalid() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths_for(dir.path());
    let _guard = SingleInstance::try_acquire(&paths).unwrap().unwrap();
    let (sender, receiver) = mpsc::channel::<Option<String>>();
    let watch = SingleInstance::watch_activation_with_target(&paths, move |target| {
        let _ = sender.send(target);
    })
    .expect("watch target");

    SingleInstance::signal_existing_target(&paths, "settings").expect("signal settings");
    assert_eq!(
        receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("target"),
        Some("settings".to_string())
    );
    SingleInstance::signal_existing(&paths).expect("signal default");
    assert_eq!(
        receiver
            .recv_timeout(Duration::from_secs(5))
            .expect("default target"),
        Some("main".to_string())
    );
    let invalid = SingleInstance::signal_existing_target(&paths, "../bad");
    assert!(invalid.is_err());
    drop(watch);
}

#[test]
fn only_signals_written_after_the_watch_started_are_delivered() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths_for(dir.path());
    SingleInstance::signal_existing_target(&paths, "settings").unwrap();
    let _guard = SingleInstance::try_acquire(&paths).unwrap().unwrap();
    let (sender, receiver) = mpsc::channel();
    let _watch = SingleInstance::watch_activation_with_target(&paths, move |target| {
        let _ = sender.send(target);
    })
    .unwrap();
    for _ in 0..3 {
        ukeyrs_config::ConfigStore::new(paths.clone())
            .load()
            .unwrap();
        std::fs::write(paths.config_dir().join("config.json"), "{}").unwrap();
        std::fs::remove_file(paths.config_dir().join("config.json")).unwrap();
    }
    assert!(receiver.recv_timeout(Duration::from_millis(500)).is_err());
    SingleInstance::signal_existing_target(&paths, "settings").unwrap();
    let target = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(target.as_deref(), Some("settings"));
}

#[test]
fn a_signal_sent_while_the_first_instance_starts_is_not_lost() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths_for(dir.path());
    let _guard = SingleInstance::try_acquire(&paths).unwrap().unwrap();
    SingleInstance::signal_existing_target(&paths, "settings").unwrap();
    let (sender, receiver) = mpsc::channel();
    let _watch = SingleInstance::watch_activation_with_target(&paths, move |target| {
        let _ = sender.send(target);
    })
    .unwrap();
    let target = receiver.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(target.as_deref(), Some("settings"));
}

#[cfg(unix)]
#[test]
fn signals_still_arrive_after_the_directory_was_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let paths = paths_for(dir.path());
    let (sender, receiver) = mpsc::channel();
    let _watch = SingleInstance::watch_activation(&paths, move || {
        let _ = sender.send(());
    })
    .unwrap();
    std::fs::rename(paths.config_dir(), dir.path().join("moved")).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    SingleInstance::signal_existing(&paths).unwrap();
    receiver.recv_timeout(Duration::from_secs(5)).unwrap();
}
