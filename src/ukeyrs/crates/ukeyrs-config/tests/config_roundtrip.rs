//! 設定スキーマ・既定値・検証・パスの往復テストです。
//! Kiểm thử vòng lặp lược đồ cấu hình, mặc định, xác thực và đường dẫn.

use std::collections::BTreeSet;

use ukeyrs_config::{
    AppConfig, Charset, ConfigPaths, ConfigStore, DEFAULT_SHORTCUT_COMBO, InputMode, KeyCombo,
    Language, MAX_MACRO_ENTRIES, Modifiers, ShortcutConfig, ToneStyle, TypingMethod,
    parse_config_bytes,
};

fn temp_store() -> (tempfile::TempDir, ConfigStore) {
    let dir = tempfile::tempdir().expect("tempdir");
    let paths = ConfigPaths::from_dir(dir.path().join("profile"));
    (dir, ConfigStore::new(paths))
}

#[test]
fn default_config_has_safe_published_values() {
    let config = AppConfig::default();
    assert_eq!(config.schema_version, 1);
    assert_eq!(config.revision, 0);
    assert_eq!(config.ui_language, Language::Vi);
    assert_eq!(config.mode, InputMode::Vietnamese);
    assert_eq!(config.typing_method, TypingMethod::Telex);
    assert_eq!(config.tone_style, ToneStyle::Modern);
    assert!(config.flexible_marks);
    assert!(config.repeat_key_removes_mark);
    assert!(config.spell_check);
    assert!(!config.auto_restore);
    assert_eq!(config.charset, Charset::UnicodeNfc);
    assert!(config.shortcut.enabled);
    assert_eq!(config.shortcut.combo.canonical(), DEFAULT_SHORTCUT_COMBO);
    assert!(!config.macros.enabled);
    assert!(config.macros.entries.is_empty());
    assert!(!config.onboarding_completed);
    config.validate().expect("default config must validate");
}

#[test]
fn config_roundtrips_and_serializes_only_published_keys() {
    let (_dir, store) = temp_store();
    assert_eq!(store.load().unwrap().config, AppConfig::default());

    let saved = store
        .update(0, |config| {
            config.ui_language = Language::En;
            config.mode = InputMode::Direct;
            config.typing_method = TypingMethod::Vni;
            config.tone_style = ToneStyle::Classic;
            config.flexible_marks = false;
            config.repeat_key_removes_mark = false;
            config.charset = Charset::UnicodeNfc;
            config.shortcut = ShortcutConfig {
                enabled: false,
                combo: KeyCombo::parse("meta+shift+space").unwrap(),
            };
            config.macros.enabled = true;
            config.macros.entries.push(ukeyrs_config::MacroEntry {
                abbreviation: "vn".into(),
                replacement: "Việt Nam".into(),
            });
            config.onboarding_completed = true;
            Ok(())
        })
        .expect("update");
    assert_eq!(saved.revision, 1);

    let bytes = std::fs::read(store.paths().config_file()).expect("read saved config");
    let value: serde_json::Value = serde_json::from_slice(&bytes).expect("valid json");
    let top_keys: BTreeSet<&str> = value
        .as_object()
        .expect("object")
        .keys()
        .map(String::as_str)
        .collect();
    let expected: BTreeSet<&str> = [
        "schema_version",
        "revision",
        "ui_language",
        "mode",
        "typing_method",
        "tone_style",
        "flexible_marks",
        "repeat_key_removes_mark",
        "spell_check",
        "auto_restore",
        "charset",
        "shortcut",
        "macros",
        "custom_method",
        "onboarding_completed",
    ]
    .into_iter()
    .collect();
    assert_eq!(top_keys, expected);
    let shortcut_keys: BTreeSet<&str> = value["shortcut"]
        .as_object()
        .expect("shortcut object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(shortcut_keys, ["enabled", "combo"].into_iter().collect());
    assert_eq!(value["shortcut"]["combo"], "shift+meta+space");
    assert_eq!(value["schema_version"], 1);
    assert_eq!(value["revision"], 1);
    let text = String::from_utf8(bytes).expect("utf8");
    for forbidden in ["telemetry", "history", "clipboard", "keylog", "keystroke"] {
        assert!(!text.to_ascii_lowercase().contains(forbidden));
    }

    let loaded = store.load().expect("load");
    assert_eq!(loaded.config, saved);
    assert!(loaded.warning.is_none());
    assert_eq!(loaded.config.schema_version, 1);
}

#[test]
fn key_combo_requires_modifier_and_known_key() {
    assert!(KeyCombo::parse("v").is_err());
    assert!(KeyCombo::parse("ctrl+").is_err());
    assert!(KeyCombo::parse("ctrl+ctrl+v").is_err());
    assert!(KeyCombo::parse("hyper+v").is_err());
    assert!(KeyCombo::parse("ctrl+unknown").is_err());

    let combo = KeyCombo::parse("ctrl+option+V").expect("valid combo");
    let modifiers = combo.modifiers();
    assert!(modifiers.ctrl);
    assert!(modifiers.alt);
    assert!(!modifiers.shift);
    assert!(!modifiers.meta);
    assert_eq!(combo.key(), "v");
    assert_eq!(combo.canonical(), "ctrl+alt+v");
    assert_eq!(combo.to_string(), "ctrl+alt+v");

    let json = serde_json::to_string(&combo).expect("serialize");
    assert_eq!(json, "\"ctrl+alt+v\"");
    let parsed: KeyCombo = serde_json::from_str(&json).expect("deserialize");
    assert_eq!(parsed, combo);

    let space = KeyCombo::parse("meta+shift+space").unwrap();
    assert_eq!(space.canonical(), "shift+meta+space");
    let function = KeyCombo::parse("ctrl+f12").unwrap();
    assert_eq!(function.key(), "f12");
    assert!(KeyCombo::parse("ctrl+f13").is_err());
    let manual = KeyCombo::new(
        Modifiers {
            ctrl: false,
            alt: false,
            shift: true,
            meta: true,
        },
        "k",
    )
    .unwrap();
    assert_eq!(manual.canonical(), "shift+meta+k");
    assert!(
        KeyCombo::new(Modifiers::default(), "v").is_err(),
        "modifier is mandatory"
    );
}

#[test]
fn validation_rejects_unbounded_macros_and_control_characters() {
    let mut config = AppConfig::default();
    for index in 0..=MAX_MACRO_ENTRIES {
        config.macros.entries.push(ukeyrs_config::MacroEntry {
            abbreviation: format!("a{index}"),
            replacement: "x".into(),
        });
    }
    assert!(config.validate().is_err());

    let mut config = AppConfig::default();
    config.macros.entries.push(ukeyrs_config::MacroEntry {
        abbreviation: String::new(),
        replacement: "x".into(),
    });
    assert!(config.validate().is_err());

    let mut config = AppConfig::default();
    config.macros.entries.push(ukeyrs_config::MacroEntry {
        abbreviation: "ab\u{0007}".into(),
        replacement: "x".into(),
    });
    assert!(config.validate().is_err());

    let mut config = AppConfig::default();
    config.macros.entries.push(ukeyrs_config::MacroEntry {
        abbreviation: "ab".into(),
        replacement: "x".repeat(300),
    });
    assert!(config.validate().is_err());

    let mut config = AppConfig::default();
    config.macros.entries.push(ukeyrs_config::MacroEntry {
        abbreviation: "ab".into(),
        replacement: "Tiếng Việt".into(),
    });
    config.validate().expect("valid macro entry");
}

#[test]
fn parse_rejects_unknown_fields_and_bad_schema() {
    let unknown = br#"{"schema_version":1,"history":["secret"]}"#;
    assert!(parse_config_bytes(unknown).is_err());

    let bad_shortcut = br#"{"schema_version":1,"shortcut":{"enabled":true,"combo":"v"}}"#;
    assert!(parse_config_bytes(bad_shortcut).is_err());

    let future = br#"{"schema_version":9,"revision":4}"#;
    let error = parse_config_bytes(future).expect_err("future schema must fail");
    assert!(matches!(
        error,
        ukeyrs_config::SchemaError::UnsupportedSchema { found: 9, .. }
    ));

    let too_large = vec![b' '; ukeyrs_config::MAX_CONFIG_BYTES + 1];
    assert!(matches!(
        parse_config_bytes(&too_large),
        Err(ukeyrs_config::SchemaError::TooLarge { .. })
    ));
}

#[cfg(unix)]
#[test]
fn unix_permissions_are_private() {
    use std::os::unix::fs::PermissionsExt as _;

    let (_dir, store) = temp_store();
    store
        .update(0, |config| {
            config.onboarding_completed = true;
            Ok(())
        })
        .unwrap();
    let dir_mode = std::fs::metadata(store.paths().config_dir())
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(dir_mode, 0o700, "config dir must be 0700");
    let file_mode = std::fs::metadata(store.paths().config_file())
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(file_mode, 0o600, "config file must be 0600");
    let lock_mode = std::fs::metadata(store.paths().lock_file())
        .unwrap()
        .permissions()
        .mode()
        & 0o777;
    assert_eq!(lock_mode, 0o600, "config lock must be 0600");
}

#[cfg(target_os = "macos")]
#[test]
fn paths_resolve_macos_application_support_by_default() {
    let paths = ConfigPaths::resolve_from(|key| match key {
        "HOME" => Some(std::ffi::OsString::from("/Users/example")),
        _ => None,
    })
    .unwrap();
    assert_eq!(
        paths.config_dir(),
        std::path::Path::new("/Users/example/Library/Application Support/UKeyRs")
    );
}

#[cfg(target_os = "windows")]
#[test]
fn paths_resolve_windows_appdata_by_default() {
    let paths = ConfigPaths::resolve_from(|key| match key {
        "APPDATA" => Some(std::ffi::OsString::from(
            r"C:\Users\example\AppData\Roaming",
        )),
        _ => None,
    })
    .unwrap();
    assert_eq!(
        paths.config_dir(),
        std::path::Path::new(r"C:\Users\example\AppData\Roaming").join("UKeyRs")
    );
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
#[test]
fn paths_resolve_xdg_config_home_by_default() {
    let paths = ConfigPaths::resolve_from(|key| match key {
        "XDG_CONFIG_HOME" => Some(std::ffi::OsString::from("/home/example/.config")),
        _ => None,
    })
    .unwrap();
    assert_eq!(
        paths.config_dir(),
        std::path::Path::new("/home/example/.config/ukeyrs")
    );
}

#[test]
fn config_dir_override_wins_on_every_os() {
    let paths = ConfigPaths::resolve_from(|key| match key {
        "UKEYRS_CONFIG_DIR" => Some(std::ffi::OsString::from("/tmp/ukeyrs-test-override")),
        "HOME" => Some(std::ffi::OsString::from("/Users/example")),
        _ => None,
    })
    .unwrap();
    assert_eq!(
        paths.config_dir(),
        std::path::Path::new("/tmp/ukeyrs-test-override")
    );
}
