//! M4 の方式・文字集合・復元・省略入力がブリッジを通ることを確認します。
//! Kiểm thử kiểu gõ, bảng mã, khôi phục và gõ tắt M4 đi qua cầu nối.

mod support;

use support::{active_session, char_event, open_engine, press_key, type_with_marked};
use ukeyrs_config::{AppConfig, Charset, ConfigStore, MacroEntry, TypingMethod};
use ukeyrs_macos_ime::{BridgeEngine, ConfigSyncOptions, DecisionAction, shortcut::ModifierFlags};

fn engine_with(mutate: impl FnOnce(&mut AppConfig)) -> (tempfile::TempDir, BridgeEngine) {
    let (dir, engine, paths) = open_engine(false);
    engine.shutdown();
    ConfigStore::new(paths.clone())
        .update(0, |config| {
            mutate(config);
            Ok(())
        })
        .expect("save config");
    let options = ConfigSyncOptions {
        start_ipc: false,
        start_watch: false,
    };
    (dir, BridgeEngine::open(paths, options).expect("reopen"))
}

fn commit(engine: &mut BridgeEngine, keys: &str) -> String {
    let handle = active_session(engine, 1);
    let (state, _) = type_with_marked(engine, handle, 1, keys, 3);
    let decision = engine
        .handle_key(handle, 1, &char_event(" "), state, true)
        .expect("separator");
    assert_eq!(decision.action, DecisionAction::InsertText);
    assert_eq!(decision.replacement, state.marked);
    assert!(!decision.consume);
    decision.text().to_owned()
}

fn vn() -> MacroEntry {
    MacroEntry {
        abbreviation: "vn".into(),
        replacement: "Việt Nam".into(),
    }
}

#[test]
fn saved_methods_and_charsets_reach_the_engine() {
    for (method, charset, keys, expected) in [
        (
            TypingMethod::SimpleTelex,
            Charset::UnicodeNfc,
            "window",
            "window",
        ),
        (TypingMethod::Viqr, Charset::UnicodeNfc, "tie^'ng", "tiếng"),
        (
            TypingMethod::Custom,
            Charset::UnicodeNfc,
            "tieengs",
            "tiếng",
        ),
        (
            TypingMethod::Telex,
            Charset::UnicodeNfd,
            "ees",
            "e\u{302}\u{301}",
        ),
        (TypingMethod::Telex, Charset::Tcvn3Abc, "tieengs", "tiÕng"),
        (TypingMethod::Vni, Charset::VniWindows, "tie6ng1", "tieáng"),
        (TypingMethod::Telex, Charset::Viqr, "tieengs", "tie^'ng"),
    ] {
        let (_dir, mut engine) = engine_with(|config| {
            config.typing_method = method;
            config.charset = charset;
        });
        assert_eq!(
            commit(&mut engine, keys),
            expected,
            "{method:?} {charset:?}"
        );
    }
}

#[test]
fn a_broken_custom_table_falls_back_to_its_base_and_stays_on_disk() {
    let (_dir, mut engine) = engine_with(|config| {
        config.typing_method = TypingMethod::Custom;
        config.custom_method.base = TypingMethod::Vni;
        config.custom_method.keys[0] = "not a key".into();
    });
    assert_eq!(commit(&mut engine, "tie6ng1"), "tiếng");
    assert_eq!(engine.current_config().custom_method.keys[0], "not a key");
}

#[test]
fn auto_restore_and_macros_replace_the_marked_text_on_commit() {
    let (_dir, mut engine) = engine_with(|config| {
        config.auto_restore = true;
        config.macros.enabled = true;
        config.macros.entries.push(vn());
    });
    assert_eq!(commit(&mut engine, "text"), "text");
    assert_eq!(commit(&mut engine, "vn"), "Việt Nam");
    assert_eq!(commit(&mut engine, "tieengs"), "tiếng");

    let handle = active_session(&mut engine, 2);
    let _ = type_with_marked(&mut engine, handle, 2, "vn", 0);
    let escape = press_key(
        &mut engine,
        handle,
        2,
        53,
        "",
        ModifierFlags::default(),
        false,
    );
    assert_eq!(escape.text(), "vn");
}

#[test]
fn disabled_macros_never_expand_even_when_entries_are_saved() {
    let (_dir, mut engine) = engine_with(|config| config.macros.entries.push(vn()));
    assert_eq!(commit(&mut engine, "vn"), "vn");
}

#[test]
fn the_longest_replacement_is_not_truncated() {
    let long = "ế".repeat(256);
    let (_dir, mut engine) = engine_with(|config| {
        config.charset = Charset::UnicodeNfd;
        config.macros.enabled = true;
        config.macros.entries.push(MacroEntry {
            abbreviation: "q".into(),
            replacement: long,
        });
    });
    let text = commit(&mut engine, "q");
    assert_eq!(text, "e\u{302}\u{301}".repeat(256));
}
