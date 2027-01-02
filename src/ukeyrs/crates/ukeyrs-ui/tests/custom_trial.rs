//! Ô Gõ thử của cửa sổ kiểu gõ tự định nghĩa.
//! カスタム入力方式ウィンドウの試し入力欄。

extern crate gpui_kit as gpui;

use gpui_kit::component::input::{Backspace, InputState};
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{
    AnyWindowHandle, AppContext as _, Context, InteractiveElement as _, IntoElement,
    ParentElement as _, Render, TestAppContext, Window, div,
};
use ukeyrs_ui::prefs::Prefs;
use ukeyrs_ui::trial::Trial;
use unikey_core::{Charset, ConvertOptions, convert};

struct Field(Trial, Vec<String>, Prefs);
impl Render for Field {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .capture_key_down(cx.listener(|this, event, window, cx| {
                let (keys, prefs) = (this.1.clone(), this.2.clone());
                if this.0.key_down(event, &keys, &prefs, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, _: &Backspace, window, cx| {
                if this.0.backspace(window, cx) {
                    cx.stop_propagation();
                }
            }))
            .child(gpui_kit::component::input::Input::new(&self.0.input))
    }
}

/// Kỳ vọng viết bằng VIQR, để chuỗi có dấu chỉ nằm trong tệp bản dịch của gói giao diện.
/// 期待値は VIQR で書く。UI パッケージではベトナム語の文字列を翻訳ファイルだけに置くため。
fn viqr(text: &str) -> String {
    let options = ConvertOptions {
        strip_marks: false,
        normalize_nfc: true,
    };
    convert(text, Charset::Viqr, Charset::Utf8Nfc, options).text
}

const TELEX: [&str; 10] = ["s", "f", "r", "x", "j", "aa ee oo", "w", "w", "dd", "z"];

#[gpui_kit::test]
fn the_trial_field_types_with_the_keys_on_screen(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        ukeyrs_ui::bridge::install_theme(cx);
    });
    let handle = cx.add_window(|window, cx| {
        let input = cx.new(|cx| InputState::new(window, cx));
        input.update(cx, |input, cx| input.focus(window, cx));
        Field(
            Trial::new(input),
            TELEX.map(str::to_owned).to_vec(),
            Prefs::default(),
        )
    });
    let view = handle.root(cx).unwrap();
    let window: AnyWindowHandle = handle.into();
    let mut check = |keys: &[&str], expected: &str| {
        cx.update_window(window, |_, window, cx| {
            let input = view.read(cx).0.input.clone();
            input.update(cx, |input, cx| input.set_value("", window, cx));
            for key in keys {
                match *key {
                    "<" => window.press("backspace", cx),
                    "left" => window.press("left", cx),
                    text => window.input(text, cx),
                }
            }
            assert_eq!(input.read(cx).value().as_ref(), viqr(expected), "{keys:?}");
        })
        .unwrap();
    };
    check(&["tieengs"], "tie^'ng");
    check(&["tieengs vieejt, "], "tie^'ng vie^.t, ");
    check(&["dduocwj", "<", "<"], "ddu+");
    check(&["aa", "<", "b"], "b");
    check(&["tieng", "<", "gs"], "tie'ng");
    check(&["duocw", "<", "cj"], "du+o+.c");
    check(&["tieengs", "<", "<", "j"], "tie^.");
    check(&["as", "left", "f"], "fa'");
    check(&["toi as", "<", "<", "<"], "to");
    drop(check);

    cx.update_window(window, |_, window, cx| {
        view.update(cx, |view, _| view.2.restore = true);
        let input = view.read(cx).0.input.clone();
        input.update(cx, |input, cx| input.set_value("", window, cx));
        window.input("text", cx);
        view.update(cx, |view, cx| view.0.finish_word(window, cx));
        assert_eq!(input.read(cx).value().as_ref(), "text");
        for key in ["enter", "tab"] {
            input.update(cx, |input, cx| {
                input.set_value("", window, cx);
                input.focus(window, cx);
            });
            window.input("text", cx);
            assert_ne!(input.read(cx).value().as_ref(), "text");
            window.press(key, cx);
            assert_eq!(input.read(cx).value().as_ref(), "text", "{key}");
        }
        view.update(cx, |view, _| view.2.restore = false);
    })
    .unwrap();

    // Đổi bảng phím chưa lưu có hiệu lực ngay từ từ kế tiếp, bảng trùng phím thì gõ nguyên trạng.
    for (index, key, typed, expected) in [(0, "1", "a1 as", "a' as"), (1, "1", "a1", "a1")] {
        cx.update_window(window, |_, window, cx| {
            view.update(cx, |view, _| view.1[index] = key.into());
            let input = view.read(cx).0.input.clone();
            input.update(cx, |input, cx| input.set_value("", window, cx));
            window.input(typed, cx);
            assert_eq!(input.read(cx).value().as_ref(), viqr(expected));
        })
        .unwrap();
    }
}
