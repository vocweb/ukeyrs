//! Startup target parsing checks.

use ukeyrs_ui::windows::StartupTarget;

#[test]
fn parses_cli_order_and_targets() {
    let args = ["--open", "settings"].into_iter().map(String::from);
    assert_eq!(
        StartupTarget::parse_args(args),
        Some(StartupTarget::Settings)
    );
    assert_eq!(StartupTarget::parse("about"), Some(StartupTarget::About));
    assert_eq!(StartupTarget::parse("main"), Some(StartupTarget::Main));
    assert_eq!(StartupTarget::parse("other"), None);
    for target in [
        StartupTarget::Main,
        StartupTarget::Settings,
        StartupTarget::About,
    ] {
        assert_eq!(StartupTarget::parse(target.as_str()), Some(target));
    }
}
