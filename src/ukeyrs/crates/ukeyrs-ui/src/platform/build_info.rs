//! ビルド時に埋め込んだアプリの事実メタデータです。
//! Siêu dữ liệu sự kiện của ứng dụng được nhúng lúc build.

use ukeyrs_platform::AppMetadata;

/// アプリ名です。
/// Tên ứng dụng.
pub const APP_NAME: &str = "UKeyRs";
/// パッケージバージョンです。
/// Phiên bản gói.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
/// ビルドハッシュ（短縮コミットまたはビルド ID）です。
/// Mã băm bản dựng (commit rút gọn hoặc build id).
pub const BUILD_HASH: &str = env!("UKEYRS_BUILD_HASH");
/// ターゲットアーキテクチャの表示名です。
/// Tên hiển thị kiến trúc đích.
pub const TARGET_ARCH: &str = env!("UKEYRS_TARGET_ARCH");
/// ライセンス名です。
/// Tên giấy phép.
pub const LICENSE: &str = "MIT";
/// ソースコードリポジトリの URL です。
/// URL kho mã nguồn.
pub const REPOSITORY_URL: &str = env!("CARGO_PKG_REPOSITORY");

/// 著作権通知ファイルの URL を返します。
/// Trả về URL của tệp thông báo bản quyền.
#[must_use]
pub fn notices_url() -> String {
    format!("{REPOSITORY_URL}/blob/develop/NOTICE")
}

/// 画面に表示する「バージョン (ビルド)」文字列を返します。
/// Trả về chuỗi "phiên bản (bản dựng)" hiển thị trên màn hình.
#[must_use]
pub fn version_label() -> String {
    format!("{VERSION} ({BUILD_HASH})")
}

/// ビルドの事実メタデータを構築します。
/// Dựng siêu dữ liệu sự kiện của bản dựng.
#[must_use]
pub fn metadata() -> AppMetadata {
    AppMetadata {
        name: APP_NAME.to_string(),
        version: VERSION.to_string(),
        build: BUILD_HASH.to_string(),
        arch: TARGET_ARCH.to_string(),
        license: LICENSE.to_string(),
        source_url: REPOSITORY_URL.to_string(),
        notices_url: notices_url(),
    }
}
