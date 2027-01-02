#![forbid(unsafe_code)]
#![warn(missing_docs)]

//! UI から独立した OS ホスト契約と入力ソースメニューモデルです。
//! Hợp đồng OS host độc lập với UI và mô hình menu nguồn nhập.

use std::fmt;
use std::path::Path;

use ukeyrs_config::KeyCombo;

mod activation;
pub mod menu;

pub use activation::{Activation, ActivationOutcome, ActivationReason, ActivationTicket};

/// OS が報告する入力ソースの状態です。
/// Trạng thái nguồn nhập do hệ điều hành báo cáo.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SourceStatus {
    /// UKeyRs が現在の入力ソースとして選択されています。
    /// UKeyRs đang được chọn làm nguồn nhập hiện tại.
    Active,
    /// 別の入力ソースが選択されています。
    /// Một nguồn nhập khác đang được chọn.
    #[default]
    Inactive,
    /// OS API またはブリッジが未提供です。
    /// API hệ điều hành hoặc cầu nối chưa sẵn sàng.
    Unavailable,
    /// 問い合わせたが確認できませんでした。
    /// Đã hỏi nhưng không xác minh được.
    Unverified,
}

impl SourceStatus {
    /// 実際に UKeyRs が選択されていると確認できたか返します。
    /// Trả về liệu đã xác minh UKeyRs đang được chọn hay chưa.
    #[must_use]
    pub const fn is_active(self) -> bool {
        matches!(self, Self::Active)
    }
}

/// ショートカット衝突の原因です。
/// Nguyên nhân xung đột tổ hợp phím.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShortcutConflict {
    /// OS が予約している組み合わせです（例: macOS の Control–Space）。
    /// Tổ hợp do hệ điều hành giữ (ví dụ Control–Space trên macOS).
    OsReserved,
    /// 同じアプリ内の別操作と重複しています。
    /// Trùng với thao tác khác trong cùng ứng dụng.
    Duplicate,
    /// その他の衝突理由。
    /// Lý do xung đột khác.
    Other(String),
}

/// OS に対するショートカット確認の結果です。
/// Kết quả kiểm tra tổ hợp phím với hệ điều hành.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShortcutCheck {
    /// 利用可能と確認できました。
    /// Đã xác nhận tổ hợp khả dụng.
    Available,
    /// 既存の操作と衝突します。
    /// Xung đột với thao tác hiện có.
    Conflict(ShortcutConflict),
    /// 確認できませんでした。有効とはみなしません。
    /// Không xác minh được, không được coi là hợp lệ.
    Unverified,
}

impl ShortcutCheck {
    /// 利用可能と確認できたか返します。
    /// Trả về liệu đã xác nhận tổ hợp khả dụng hay chưa.
    #[must_use]
    pub const fn is_available(&self) -> bool {
        matches!(self, Self::Available)
    }
}

/// OS 操作の実行結果です。
/// Kết quả thực hiện thao tác hệ điều hành.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlatformOutcome {
    /// 実行しました。
    /// Đã thực hiện.
    Performed,
    /// この OS／ブリッジでは未対応です。
    /// Chưa hỗ trợ trên OS/cầu nối này.
    Unavailable,
    /// 実行したが確認できませんでした。
    /// Đã thử nhưng không xác minh được.
    Unverified,
    /// 実行に失敗しました。
    /// Thực hiện thất bại.
    Failed(String),
}

impl PlatformOutcome {
    /// 実行に成功したと確認できたか返します。
    /// Trả về liệu đã xác nhận thực hiện thành công hay chưa.
    #[must_use]
    pub const fn is_performed(&self) -> bool {
        matches!(self, Self::Performed)
    }
}

impl fmt::Display for PlatformOutcome {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Performed => f.write_str("performed"),
            Self::Unavailable => f.write_str("unavailable"),
            Self::Unverified => f.write_str("unverified"),
            Self::Failed(reason) => write!(f, "failed: {reason}"),
        }
    }
}

/// ビルド時メタデータとして画面へ表示する事実情報です。
/// Thông tin sự kiện hiển thị trên màn hình như siêu dữ liệu lúc build.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppMetadata {
    /// アプリ名。
    /// Tên ứng dụng.
    pub name: String,
    /// パッケージバージョン。
    /// Phiên bản gói.
    pub version: String,
    /// 短いビルド識別子（コミットまたはビルド ID）。
    /// Mã nhận diện bản dựng ngắn (commit hoặc build id).
    pub build: String,
    /// ターゲットアーキテクチャ。
    /// Kiến trúc đích.
    pub arch: String,
    /// ライセンス名。
    /// Tên giấy phép.
    pub license: String,
    /// ソースコード URL。
    /// URL mã nguồn.
    pub source_url: String,
    /// 著作権通知ファイルの URL。
    /// URL tệp thông báo bản quyền.
    pub notices_url: String,
}

/// OS ホストとの境界契約です。UI とブリッジのどちらも GPUI に依存しません。
/// Hợp đồng biên với OS host. Cả UI và cầu nối đều không phụ thuộc GPUI.
pub trait PlatformHost: Send + Sync {
    /// 現在の入力ソース状態を返します。
    /// Trả về trạng thái nguồn nhập hiện tại.
    fn source_status(&self) -> SourceStatus;

    /// 利用者のセッションで UKeyRs を有効化して選択します。1 回の呼び出しで 1 回だけ試します。
    /// Bật và chọn UKeyRs trong phiên người dùng. Mỗi lần gọi chỉ thử một lần.
    fn activate_input_source(&self, reason: ActivationReason) -> ActivationOutcome;

    /// 組み合わせが OS または既存操作と衝突するか確認します。
    /// Kiểm tra tổ hợp có xung đột với hệ điều hành hoặc thao tác hiện có không.
    fn check_shortcut(&self, combo: &KeyCombo) -> ShortcutCheck;

    /// OS のキーボード設定を開きます。
    /// Mở cài đặt bàn phím của hệ điều hành.
    fn open_keyboard_settings(&self) -> PlatformOutcome;

    /// 設定ファイルを OS のファイルマネージャーで表示します。
    /// Hiển thị tệp cấu hình trong trình quản lý tệp của hệ điều hành.
    fn reveal_config_file(&self, path: &Path) -> PlatformOutcome;

    /// 許可された URL を OS のブラウザーで開きます。
    /// Mở URL được phép bằng trình duyệt của hệ điều hành.
    fn open_url(&self, url: &str) -> PlatformOutcome;

    /// インストール済みアプリの設定またはパッケージを開きます。
    /// Mở ứng dụng đã cài hoặc trang quản lý gói của hệ điều hành.
    fn open_installed_apps(&self) -> PlatformOutcome;

    /// 通知設定ページを開きます。
    /// Mở trang cài đặt thông báo của hệ điều hành.
    fn open_notification_settings(&self) -> PlatformOutcome;

    /// ビルドの事実メタデータを返します。
    /// Trả về siêu dữ liệu sự kiện của bản dựng.
    fn app_metadata(&self) -> AppMetadata;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outcome_helpers_reflect_each_variant() {
        assert!(SourceStatus::Active.is_active());
        assert!(!SourceStatus::Inactive.is_active());
        assert!(!SourceStatus::Unavailable.is_active());
        assert!(!SourceStatus::Unverified.is_active());
        assert!(ShortcutCheck::Available.is_available());
        assert!(!ShortcutCheck::Unverified.is_available());
        assert!(!ShortcutCheck::Conflict(ShortcutConflict::OsReserved).is_available());
        assert!(PlatformOutcome::Performed.is_performed());
        assert!(!PlatformOutcome::Unavailable.is_performed());
    }
}
