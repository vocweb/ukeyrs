//! Kiểm tra parity locale, placeholder và chuyển ngôn ngữ runtime.
//! ロケールパリティ、プレースホルダー、実行時言語切替を検証する。

extern crate gpui_kit as gpui;

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard};

use gpui_kit::TestAppContext;
use ukeyrs_ui::i18n::{self, Locale};

static SERIAL: Mutex<()> = Mutex::new(());

fn serial_guard() -> MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|error| error.into_inner())
}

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
    let content = std::fs::read_to_string(path).expect("đọc file locale");
    let value: serde_json::Value =
        serde_saphyr::from_str(&content).expect("locale YAML phải hợp lệ");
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
fn vi_and_en_catalogs_have_identical_keys_and_placeholders() {
    let _serial = serial_guard();
    let vi = load("locales/vi.yml");
    let en = load("locales/en.yml");
    assert!(vi.len() > 220, "catalog vi quá ngắn: {}", vi.len());
    assert_eq!(vi.keys().collect::<Vec<_>>(), en.keys().collect::<Vec<_>>());
    assert_eq!(vi.len(), en.len());
    for (key, value) in &vi {
        assert!(!value.trim().is_empty(), "chuỗi vi rỗng: {key}");
        let english = en.get(key).expect("khóa en tương ứng");
        assert!(!english.trim().is_empty(), "chuỗi en rỗng: {key}");
        assert_eq!(
            placeholders(value),
            placeholders(english),
            "placeholder lệch: {key}"
        );
    }
    assert_eq!(
        vi["settings.typing.flexible_marks.description"],
        "Thêm mũ, móc hoặc thanh sau phụ âm cuối. Ví dụ: vietej → việt"
    );
    assert_eq!(
        en["settings.typing.flexible_marks.description"],
        "Add hats, hooks or tones after the final consonant. Example: vietej → việt"
    );
    assert_eq!(vi["gpui_component.Dialog.cancel"], "Hủy");
    assert!(vi["settings.about.version_format"].contains("{version}"));
    assert!(vi["settings.about.version_format"].contains("{build}"));
    assert!(vi.keys().any(|key| key.starts_with("gpui_component.")));
}

#[test]
fn every_oracle_string_is_preserved_when_the_internal_oracle_exists() {
    let _serial = serial_guard();
    let oracle = PathBuf::from("../../../docs/design/oracle/i18n-source.json");
    if !oracle.exists() {
        return;
    }
    let content = std::fs::read_to_string(oracle).expect("đọc oracle i18n");
    let source: serde_json::Value = serde_json::from_str(&content).expect("oracle i18n hợp lệ");
    let vi = load("locales/vi.yml");
    let en = load("locales/en.yml");
    let mut vi_values: BTreeSet<&str> = vi.values().map(String::as_str).collect();
    let mut en_values: BTreeSet<&str> = en.values().map(String::as_str).collect();
    for page in source["pages"].as_object().expect("pages").values() {
        for locale in ["vi", "en"] {
            let values = page["locales"][locale].as_object().expect("locales object");
            for old_key in values.keys() {
                assert!(
                    !old_key.starts_with("t."),
                    "khóa nguồn chưa được ánh xạ: {old_key}"
                );
            }
        }
        for (key, value) in page["locales"]["vi"].as_object().expect("vi") {
            let text = value.as_str().expect("chuỗi vi");
            assert!(
                vi_values.contains(text),
                "thiếu chuỗi vi từ oracle: {key} = {text}"
            );
            vi_values.remove(text);
        }
        for (key, value) in page["locales"]["en"].as_object().expect("en") {
            let text = value.as_str().expect("chuỗi en");
            assert!(
                en_values.contains(text),
                "thiếu chuỗi en từ oracle: {key} = {text}"
            );
            en_values.remove(text);
        }
    }
}

#[gpui_kit::test]
fn default_locale_is_vi_and_switching_updates_translations_immediately(cx: &mut TestAppContext) {
    let _serial = serial_guard();
    cx.update(|cx| {
        ukeyrs_ui::init(cx);
        assert_eq!(i18n::current(cx), Locale::Vi);
        assert_eq!(&*rust_i18n::locale(), "vi");
        assert_eq!(i18n::translate("settings.general.appearance"), "Giao diện");
        assert_eq!(i18n::translate("gpui_component.Dialog.ok"), "Đồng ý");
        assert_eq!(i18n::component_translate(Locale::Vi, "Dialog.ok"), "Đồng ý");

        let observed = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let sink = observed.clone();
        i18n::on_locale_change(cx, move |locale| sink.borrow_mut().push(locale));

        i18n::set_locale(cx, Locale::En);
        assert_eq!(i18n::current(cx), Locale::En);
        assert_eq!(&*rust_i18n::locale(), "en");
        assert_eq!(i18n::translate("settings.general.appearance"), "Appearance");
        assert_eq!(i18n::translate("gpui_component.Dialog.ok"), "OK");
        assert_eq!(i18n::component_translate(Locale::En, "Dialog.ok"), "OK");

        i18n::toggle(cx);
        assert_eq!(i18n::current(cx), Locale::Vi);
        assert_eq!(i18n::translate("settings.general.appearance"), "Giao diện");
        assert_eq!(&*observed.borrow(), &[Locale::En, Locale::Vi]);
        assert_eq!(Locale::from_code("vi"), Some(Locale::Vi));
        assert_eq!(Locale::from_code("en"), Some(Locale::En));
        assert_eq!(Locale::from_code("ja"), None);
    });
}
