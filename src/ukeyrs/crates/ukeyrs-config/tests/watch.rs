//! 監視フォールバックと改訂ゲートのテストです。
//! Kiểm thử theo dõi dự phòng và cổng bản sửa đổi.

use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use ukeyrs_config::{
    ConfigPaths, ConfigStore, ConfigWarning, ConfigWatch, InputMode, LoadOutcome, RevisionGate,
};

#[test]
fn revision_gate_accepts_only_strictly_newer_revisions() {
    let gate = RevisionGate::new(3);
    assert!(!gate.accept(3));
    assert!(!gate.accept(2));
    assert!(gate.accept(4));
    assert_eq!(gate.last(), 4);
    assert!(!gate.accept(4));
    assert!(gate.accept(5));
    gate.reset(0);
    assert_eq!(gate.last(), 0);
    assert!(gate.accept(1));
}

#[test]
fn watcher_delivers_new_config_and_filters_duplicates() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(ConfigPaths::from_dir(dir.path().join("profile")));
    let initial = store
        .update(0, |config| {
            config.onboarding_completed = true;
            Ok(())
        })
        .unwrap();
    let gate = Arc::new(RevisionGate::new(initial.revision));
    let (sender, receiver) = mpsc::channel::<LoadOutcome>();
    let watch = ConfigWatch::start(store.clone(), Arc::clone(&gate), move |outcome| {
        let _ = sender.send(outcome);
    })
    .expect("start watcher");

    let second = store
        .update(initial.revision, |config| {
            config.mode = InputMode::Direct;
            Ok(())
        })
        .unwrap();
    let mut delivered = Vec::new();
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < deadline
        && delivered
            .last()
            .map(|config: &ukeyrs_config::AppConfig| config.revision)
            != Some(second.revision)
    {
        match receiver.recv_timeout(Duration::from_millis(250)) {
            Ok(outcome) => delivered.push(outcome.config),
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(error) => panic!("watcher channel closed: {error:?}"),
        }
    }
    assert_eq!(
        delivered.last().map(|config| config.revision),
        Some(second.revision)
    );
    for window in delivered.windows(2) {
        assert!(window[1].revision > window[0].revision);
    }
    let last = delivered.last().unwrap();
    assert_eq!(last.mode, InputMode::Direct);

    drop(watch);
    assert!(receiver.recv_timeout(Duration::from_millis(300)).is_err());
}

#[test]
fn watcher_quarantines_corrupt_file_and_accepts_recovery_then_new_revision() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(ConfigPaths::from_dir(dir.path().join("profile")));
    let initial = store
        .update(0, |config| {
            config.onboarding_completed = true;
            Ok(())
        })
        .unwrap();
    let gate = Arc::new(RevisionGate::new(initial.revision));
    let (sender, receiver) = mpsc::channel::<LoadOutcome>();
    let watch = ConfigWatch::start(store.clone(), Arc::clone(&gate), move |outcome| {
        let _ = sender.send(outcome);
    })
    .expect("start watcher");

    std::fs::write(store.paths().config_file(), b"corrupted").unwrap();
    let recovered = receiver
        .recv_timeout(Duration::from_secs(5))
        .expect("corrupt recovery event");
    assert!(matches!(
        recovered.warning,
        Some(ConfigWarning::CorruptFileQuarantined { .. })
    ));
    assert_eq!(recovered.config.revision, 0);
    assert_eq!(gate.last(), 0);

    let rebuilt = store
        .update(0, |config| {
            config.onboarding_completed = true;
            Ok(())
        })
        .unwrap();
    let mut last = None;
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        match receiver.recv_timeout(Duration::from_millis(250)) {
            Ok(outcome) => {
                if outcome.config.revision == rebuilt.revision {
                    last = Some(outcome);
                    break;
                }
            }
            Err(mpsc::RecvTimeoutError::Timeout) => continue,
            Err(error) => panic!("watcher channel closed: {error:?}"),
        }
    }
    assert_eq!(
        last.expect("new revision after recovery").config.revision,
        rebuilt.revision
    );
    drop(watch);
}

#[cfg(unix)]
#[test]
fn watcher_survives_deletion_of_the_config_directory() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::new(ConfigPaths::from_dir(dir.path().join("profile")));
    let (sender, receiver) = mpsc::channel();
    let _watch = ConfigWatch::start(store.clone(), Arc::new(RevisionGate::new(1)), move |new| {
        let _ = sender.send(new.config.revision);
    })
    .unwrap();
    std::fs::rename(store.paths().config_dir(), dir.path().join("moved")).unwrap();
    std::thread::sleep(Duration::from_millis(300));
    for revision in 0..3 {
        store.update(revision, |_| Ok(())).unwrap();
    }
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    while receiver
        .recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()))
        .expect("update after the directory was recreated")
        != 3
    {}
}
