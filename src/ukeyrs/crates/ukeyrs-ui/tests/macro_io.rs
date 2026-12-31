//! Macro import/export parser checks.

use ukeyrs_ui::settings::macros::parse_macros;

#[test]
fn parses_tsv_and_rejects_bad_line() {
    let ok = parse_macros("vn\tViet Nam\nhcm\tHo Chi Minh\n").expect("valid file");
    assert_eq!(ok.len(), 2);
    assert_eq!(ok[1].abbr.as_ref(), "hcm");
    assert_eq!(ok[1].text.as_ref(), "Ho Chi Minh");
    assert_eq!(parse_macros("vn Viet Nam\n"), Err(1));
    assert_eq!(parse_macros("vn\tViet Nam\nbad\n"), Err(2));
}
