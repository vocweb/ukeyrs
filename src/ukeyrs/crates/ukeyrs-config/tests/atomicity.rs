//! 原子的保存・改訂番号 CAS・排他ロックのテストです。
//! Kiểm thử lưu nguyên tử, CAS theo bản sửa đổi và khóa loại trừ.

use std::sync::Arc;
use std::thread;

use ukeyrs_config::{ConfigError, ConfigPaths, ConfigStore, MacroEntry};

fn temp_store() -> (tempfile::TempDir, ConfigStore) {
    let dir = tempfile::tempdir().expect("tempdir");
    let paths = ConfigPaths::from_dir(dir.path().join("profile"));
    (dir, ConfigStore::new(paths))
}

#[test]
fn update_increments_revision_and_rejects_stale_expected_revision() {
    let (_dir, store) = temp_store();
    let first = store
        .update(0, |config| {
            config.onboarding_completed = true;
            Ok(())
        })
        .expect("first update");
    assert_eq!(first.revision, 1);

    let error = store
        .update(0, |config| {
            config.onboarding_completed = false;
            Ok(())
        })
        .expect_err("stale expected revision must fail");
    match error {
        ConfigError::RevisionConflict { expected, actual } => {
            assert_eq!(expected, 0);
            assert_eq!(actual, 1);
        }
        other => panic!("unexpected error: {other:?}"),
    }
    let loaded = store.load().unwrap().config;
    assert_eq!(loaded.revision, 1);
    assert!(loaded.onboarding_completed);

    let second = store
        .update(1, |config| {
            config.onboarding_completed = false;
            Ok(())
        })
        .unwrap();
    assert_eq!(second.revision, 2);
    assert!(!second.onboarding_completed);
}

#[test]
fn failed_mutation_does_not_write_or_bump_revision() {
    let (_dir, store) = temp_store();
    store
        .update(0, |config| {
            config.flexible_marks = true;
            Ok(())
        })
        .unwrap();
    let error = store
        .update(1, |config| {
            config.macros.entries.push(MacroEntry {
                abbreviation: String::new(),
                replacement: "x".into(),
            });
            Ok(())
        })
        .expect_err("invalid config must be rejected");
    assert!(matches!(error, ConfigError::Schema(_)));
    let loaded = store.load().unwrap();
    assert_eq!(loaded.config.revision, 1);
    assert!(loaded.config.macros.entries.is_empty());
}

#[test]
fn writes_leave_no_temporary_files_and_create_directory() {
    let (_dir, store) = temp_store();
    store
        .update(0, |config| {
            config.ui_language = ukeyrs_config::Language::En;
            Ok(())
        })
        .unwrap();
    let mut names: Vec<String> = std::fs::read_dir(store.paths().config_dir())
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, vec!["config.json", "config.lock"]);
}

#[test]
fn concurrent_writers_never_lose_an_update() {
    let (_dir, store) = temp_store();
    let store = Arc::new(store);
    let threads = 4;
    let iterations = 25;
    let mut handles = Vec::new();
    for thread_index in 0..threads {
        let store = Arc::clone(&store);
        handles.push(thread::spawn(move || {
            for iteration in 0..iterations {
                let abbreviation = format!("t{thread_index}-{iteration}");
                loop {
                    let expected = store.load().expect("load revision").config.revision;
                    match store.update(expected, |config| {
                        config.macros.entries.push(MacroEntry {
                            abbreviation: abbreviation.clone(),
                            replacement: "ok".into(),
                        });
                        Ok(())
                    }) {
                        Ok(_) => break,
                        Err(ConfigError::RevisionConflict { .. }) => continue,
                        Err(other) => panic!("unexpected update error: {other:?}"),
                    }
                }
            }
        }));
    }
    for handle in handles {
        handle.join().expect("writer thread");
    }
    let loaded = store.load().unwrap().config;
    assert_eq!(loaded.revision, (threads * iterations) as u64);
    assert_eq!(loaded.macros.entries.len(), threads * iterations);
    let mut abbreviations: Vec<String> = loaded
        .macros
        .entries
        .iter()
        .map(|entry| entry.abbreviation.clone())
        .collect();
    abbreviations.sort();
    abbreviations.dedup();
    assert_eq!(abbreviations.len(), threads * iterations);
}

#[test]
fn concurrent_updates_serialize_to_monotonic_revisions() {
    let (_dir, store) = temp_store();
    let mut handles = Vec::new();
    for index in 0..8_u8 {
        let store = store.clone();
        handles.push(thread::spawn(move || {
            let mut applied = Vec::new();
            for _ in 0..10 {
                let expected = store.load().unwrap().config.revision;
                match store.update(expected, |config| {
                    config.tone_style = if index % 2 == 0 {
                        ukeyrs_config::ToneStyle::Modern
                    } else {
                        ukeyrs_config::ToneStyle::Classic
                    };
                    Ok(())
                }) {
                    Ok(config) => applied.push(config.revision),
                    Err(ConfigError::RevisionConflict { .. }) => {}
                    Err(other) => panic!("unexpected error: {other:?}"),
                }
            }
            applied
        }));
    }
    let mut all = Vec::new();
    for handle in handles {
        all.extend(handle.join().unwrap());
    }
    let final_revision = store.load().unwrap().config.revision;
    assert!(final_revision >= 1);
    all.sort_unstable();
    all.dedup();
    for revision in &all {
        assert!(*revision <= final_revision);
    }
}
