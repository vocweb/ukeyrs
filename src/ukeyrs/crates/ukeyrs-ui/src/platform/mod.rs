//! OS ホスト実装の選択と共通のセキュリティ検証です。
//! Chọn cài đặt OS host và xác thực bảo mật dùng chung.

pub mod build_info;
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "windows")]
mod windows;

use std::path::Path;
use std::process::Command;
use std::sync::Arc;

use ukeyrs_config::ConfigPaths;
use ukeyrs_platform::{PlatformHost, PlatformOutcome};

/// 使用する OS 向けの `PlatformHost` 実装を返します。
/// Trả về cài đặt `PlatformHost` cho hệ điều hành đang dùng.
#[must_use]
pub fn system_host(_paths: &ConfigPaths) -> Arc<dyn PlatformHost> {
    #[cfg(target_os = "macos")]
    {
        Arc::new(macos::MacPlatformHost)
    }
    #[cfg(target_os = "windows")]
    {
        Arc::new(windows::WindowsPlatformHost)
    }
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    {
        Arc::new(linux::LinuxPlatformHost)
    }
}

/// 固定引数で外部コマンドを実行し、結果を `PlatformOutcome` に変換します。
/// Chạy lệnh ngoài với tham số cố định và chuyển kết quả sang `PlatformOutcome`.
pub(crate) fn run_command(program: &str, args: &[&str]) -> PlatformOutcome {
    match Command::new(program).args(args).status() {
        Ok(status) if status.success() => PlatformOutcome::Performed,
        Ok(status) => PlatformOutcome::Failed(format!("{program} exited with {status}")),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => PlatformOutcome::Unavailable,
        Err(error) => PlatformOutcome::Failed(error.to_string()),
    }
}

/// 設定ファイルの開示には絶対パスだけを許可します。
/// Chỉ cho phép đường dẫn tuyệt đối khi hiển thị tệp cấu hình.
pub(crate) fn validate_config_path(path: &Path) -> Result<(), String> {
    if !path.is_absolute() {
        return Err("config path must be absolute".into());
    }
    if path.to_string_lossy().contains('\0') {
        return Err("config path contains NUL".into());
    }
    Ok(())
}

/// ブラウザーで開く URL は HTTPS だけを許可し、制御文字を拒否します。
/// URL mở bằng trình duyệt chỉ cho phép HTTPS và từ chối ký tự điều khiển.
pub(crate) fn validate_https_url(url: &str) -> Result<(), String> {
    if url.len() > 512 {
        return Err("URL too long".into());
    }
    if !url.starts_with("https://") {
        return Err("only https URLs may be opened".into());
    }
    if url.chars().any(|ch| ch.is_whitespace() || ch.is_control()) {
        return Err("URL contains whitespace or control characters".into());
    }
    let host = url
        .trim_start_matches("https://")
        .split('/')
        .next()
        .unwrap_or("");
    if host.is_empty() {
        return Err("URL has no host".into());
    }
    Ok(())
}
