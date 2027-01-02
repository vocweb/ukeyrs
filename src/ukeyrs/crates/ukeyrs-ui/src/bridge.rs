//! Cầu nối giữa cấu hình thật, hệ điều hành và trạng thái giao diện tham chiếu.
//! 実設定・OS と参照 UI 状態のブリッジ。

use gpui_kit::component::{Theme, ThemeRegistry};
use gpui_kit::*;
use ukeyrs_config::{
    AppConfig, Charset, CustomMethodConfig, InputMode, KeyCombo, Language, ToneStyle, TypingMethod,
};
use ukeyrs_platform::{Activation, ActivationOutcome, ActivationReason, SourceStatus};

use crate::app::{self, AppState};
use crate::prefs::{EXTENDED_APPROVED, Extended, Prefs, System};
use crate::router::{self, Kind};
use crate::windows::StartupTarget;

/// Đăng ký theme thiết kế và cỡ thông báo cho mọi cửa sổ.
/// デザインテーマと通知寸法を全ウィンドウに登録する。
pub fn install_theme(cx: &mut App) {
    ThemeRegistry::global_mut(cx)
        .load_themes_from_str(include_str!("../theme/ukeyrs-dark.json"))
        .expect("theme");
    let theme = ThemeRegistry::global(cx)
        .themes()
        .get("UKeyRs Dark")
        .cloned()
        .expect("UKeyRs Dark");
    Theme::update(cx, |current| {
        current.apply_config(&theme);
        current.notification.max_items = 3;
        current.notification.width = px(330.);
    });
}

/// Mở cài đặt bàn phím của hệ điều hành qua `PlatformHost`.
/// `PlatformHost` 経由で OS のキーボード設定を開く。
pub fn open_keyboard_settings(cx: &mut App) {
    if !cx.has_global::<AppState>() {
        return;
    }
    let host = app::state(cx).platform.clone();
    let _ = host.open_keyboard_settings();
}

/// Hiện tệp cấu hình trong trình quản lý tệp của hệ điều hành.
/// OS のファイルマネージャーで設定ファイルを表示する。
pub fn reveal_config(cx: &mut App) {
    if !cx.has_global::<AppState>() {
        return;
    }
    let (host, path) = {
        let state = app::state(cx);
        (state.platform.clone(), state.paths.config_file())
    };
    let _ = host.reveal_config_file(&path);
}

/// Khởi tạo trạng thái UI tham chiếu từ `AppState` sau khi cấu hình đã nạp.
/// 設定読込後に参照 UI 状態を初期化する。
pub fn install(cx: &mut App) {
    install_theme(cx);
    let config = app::state(cx).config.clone();
    gpui_kit::component::set_locale(config.ui_language.code());
    cx.set_global(Extended(EXTENDED_APPROVED));
    cx.set_global(prefs_from_config(&config));
    cx.set_global(system_from_app(cx));
    cx.set_global(PendingSave::default());
    router::init(cx);
    crate::shortcuts::init(cx);
}

#[derive(Default)]
struct SourceActivation(Activation);
impl Global for SourceActivation {}

/// Yêu cầu hệ điều hành kích hoạt UKeyRs nếu quy tắc cho phép, rồi đọc lại trạng thái nguồn.
/// Trả `false` khi không được phép thử.
/// 規則が許す場合だけ OS に UKeyRs の有効化を求め、ソース状態を読み直す。試せない場合は `false` を返す。
pub fn activate_source(cx: &mut App, reason: ActivationReason) -> bool {
    let platform = app::state(cx).platform.clone();
    let status = platform.source_status();
    let activation = cx.default_global::<SourceActivation>();
    let Some(ticket) = activation.0.begin(reason, status) else {
        return false;
    };
    // Đổi nguồn có thể gọi lại GPUI ngay lập tức, nên không được giữ `App` khi gọi hệ điều hành.
    // ソースの変更は GPUI を即座に呼び戻し得るため、OS を呼ぶ間は `App` を借用しない。
    cx.spawn(async move |cx| {
        let outcome = platform.activate_input_source(reason);
        cx.update(|cx| {
            cx.default_global::<SourceActivation>()
                .0
                .finish(ticket, outcome);
            sync_from_app(cx);
        });
    })
    .detach();
    true
}

/// Kết quả của lần kích hoạt gần nhất.
/// 直近の有効化の結果。
#[must_use]
pub fn activation_outcome(cx: &App) -> Option<&ActivationOutcome> {
    cx.try_global::<SourceActivation>()?.0.outcome()
}

/// Đồng bộ lại Prefs/System khi cấu hình hoặc trạng thái nguồn thay đổi.
/// 設定または入力ソース状態の変化時に Prefs/System を同期する。
pub fn sync_from_app(cx: &mut App) {
    if !cx.has_global::<AppState>() {
        return;
    }
    let config = app::state(cx).config.clone();
    let system = system_from_app(cx);
    let prefs = prefs_from_config(&config);
    cx.set_global(prefs);
    cx.set_global(system);
    gpui_kit::component::set_locale(config.ui_language.code());
    cx.refresh_windows();
}

fn system_from_app(cx: &App) -> System {
    let status = app::state(cx).platform.source_status();
    let (source_active, source_added) = match status {
        SourceStatus::Active => (true, true),
        SourceStatus::Inactive => (false, false),
        SourceStatus::Unavailable | SourceStatus::Unverified => (false, false),
    };
    let (framework, problem) = detect_framework(false);
    System {
        source_active,
        source_added,
        problem,
        framework,
    }
}

/// Đọc trạng thái framework nhập liệu Linux từ phiên đang chạy.
/// 実行中の Linux セッションから入力フレームワーク状態を読む。
#[cfg(target_os = "linux")]
pub fn detect_framework(deep: bool) -> (crate::prefs::FrameworkInfo, Option<usize>) {
    use std::process::Command;
    let version_output = Command::new("fcitx5").arg("--version").output().ok();
    let fcitx_installed = version_output.is_some();
    let ibus_installed = Command::new("ibus-daemon")
        .arg("--version")
        .output()
        .is_ok();
    let fcitx_running = Command::new("pgrep")
        .args(["-x", "fcitx5"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let ibus_running = Command::new("pgrep")
        .args(["-x", "ibus-daemon"])
        .status()
        .map(|s| s.success())
        .unwrap_or(false);
    let name = if fcitx_installed || fcitx_running {
        "Fcitx5".to_string()
    } else if ibus_installed || ibus_running {
        "IBus".to_string()
    } else {
        String::new()
    };
    let version = version_output
        .and_then(|output| String::from_utf8(output.stdout).ok())
        .and_then(|text| text.split_whitespace().last().map(str::to_string))
        .unwrap_or_default();
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let session_type = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
    let desktop_label = if desktop.to_ascii_uppercase().contains("KDE") {
        "KDE Plasma"
    } else if desktop.to_ascii_uppercase().contains("GNOME") {
        "GNOME"
    } else if desktop.to_ascii_uppercase().contains("SWAY") {
        "Sway"
    } else if desktop.to_ascii_uppercase().contains("HYPRLAND") {
        "Hyprland"
    } else {
        desktop.as_str()
    };
    let session_label = match session_type.as_str() {
        "wayland" => "Wayland",
        "x11" => "X11",
        "" => "Unknown",
        other => other,
    };
    let session = format!("{desktop_label} · {session_label}");
    let mut diagnostics = format!("{name} {version} · {session}");
    let mut diag_has_ukeyrs = false;
    if deep && let Ok(output) = Command::new("fcitx5-diagnose").output() {
        let text = String::from_utf8_lossy(&output.stdout).into_owned();
        diag_has_ukeyrs = text.to_ascii_lowercase().contains("ukeyrs");
        diagnostics = if text.len() > 8192 {
            let mut end = 8192;
            while !text.is_char_boundary(end) {
                end -= 1;
            }
            text[..end].to_string()
        } else {
            text
        };
    }
    let addon_present = std::env::var_os("HOME").is_some_and(|home| {
        let base = std::path::PathBuf::from(home);
        base.join(".local/share/fcitx5/addon/ukeyrs.conf").exists()
            || base.join(".config/fcitx5/conf/ukeyrs.conf").exists()
            || std::path::Path::new("/usr/share/fcitx5/addon/ukeyrs.conf").exists()
    });
    let component_loaded = fcitx_running && (diag_has_ukeyrs || addon_present);
    let xmodifiers = std::env::var("XMODIFIERS").unwrap_or_default();
    let xwayland = session_type != "wayland"
        || xmodifiers.contains("@im=fcitx")
        || xmodifiers.contains("@im=ibus");
    let running = fcitx_running || ibus_running;
    let problem = if fcitx_running && ibus_running {
        Some(6)
    } else if !fcitx_installed && !ibus_installed {
        Some(2)
    } else if !running {
        Some(1)
    } else if fcitx_running && !component_loaded {
        Some(3)
    } else if session_type == "wayland" && !xwayland {
        Some(5)
    } else {
        None
    };
    let info = crate::prefs::FrameworkInfo {
        name,
        version,
        session,
        running,
        component_loaded,
        xwayland,
        preedit: component_loaded,
        diagnostics,
    };
    (info, problem)
}

/// Không phải Linux thì không có framework nhập liệu Linux.
/// Linux 以外では Linux 向けフレームワーク状態はありません。
#[cfg(not(target_os = "linux"))]
pub fn detect_framework(_deep: bool) -> (crate::prefs::FrameworkInfo, Option<usize>) {
    (crate::prefs::FrameworkInfo::default(), None)
}

fn prefs_from_config(config: &AppConfig) -> Prefs {
    let method = match config.typing_method {
        TypingMethod::Telex => 0,
        TypingMethod::Vni => 1,
        TypingMethod::SimpleTelex => 2,
        TypingMethod::Viqr => 3,
        TypingMethod::Custom => 4,
    };
    let charset = match config.charset {
        Charset::UnicodeNfc => 0,
        Charset::UnicodeNfd => 1,
        Charset::Tcvn3Abc => 2,
        Charset::VniWindows => 3,
        Charset::Viqr => 4,
    };
    let tone = match config.tone_style {
        ToneStyle::Modern => 0,
        ToneStyle::Classic => 1,
    };
    Prefs {
        vietnamese: matches!(config.mode, InputMode::Vietnamese),
        method,
        charset,
        tone,
        flex: config.flexible_marks,
        repeat: config.repeat_key_removes_mark,
        spell: config.spell_check,
        restore: config.auto_restore,
        hotkey_on: config.shortcut.enabled,
        hotkey: combo_labels(&config.shortcut.combo),
        hud: true,
        macros_on: config.macros.enabled,
    }
}

fn combo_labels(combo: &KeyCombo) -> Vec<SharedString> {
    let modifiers = combo.modifiers();
    let names: [&str; 4] = if crate::OS == "macos" {
        ["⌃", "⌥", "⇧", "⌘"]
    } else {
        ["Ctrl", "Alt", "Shift", "Win"]
    };
    let mut out: Vec<SharedString> = [
        modifiers.ctrl,
        modifiers.alt,
        modifiers.shift,
        modifiers.meta,
    ]
    .into_iter()
    .zip(names)
    .filter(|(on, _)| *on)
    .map(|(_, name)| name.into())
    .collect();
    let key = combo.key();
    let label = if key == "space" {
        "Space".to_string()
    } else {
        key.to_uppercase()
    };
    out.push(label.into());
    out
}

fn combo_from_labels(labels: &[SharedString]) -> Option<KeyCombo> {
    let (key, modifiers) = labels.split_last()?;
    let mut parts: Vec<String> = Vec::with_capacity(modifiers.len() + 1);
    for part in modifiers {
        let token = match part.as_ref() {
            "⌃" | "Ctrl" | "Control" | "ctrl" => "ctrl",
            "⌥" | "Alt" | "Option" | "alt" => "alt",
            "⇧" | "Shift" | "shift" => "shift",
            "⌘" | "Win" | "Meta" | "Cmd" | "Super" | "meta" => "meta",
            other => other,
        };
        parts.push(token.to_string());
    }
    let key_text = if key.eq_ignore_ascii_case("space") {
        "space".to_string()
    } else {
        key.to_ascii_lowercase()
    };
    parts.push(key_text);
    KeyCombo::parse(&parts.join("+")).ok()
}

fn apply_prefs(config: &mut AppConfig, prefs: &Prefs) {
    config.mode = if prefs.vietnamese {
        InputMode::Vietnamese
    } else {
        InputMode::Direct
    };
    config.typing_method = match prefs.method {
        1 => TypingMethod::Vni,
        2 => TypingMethod::SimpleTelex,
        3 => TypingMethod::Viqr,
        4 => TypingMethod::Custom,
        _ => TypingMethod::Telex,
    };
    config.charset = match prefs.charset {
        1 => Charset::UnicodeNfd,
        2 => Charset::Tcvn3Abc,
        3 => Charset::VniWindows,
        4 => Charset::Viqr,
        _ => Charset::UnicodeNfc,
    };
    config.tone_style = if prefs.tone == 0 {
        ToneStyle::Modern
    } else {
        ToneStyle::Classic
    };
    config.flexible_marks = prefs.flex;
    config.repeat_key_removes_mark = prefs.repeat;
    config.spell_check = prefs.spell;
    config.auto_restore = prefs.restore;
    config.shortcut.enabled = prefs.hotkey_on;
    config.macros.enabled = prefs.macros_on;
    if let Some(combo) = combo_from_labels(&prefs.hotkey) {
        config.shortcut.combo = combo;
    }
}

#[derive(Clone, Default)]
struct PendingSave {
    prefs: Option<Prefs>,
    custom: Option<(TypingMethod, Vec<String>)>,
    language: Option<Language>,
}
impl PendingSave {
    fn is_empty(&self) -> bool {
        self.prefs.is_none() && self.custom.is_none() && self.language.is_none()
    }
    fn clear(&mut self) {
        self.prefs = None;
        self.custom = None;
        self.language = None;
    }
}
impl Global for PendingSave {}

/// Nạp cấu hình kiểu gõ tự định nghĩa đã lưu.
/// 保存済みのカスタム入力方式を読み込む。
pub fn load_custom_method(cx: &App) -> Option<(TypingMethod, Vec<String>)> {
    if !cx.has_global::<AppState>() {
        return None;
    }
    let config = &app::state(cx).config.custom_method;
    Some((config.base, config.keys.clone()))
}

/// Ghi cấu hình kèm các giá trị đang chờ từ lần lưu lỗi trước để không làm mất lựa chọn trong RAM.
/// 以前の保存失敗で保留中の値を含めて設定を書き込み、RAM の選択を失わないようにする。
fn apply_with_pending(
    cx: &mut App,
    mut mutate: impl FnMut(&mut AppConfig) -> Result<(), ukeyrs_config::ConfigError>,
) -> Result<(), ukeyrs_config::ConfigError> {
    let pending = cx.default_global::<PendingSave>().clone();
    let result = app::apply_config(cx, |config| {
        if let Some(prefs) = &pending.prefs {
            apply_prefs(config, prefs);
        }
        if let Some((base, keys)) = &pending.custom {
            config.custom_method = CustomMethodConfig {
                base: *base,
                keys: keys.clone(),
            };
        }
        if let Some(language) = pending.language {
            config.ui_language = language;
        }
        mutate(config)
    })
    .map(|_| ());
    if result.is_ok() {
        cx.default_global::<PendingSave>().clear();
    }
    result
}

/// Ghi kiểu gõ tự định nghĩa vào cấu hình thật.
/// カスタム入力方式を実設定へ保存する。
pub fn save_custom_method(
    cx: &mut App,
    base: TypingMethod,
    keys: Vec<String>,
) -> Result<(), ukeyrs_config::ConfigError> {
    if !cx.has_global::<AppState>() {
        return Ok(());
    }
    let result = apply_with_pending(cx, |config| {
        config.custom_method = CustomMethodConfig {
            base,
            keys: keys.clone(),
        };
        Ok(())
    });
    match &result {
        Ok(()) => cx.default_global::<PendingSave>().custom = None,
        Err(_) => cx.default_global::<PendingSave>().custom = Some((base, keys)),
    }
    result
}

/// Đọc siêu dữ liệu ứng dụng từ `PlatformHost`.
/// `PlatformHost` からアプリのメタデータを読む。
pub fn app_metadata(cx: &App) -> Option<ukeyrs_platform::AppMetadata> {
    cx.try_global::<AppState>()
        .map(|state| state.platform.app_metadata())
}

/// Trạng thái framework nhập liệu hiện tại.
/// 現在の入力フレームワーク状態を返す。
pub fn framework_info(cx: &App) -> crate::prefs::FrameworkInfo {
    cx.try_global::<System>()
        .map(|system| system.framework.clone())
        .unwrap_or_default()
}

/// Ghi văn bản vào clipboard và báo đã sao chép.
/// テキストをクリップボードへ書き込み、コピー完了を知らせる。
pub fn copy_text(window: &mut Window, cx: &mut App, text: &str) {
    cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
    crate::toasts::show(crate::toasts::Toast::Copied, window, cx);
}

/// Lệnh cài framework nhập liệu theo trình quản lý gói hiện có.
/// 利用可能なパッケージマネージャーに応じたインストールコマンド。
pub fn framework_install_command() -> &'static str {
    if cfg!(target_os = "linux") {
        for (program, command) in [
            ("apt", "sudo apt install fcitx5"),
            ("dnf", "sudo dnf install fcitx5"),
            ("pacman", "sudo pacman -S fcitx5"),
            ("zypper", "sudo zypper install fcitx5"),
        ] {
            if std::process::Command::new(program)
                .arg("--version")
                .output()
                .is_ok()
            {
                return command;
            }
        }
    }
    "sudo apt install fcitx5"
}

/// Lệnh gỡ gói UKeyRs của bản phân phối Linux.
/// Linux ディストリビューションの UKeyRs 削除コマンド。
pub fn uninstall_command() -> &'static str {
    for (program, command) in [
        ("apt", "sudo apt remove ukeyrs"),
        ("dnf", "sudo dnf remove ukeyrs"),
        ("pacman", "sudo pacman -R ukeyrs"),
        ("zypper", "sudo zypper remove ukeyrs"),
    ] {
        if std::process::Command::new(program)
            .arg("--version")
            .output()
            .is_ok()
        {
            return command;
        }
    }
    "sudo apt remove ukeyrs"
}

/// Bắt đầu framework Fcitx5 trên Linux rồi kiểm tra lại.
/// Linux で Fcitx5 を起動して再確認する。
pub fn start_framework(cx: &mut App) {
    #[cfg(target_os = "linux")]
    {
        let _ = std::process::Command::new("fcitx5").arg("-d").spawn();
    }
    refresh_framework(cx);
}

/// Mở công cụ cấu hình Fcitx5 nếu có.
/// 利用可能なら Fcitx5 設定ツールを開く。
pub fn open_framework_config(cx: &mut App) {
    #[cfg(target_os = "linux")]
    for tool in ["fcitx5-configtool", "fcitx5-config-qt", "fcitx5-config-qt6"] {
        if std::process::Command::new(tool).spawn().is_ok() {
            return;
        }
    }
    let _ = cx;
}

/// Kiểm tra lại trạng thái framework và cập nhật giao diện.
/// フレームワーク状態を再確認して画面を更新する。
pub fn refresh_framework(cx: &mut App) {
    let (framework, problem) = detect_framework(true);
    if let Some(current) = cx.try_global::<System>() {
        let mut next = current.clone();
        next.framework = framework;
        next.problem = problem;
        cx.set_global(next);
    }
    cx.refresh_windows();
}

/// Mở hướng dẫn Fcitx5 trên Wayland bằng trình duyệt hệ thống.
/// システムブラウザーで Fcitx5 Wayland ガイドを開く。
pub fn open_framework_guide(cx: &mut App) {
    if let Some(state) = cx.try_global::<AppState>() {
        let _ = state
            .platform
            .open_url("https://fcitx-im.org/wiki/Using_Fcitx_5_on_Wayland");
    }
}

/// Hiện gói đã cài hoặc sao chép lệnh gỡ tùy theo hệ điều hành.
/// OS に応じてインストール済みパッケージを表示するか削除コマンドをコピーする。
pub fn package_action(window: &mut Window, cx: &mut App) {
    if cfg!(target_os = "linux") {
        copy_text(window, cx, uninstall_command());
        return;
    }
    let Some(state) = cx.try_global::<AppState>() else {
        return;
    };
    let _ = state.platform.open_installed_apps();
}

/// Mở trang cài đặt thông báo của hệ điều hành.
/// OS の通知設定ページを開く。
pub fn open_notification_settings(cx: &mut App) {
    if let Some(state) = cx.try_global::<AppState>() {
        let _ = state.platform.open_notification_settings();
    }
}

/// Thực thi mã hành động đã có API nền tảng thật.
/// 実プラットフォーム API を持つアクションコードを実行する。
pub fn dispatch(code: &'static str, cx: &mut App) {
    match code {
        "SYS-KEYBOARD" => open_keyboard_settings(cx),
        "SYS-REVEAL-CONFIG" => reveal_config(cx),
        "SET-ABT-05" => {
            if let Some(meta) = app_metadata(cx)
                && let Some(state) = cx.try_global::<AppState>()
            {
                let _ = state.platform.open_url(&meta.source_url);
            }
        }
        "SET-GEN-07" => open_notification_settings(cx),
        _ => eprintln!("unhandled action code: {code}"),
    }
}

/// Ghi thay đổi `Prefs` qua đường lưu/IPC thật của `AppState`.
/// `Prefs` の変更を `AppState` の保存/IPC 経路で書き込む。
pub fn save_prefs(cx: &mut App) -> Result<(), ukeyrs_config::ConfigError> {
    if !cx.has_global::<AppState>() {
        return Ok(());
    }
    let prefs = crate::prefs::get(cx).clone();
    let result = apply_with_pending(cx, |config| {
        apply_prefs(config, &prefs);
        Ok(())
    });
    match &result {
        Ok(()) => cx.default_global::<PendingSave>().prefs = None,
        Err(_) => cx.default_global::<PendingSave>().prefs = Some(prefs),
    }
    result
}

/// Nạp danh sách gõ tắt đã lưu từ cấu hình thật.
/// 保存済み省略入力を実設定から読み込む。
pub fn load_macros(cx: &App) -> Vec<(String, String)> {
    if !cx.has_global::<AppState>() {
        return Vec::new();
    }
    app::state(cx)
        .config
        .macros
        .entries
        .iter()
        .map(|entry| (entry.abbreviation.clone(), entry.replacement.clone()))
        .collect()
}

/// Ghi danh sách gõ tắt vào cấu hình thật.
/// 省略入力一覧を実設定へ保存する。
pub fn save_macros(
    cx: &mut App,
    items: &[(String, String)],
) -> Result<(), ukeyrs_config::ConfigError> {
    if !cx.has_global::<AppState>() {
        return Ok(());
    }
    let entries = items
        .iter()
        .map(|(abbreviation, replacement)| ukeyrs_config::MacroEntry {
            abbreviation: abbreviation.clone(),
            replacement: replacement.clone(),
        })
        .collect::<Vec<ukeyrs_config::MacroEntry>>();
    apply_with_pending(cx, |config| {
        config.macros.entries = entries.clone();
        Ok(())
    })
    .map(|_| ())
}

/// Thử lại lần ghi `Prefs` vừa thất bại; giữ bản chờ nếu vẫn lỗi.
/// 直前の `Prefs` 保存を再試行し、失敗時は保留値を残す。
pub fn retry_save(cx: &mut App) -> Result<(), ukeyrs_config::ConfigError> {
    let pending = cx.default_global::<PendingSave>().clone();
    if pending.is_empty() {
        return Ok(());
    }
    if !cx.has_global::<AppState>() {
        cx.default_global::<PendingSave>().clear();
        return Ok(());
    }
    let result = app::apply_config(cx, |config| {
        if let Some(prefs) = &pending.prefs {
            apply_prefs(config, prefs);
        }
        if let Some((base, keys)) = &pending.custom {
            config.custom_method = CustomMethodConfig {
                base: *base,
                keys: keys.clone(),
            };
        }
        if let Some(language) = pending.language {
            config.ui_language = language;
        }
        Ok(())
    })
    .map(|_| ());
    if result.is_ok() {
        cx.default_global::<PendingSave>().clear();
    }
    result
}

/// Báo lỗi ghi cấu hình và mở DLG-DISK trên cửa sổ còn dùng được.
/// 設定書き込みエラーを報告し、利用可能なウィンドウに DLG-DISK を開く。
pub fn report_save_failed(cx: &mut App) {
    let handles = cx
        .active_window()
        .into_iter()
        .chain(cx.windows())
        .collect::<Vec<_>>();
    cx.defer(move |cx| {
        for handle in handles {
            if handle
                .update(cx, |_, window, cx| crate::dialogs::save_failed(window, cx))
                .is_ok()
            {
                break;
            }
        }
    });
}

/// Ghi ngôn ngữ giao diện mới vào cấu hình và áp dụng ngay.
/// 新しい UI 言語を設定へ保存し、即座に適用する。
pub fn save_language(cx: &mut App, lang: &str) -> Result<(), ukeyrs_config::ConfigError> {
    let language = if lang == "en" {
        Language::En
    } else {
        Language::Vi
    };
    let result = if cx.has_global::<AppState>() {
        apply_with_pending(cx, |config| {
            config.ui_language = language;
            Ok(())
        })
    } else {
        Ok(())
    };
    match &result {
        Ok(()) => cx.default_global::<PendingSave>().language = None,
        Err(_) => cx.default_global::<PendingSave>().language = Some(language),
    }
    gpui_kit::component::set_locale(language.code());
    cx.refresh_windows();
    result
}

/// Ghi cờ hoàn tất hướng dẫn lần đầu trước khi đóng cửa sổ hướng dẫn.
/// オンボーディング完了フラグを保存してから案内画面を閉じる。
pub fn complete_onboarding(cx: &mut App) -> Result<(), ukeyrs_config::ConfigError> {
    if !cx.has_global::<AppState>() {
        return Ok(());
    }
    apply_with_pending(cx, |config| {
        config.onboarding_completed = true;
        Ok(())
    })
    .map(|_| ())
}

/// Mở cửa sổ theo đích khởi động/đơn phiên bằng router tham chiếu.
/// 起動先・単一インスタンスの対象を参照ルーターで開く。
pub fn open_startup_target(cx: &mut App, target: StartupTarget) {
    match target {
        StartupTarget::Main => router::open(Kind::ControlPanel, cx),
        StartupTarget::Settings => router::open_at(Kind::Settings, "settings-general", cx),
        StartupTarget::About => router::open_at(Kind::Settings, "settings-about", cx),
    }
}

/// Mở cửa sổ đầu tiên theo trạng thái onboarding đã lưu.
/// 保存済みオンボーディング状態に応じて最初のウィンドウを開く。
pub fn open_initial(cx: &mut App) {
    if app::state(cx).config.onboarding_completed {
        router::open(Kind::ControlPanel, cx);
    } else {
        router::open(Kind::Onboarding, cx);
    }
}

struct WatchGuard(#[allow(dead_code)] ukeyrs_config::ActivationWatch);
impl Global for WatchGuard {}

/// Theo dõi tín hiệu từ tiến trình thứ hai và thay đổi cấu hình trên macOS,
/// rồi mở cửa sổ bằng router tham chiếu.
/// 二つ目のプロセスと macOS の設定変更を監視し、参照ルーターで開く。
pub fn watch_activation(cx: &mut App) {
    use std::sync::mpsc;
    use std::time::Duration;

    let paths = app::state(cx).paths.clone();
    let (sender, receiver) = mpsc::channel::<Option<String>>();
    let watch =
        match ukeyrs_config::SingleInstance::watch_activation_with_target(&paths, move |target| {
            let _ = sender.send(target);
        }) {
            Ok(watch) => watch,
            Err(_) => return,
        };
    cx.set_global(WatchGuard(watch));

    #[cfg(target_os = "macos")]
    let (config_watch, changes) = {
        use std::sync::Arc;
        use ukeyrs_config::{ConfigWatch, RevisionGate};

        cx.on_keyboard_layout_change(|cx| cx.refresh_windows())
            .detach();
        let (tx, rx) = mpsc::sync_channel(1);
        let gate = Arc::new(RevisionGate::new(app::state(cx).config.revision));
        let store = app::state(cx).store.clone();
        let watch = ConfigWatch::start(store, gate, move |_| {
            let _ = tx.try_send(());
        });
        (watch, rx)
    };

    cx.spawn(async move |cx| {
        #[cfg(target_os = "macos")]
        let _config_watch = config_watch;
        loop {
            while let Ok(target) = receiver.try_recv() {
                cx.update(|cx| {
                    let fresh = ukeyrs_config::take_install_request(&app::state(cx).paths);
                    app::reload_config_from_store(cx);
                    sync_from_app(cx);
                    if fresh {
                        activate_source(cx, ActivationReason::FreshInstall);
                    }
                    match target.as_deref().and_then(StartupTarget::parse) {
                        Some(target) => open_startup_target(cx, target),
                        None => router::open(Kind::ControlPanel, cx),
                    }
                });
            }
            #[cfg(target_os = "macos")]
            if changes.try_recv().is_ok() {
                cx.update(|cx| {
                    app::reload_config_from_store(cx);
                    sync_from_app(cx);
                });
            }
            cx.background_executor()
                .timer(Duration::from_millis(120))
                .await;
        }
    })
    .detach();
}
