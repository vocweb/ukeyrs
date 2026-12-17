//! 旧スキーマ移行・破損退避のテストです。
//! Kiểm thử di trú lược đồ cũ và cách ly tệp hỏng.

use ukeyrs_config::{
    AppConfig, ConfigPaths, ConfigStore, ConfigWarning, InputMode, Language, ToneStyle,
    TypingMethod,
};

fn temp_store() -> (tempfile::TempDir, ConfigStore) {
    let dir = tempfile::tempdir().expect("tempdir");
    let paths = ConfigPaths::from_dir(dir.path().join("profile"));
    (dir, ConfigStore::new(paths))
}

#[test]
fn legacy_v0_document_migrates_with_defaults() {
    let (_dir, store) = temp_store();
    store.paths().ensure_dir().unwrap();
    std::fs::write(
        store.paths().config_file(),
        br#"{"schema_version":0,"lang":"en","method":"vni","onboarding":{"completed":true}}"#,
    )
    .unwrap();

    let loaded = store.load().expect("migrating load");
    assert_eq!(loaded.warning, Some(ConfigWarning::Migrated { from: 0 }));
    assert_eq!(loaded.config.schema_version, 1);
    assert_eq!(loaded.config.ui_language, Language::En);
    assert_eq!(loaded.config.typing_method, TypingMethod::Vni);
    assert!(loaded.config.onboarding_completed);
    assert_eq!(loaded.config.tone_style, ToneStyle::Modern);
    assert_eq!(loaded.config.mode, InputMode::Vietnamese);
    assert_eq!(loaded.config.revision, 0);

    let updated = store
        .update(0, |config| {
            config.mode = InputMode::Direct;
            Ok(())
        })
        .unwrap();
    assert_eq!(updated.schema_version, 1);
    assert_eq!(updated.revision, 1);
    assert_eq!(updated.ui_language, Language::En);
    assert_eq!(updated.typing_method, TypingMethod::Vni);
    assert_eq!(updated.mode, InputMode::Direct);
    let reloaded = store.load().unwrap();
    assert!(reloaded.warning.is_none());
    assert_eq!(reloaded.config, updated);
}

#[test]
fn future_schema_is_preserved_in_quarantine_and_defaults_are_used() {
    let (_dir, store) = temp_store();
    store.paths().ensure_dir().unwrap();
    let original = br#"{"schema_version":99,"revision":7,"ui_language":"vi"}"#;
    std::fs::write(store.paths().config_file(), original).unwrap();

    let loaded = store.load().expect("safe load");
    assert_eq!(loaded.config, AppConfig::default());
    let Some(ConfigWarning::CorruptFileQuarantined { backup_path }) = loaded.warning else {
        panic!("expected quarantine warning");
    };
    assert_eq!(
        std::fs::read(&backup_path).unwrap(),
        original.to_vec(),
        "original bytes must be preserved"
    );
    assert!(!store.paths().config_file().exists());
    assert_eq!(store.load().unwrap().config, AppConfig::default());
}

#[test]
fn corrupt_json_is_quarantined_and_update_rebuilds_a_clean_file() {
    let (_dir, store) = temp_store();
    store.paths().ensure_dir().unwrap();
    let garbage = b"{not json at all\xff";
    std::fs::write(store.paths().config_file(), garbage).unwrap();

    let first = store.load().expect("corrupt load must not fail");
    assert_eq!(first.config, AppConfig::default());
    let Some(ConfigWarning::CorruptFileQuarantined { backup_path }) = first.warning else {
        panic!("expected quarantine warning");
    };
    assert_eq!(std::fs::read(&backup_path).unwrap(), garbage.to_vec());

    let updated = store
        .update(0, |config| {
            config.onboarding_completed = true;
            Ok(())
        })
        .unwrap();
    assert_eq!(updated.revision, 1);
    let second = store.load().unwrap();
    assert!(second.warning.is_none());
    assert_eq!(second.config, updated);
}

#[test]
fn repeated_corruption_uses_distinct_backup_names() {
    let (_dir, store) = temp_store();
    store.paths().ensure_dir().unwrap();
    std::fs::write(store.paths().config_file(), b"bad-1").unwrap();
    let first = store.load().unwrap();
    let Some(ConfigWarning::CorruptFileQuarantined {
        backup_path: first_backup,
    }) = first.warning
    else {
        panic!("expected first quarantine warning");
    };
    std::fs::write(store.paths().config_file(), b"bad-2").unwrap();
    let second = store.load().unwrap();
    let Some(ConfigWarning::CorruptFileQuarantined {
        backup_path: second_backup,
    }) = second.warning
    else {
        panic!("expected second quarantine warning");
    };
    assert_ne!(first_backup, second_backup);
    assert_eq!(std::fs::read(&first_backup).unwrap(), b"bad-1");
    assert_eq!(std::fs::read(&second_backup).unwrap(), b"bad-2");
}

#[test]
fn unknown_schema_field_is_rejected_and_preserved() {
    let (_dir, store) = temp_store();
    store.paths().ensure_dir().unwrap();
    let original = br#"{"schema_version":1,"revision":2,"typing_history":["toi yeu ban"]}"#;
    std::fs::write(store.paths().config_file(), original).unwrap();
    let loaded = store.load().unwrap();
    assert_eq!(loaded.config, AppConfig::default());
    let Some(ConfigWarning::CorruptFileQuarantined { backup_path }) = loaded.warning else {
        panic!("expected quarantine warning");
    };
    assert_eq!(std::fs::read(&backup_path).unwrap(), original.to_vec());
}
