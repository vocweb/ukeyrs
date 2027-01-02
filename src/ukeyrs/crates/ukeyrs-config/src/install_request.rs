//! 新規インストール直後の 1 回だけの有効化要求です。
//! Yêu cầu kích hoạt một lần ngay sau khi cài mới.

use std::fs;
use std::time::Duration;

use crate::paths::ConfigPaths;

/// 旧パッケージがない場合だけ、インストーラーが利用者のセッションで設定ディレクトリに作るファイルです。
/// Tệp do bộ cài tạo trong thư mục cấu hình, ở phiên người dùng, chỉ khi trước đó chưa có gói cũ.
pub const INSTALL_REQUEST_FILE: &str = "fresh-install.request";

/// 起動に失敗した後、何日も経ってから勝手に切り替えないための期限です。
/// Thời hạn để không tự chuyển nguồn nhiều ngày sau khi lần mở đầu tiên thất bại.
const MAX_AGE: Duration = Duration::from_secs(10 * 60);

/// 要求を消費し、自動の有効化を試してよいか返します。設定が既にあれば新規とみなしません。
/// Tiêu thụ yêu cầu và cho biết có được thử kích hoạt tự động không. Đã có cấu hình thì không coi là cài mới.
///
/// 設定を読み込む前に呼びます。読み込みは壊れた設定を移動し、既存利用者の痕跡を消すためです。
/// Gọi trước khi đọc cấu hình, vì bước đọc có thể dời tệp hỏng và làm mất dấu vết người dùng cũ.
#[must_use]
pub fn take_install_request(paths: &ConfigPaths) -> bool {
    let request = paths.config_dir().join(INSTALL_REQUEST_FILE);
    let Ok(metadata) = fs::symlink_metadata(&request) else {
        return false;
    };
    // 先に消すことで、この後に失敗しても次回の起動で再試行しません。
    // Xóa trước để dù bước sau thất bại, lần mở kế tiếp cũng không thử lại.
    if fs::remove_file(&request).is_err() {
        return false;
    }
    metadata.is_file()
        && metadata
            .modified()
            .is_ok_and(|time| time.elapsed().is_ok_and(|age| age <= MAX_AGE))
        && has_no_config(paths)
}

/// 入力メソッドが先に壊れた設定を退避していることもあるため、退避済みの設定も既存利用者とみなします。
/// Bộ gõ có thể đã cách ly cấu hình hỏng trước đó, nên tệp đã cách ly cũng được coi là của người dùng cũ.
fn has_no_config(paths: &ConfigPaths) -> bool {
    fs::read_dir(paths.config_dir()).is_ok_and(|entries| {
        entries.into_iter().all(|entry| {
            entry.is_ok_and(|entry| {
                !entry
                    .file_name()
                    .to_string_lossy()
                    .starts_with("config.json")
            })
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    fn request(age: Duration) -> (tempfile::TempDir, ConfigPaths) {
        let dir = tempfile::tempdir().unwrap();
        let paths = ConfigPaths::from_dir(dir.path());
        let file = fs::File::create(dir.path().join(INSTALL_REQUEST_FILE)).unwrap();
        file.set_modified(SystemTime::now() - age).unwrap();
        (dir, paths)
    }

    #[test]
    fn a_fresh_request_is_accepted_exactly_once() {
        let (_dir, paths) = request(Duration::ZERO);
        assert!(take_install_request(&paths));
        assert!(!take_install_request(&paths));
    }

    #[test]
    fn existing_or_broken_settings_and_old_requests_are_consumed_without_activation() {
        for content in ["{}", "broken"] {
            let (_dir, paths) = request(Duration::ZERO);
            fs::write(paths.config_file(), content).unwrap();
            assert!(!take_install_request(&paths));
            fs::remove_file(paths.config_file()).unwrap();
            assert!(!take_install_request(&paths));
        }
        let (_dir, paths) = request(MAX_AGE * 2);
        assert!(!take_install_request(&paths));
        assert!(!paths.config_dir().join(INSTALL_REQUEST_FILE).exists());
    }

    #[test]
    fn a_quarantined_config_still_marks_an_existing_user() {
        for name in ["config.json.corrupt", "config.json.corrupt.1"] {
            let (dir, paths) = request(Duration::ZERO);
            fs::write(dir.path().join(name), "broken").unwrap();
            assert!(!take_install_request(&paths));
        }
    }

    #[test]
    fn the_request_does_not_block_opening_the_directory() {
        let (_dir, paths) = request(Duration::ZERO);
        paths.ensure_dir().unwrap();
        assert!(take_install_request(&paths));
    }

    #[test]
    fn a_missing_or_undeletable_request_never_activates() {
        let dir = tempfile::tempdir().unwrap();
        let paths = ConfigPaths::from_dir(dir.path());
        assert!(!take_install_request(&paths));
        fs::create_dir(dir.path().join(INSTALL_REQUEST_FILE)).unwrap();
        assert!(!take_install_request(&paths));
    }
}
