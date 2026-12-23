//! Hồi quy các cụm nguyên âm và dấu đặt muộn thường gặp trong Telex.
//! Telex の一般的な母音核と遅延マーク入力の回帰テスト。

use unikey_core::TypingConfig;
use unikey_testkit::{KeyToken, run_tokens};

fn type_seq(seq: &str) -> String {
    let keys: Vec<KeyToken> = seq.chars().map(KeyToken::Char).collect();
    run_tokens(TypingConfig::default(), &keys).1
}

#[test]
fn late_marks_convert_real_words() {
    let cases = [
        ("looix", "lỗi"),
        ("looxi", "lỗi"),
        ("luuw", "lưu"),
        ("luwu", "lưu"),
        ("chuyeenr", "chuyển"),
        ("chuyeenj", "chuyện"),
        ("quyeenf", "quyền"),
        ("kieeur", "kiểu"),
        ("nguoiwf", "người"),
        ("cuoiwf", "cười"),
        ("guwir", "gửi"),
        ("mowif", "mời"),
        ("yeen", "yên"),
        ("hueej", "huệ"),
        ("thuees", "thuế"),
        ("huees", "huế"),
        ("tuowis", "tưới"),
        ("mowis", "mới"),
        ("keeu", "kêu"),
        ("ruowuj", "rượu"),
        ("khuaay", "khuây"),
        ("quyeets", "quyết"),
        ("vuawf", "vừa"),
        ("vuafw", "vừa"),
        ("vuwaf", "vừa"),
        ("chuaw", "chưa"),
        ("chuawr", "chửa"),
        ("muaw", "mưa"),
        ("quaw", "quă"),
    ];
    for (keys, expected) in cases {
        assert_eq!(type_seq(keys), expected, "keys={keys}");
    }
}

#[test]
fn repeated_w_escapes_the_shortcut_but_preserves_an_explicit_u() {
    for (keys, expected) in [("ww", "w"), ("WW", "W"), ("uww", "uw"), ("aww", "aw")] {
        assert_eq!(type_seq(keys), expected, "keys={keys}");
    }
    let keys = [
        KeyToken::Char('w'),
        KeyToken::Char('w'),
        KeyToken::Backspace,
        KeyToken::Char('a'),
    ];
    let (steps, text) = run_tokens(TypingConfig::default(), &keys);
    assert_eq!(steps, ["ư", "w", "a"]);
    assert_eq!(text, "a");

    let mut keys: Vec<_> = "uow".chars().map(KeyToken::Char).collect();
    keys.extend([KeyToken::Backspace, KeyToken::Char('w')]);
    assert_eq!(run_tokens(TypingConfig::default(), &keys).1, "uw");
}
