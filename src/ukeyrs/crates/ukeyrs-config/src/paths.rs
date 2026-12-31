//! OS 別の設定ディレクトリと IPC エンドポイント解決です。
//! Giải đường dẫn thư mục cấu hình và điểm cuối IPC theo hệ điều hành.

use std::env;
use std::ffi::OsString;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

use crate::fs_security::ensure_private_dir;
use crate::ipc::IpcEndpoint;

/// 設定ディレクトリ解決エラーです。
/// Lỗi giải thư mục cấu hình.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathError {
    /// ホームディレクトリまたは AppData が見つかりません。
    /// Không tìm thấy thư mục người dùng hoặc AppData.
    MissingUserDirectory,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingUserDirectory => {
                f.write_str("cannot resolve the user configuration directory")
            }
        }
    }
}

impl std::error::Error for PathError {}

/// OS 別の設定ディレクトリ・ファイル・ロック・IPC のパス一式です。
/// Bộ đường dẫn thư mục, tệp, khóa và IPC của cấu hình theo OS.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigPaths {
    config_dir: PathBuf,
}

impl ConfigPaths {
    /// 環境変数と OS 慣例から設定パスを解決します。
    /// Giải đường dẫn cấu hình từ biến môi trường và quy ước OS.
    pub fn resolve() -> Result<Self, PathError> {
        Self::resolve_from(|key| env::var_os(key))
    }

    /// 指定した環境変数参照関数から設定パスを解決します。
    /// Giải đường dẫn cấu hình từ hàm tra biến môi trường được truyền vào.
    pub fn resolve_from<F>(lookup: F) -> Result<Self, PathError>
    where
        F: Fn(&str) -> Option<OsString>,
    {
        let non_empty = |key: &str| lookup(key).filter(|value| !value.as_os_str().is_empty());
        if let Some(override_dir) = non_empty("UKEYRS_CONFIG_DIR") {
            return Ok(Self::from_dir(PathBuf::from(override_dir)));
        }
        #[cfg(target_os = "macos")]
        {
            let home = non_empty("HOME").ok_or(PathError::MissingUserDirectory)?;
            let dir = PathBuf::from(home)
                .join("Library/Application Support")
                .join("UKeyRs");
            Ok(Self::from_dir(dir))
        }
        #[cfg(target_os = "windows")]
        {
            if let Some(appdata) = non_empty("APPDATA") {
                return Ok(Self::from_dir(PathBuf::from(appdata).join("UKeyRs")));
            }
            let profile = non_empty("USERPROFILE").ok_or(PathError::MissingUserDirectory)?;
            let dir = PathBuf::from(profile)
                .join("AppData")
                .join("Roaming")
                .join("UKeyRs");
            Ok(Self::from_dir(dir))
        }
        #[cfg(not(any(target_os = "macos", target_os = "windows")))]
        {
            if let Some(xdg) = non_empty("XDG_CONFIG_HOME") {
                return Ok(Self::from_dir(PathBuf::from(xdg).join("ukeyrs")));
            }
            let home = non_empty("HOME").ok_or(PathError::MissingUserDirectory)?;
            Ok(Self::from_dir(
                PathBuf::from(home).join(".config").join("ukeyrs"),
            ))
        }
    }

    /// 指定ディレクトリを設定ディレクトリとして使います。
    /// Dùng thư mục được chỉ định làm thư mục cấu hình.
    #[must_use]
    pub fn from_dir(dir: impl Into<PathBuf>) -> Self {
        Self {
            config_dir: dir.into(),
        }
    }

    /// 設定ディレクトリを返します。
    /// Trả về thư mục cấu hình.
    #[must_use]
    pub fn config_dir(&self) -> &Path {
        &self.config_dir
    }

    /// 設定ファイルのパスを返します。
    /// Trả về đường dẫn tệp cấu hình.
    #[must_use]
    pub fn config_file(&self) -> PathBuf {
        self.config_dir.join("config.json")
    }

    /// プロセス間ロックファイルのパスを返します。
    /// Trả về đường dẫn tệp khóa giữa các tiến trình.
    #[must_use]
    pub fn lock_file(&self) -> PathBuf {
        self.config_dir.join("config.lock")
    }

    /// 設定同期 IPC の末端を返します。
    /// Trả về điểm cuối IPC đồng bộ cấu hình.
    #[must_use]
    pub fn ipc_endpoint(&self) -> IpcEndpoint {
        #[cfg(unix)]
        {
            IpcEndpoint::unix_socket(self.config_dir.join("ipc.sock"))
        }
        #[cfg(windows)]
        {
            let hash = fnv1a64(&self.config_dir.to_string_lossy());
            IpcEndpoint::named_pipe(&format!("ukeyrs-config-{hash:016x}"))
        }
        #[cfg(not(any(unix, windows)))]
        {
            IpcEndpoint::unix_socket(self.config_dir.join("ipc.sock"))
        }
    }

    /// 設定ディレクトリを作成し、現在ユーザーのみアクセス可能にします。
    /// Tạo thư mục cấu hình và giới hạn quyền chỉ người dùng hiện tại.
    pub fn ensure_dir(&self) -> io::Result<()> {
        ensure_private_dir(&self.config_dir)
    }
}

#[cfg(windows)]
fn fnv1a64(text: &str) -> u64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}
