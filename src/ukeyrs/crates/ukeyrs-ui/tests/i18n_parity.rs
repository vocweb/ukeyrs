//! Locale catalog parity checks.

extern crate gpui_kit as gpui;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

fn flatten(prefix: &str, value: &serde_json::Value, out: &mut BTreeMap<String, String>) {
    match value {
        serde_json::Value::Object(map) => {
            for (key, child) in map {
                if prefix.is_empty() && key == "_version" {
                    continue;
                }
                let next = if prefix.is_empty() {
                    key.clone()
                } else {
                    format!("{prefix}.{key}")
                };
                flatten(&next, child, out);
            }
        }
        serde_json::Value::String(text) => {
            out.insert(prefix.to_string(), text.clone());
        }
        _ => {}
    }
}

fn load(path: &str) -> BTreeMap<String, String> {
    let content = std::fs::read_to_string(path).expect("read locale file");
    let value: serde_json::Value = serde_saphyr::from_str(&content).expect("valid locale yaml");
    let mut out = BTreeMap::new();
    flatten("", &value, &mut out);
    out
}

fn placeholders(text: &str) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    let mut rest = text;
    while let Some(start) = rest.find('{') {
        let after = &rest[start + 1..];
        let Some(end) = after.find('}') else { break };
        out.insert(after[..end].to_string());
        rest = &after[end + 1..];
    }
    out
}

#[test]
fn catalogs_match_keys_and_placeholders() {
    let root: PathBuf = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let vi = load(&root.join("locales/vi.yml").to_string_lossy());
    let en = load(&root.join("locales/en.yml").to_string_lossy());
    assert!(vi.len() > 300, "vi catalog too short: {}", vi.len());
    assert_eq!(vi.keys().collect::<Vec<_>>(), en.keys().collect::<Vec<_>>());
    for (key, value) in &vi {
        assert!(!value.trim().is_empty(), "empty vi string: {key}");
        let english = en.get(key).expect("matching en key");
        assert!(!english.trim().is_empty(), "empty en string: {key}");
        assert_eq!(
            placeholders(value),
            placeholders(english),
            "placeholder mismatch: {key}"
        );
    }
}
