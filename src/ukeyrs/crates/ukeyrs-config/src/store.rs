//! 原子的な設定保存、改訂番号付き CAS、破損退避、プロセス間ロックです。
//! Lưu cấu hình nguyên tử, CAS theo bản sửa đổi, cách ly tệp hỏng và khóa giữa tiến trình.

use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

#[cfg(windows)]
use crate::fs_security::restrict_file;
use crate::fs_security::{lock_exclusive, open_lock_file, open_private_file, unlock};
use crate::paths::{ConfigPaths, PathError};
use crate::schema::{
    AppConfig, CONFIG_SCHEMA_VERSION, MAX_CONFIG_BYTES, SchemaError, parse_config_bytes,
    serialize_config,
};

static TEMP_COUNTER: AtomicU64 = AtomicU64::new(0);

/// 設定の読み込みに関する警告です。
/// Cảnh báo khi đọc cấu hình.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConfigWarning {
    /// 破損ファイルを退避し、既定値を使いました。
    /// Đã cách ly tệp hỏng và dùng giá trị mặc định.
    CorruptFileQuarantined {
        /// 退避先のファイルパス。
        /// Đường dẫn tệp cách ly.
        backup_path: PathBuf,
    },
    /// 設定ディレクトリが作り直され、改訂番号が最初から数え直されています。監視だけが報告します。
    /// Thư mục cấu hình đã được tạo lại nên số bản sửa đổi đếm lại từ đầu. Chỉ bộ theo dõi báo cảnh báo này.
    DirectoryReplaced,
    /// 旧スキーマから移行しました。
    /// Đã di trú từ lược đồ cũ.
    Migrated {
        /// 移行元スキーマバージョン。
        /// Phiên bản lược đồ nguồn.
        from: u32,
    },
}

/// 設定読み込みの結果です。
/// Kết quả đọc cấu hình.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadOutcome {
    /// 検証済みの設定。
    /// Cấu hình đã xác thực.
    pub config: AppConfig,
    /// 破損退避・移行などの警告。
    /// Cảnh báo cách ly tệp hỏng hoặc di trú.
    pub warning: Option<ConfigWarning>,
}

impl LoadOutcome {
    /// 改訂番号が小さくなっていても受け入れるべき設定かどうか。
    /// Cấu hình này có phải được nhận dù số bản sửa đổi nhỏ hơn hay không.
    #[must_use]
    pub const fn restarts_revisions(&self) -> bool {
        matches!(
            self.warning,
            Some(ConfigWarning::CorruptFileQuarantined { .. } | ConfigWarning::DirectoryReplaced)
        )
    }
}

/// 設定ストアのエラーです。
/// Lỗi của kho cấu hình.
#[derive(Debug)]
pub enum ConfigError {
    /// 入出力エラー。
    /// Lỗi vào/ra.
    Io(io::Error),
    /// スキーマ検証エラー。
    /// Lỗi xác thực lược đồ.
    Schema(SchemaError),
    /// 設定ディレクトリを解決できません。
    /// Không giải được thư mục cấu hình.
    Path(PathError),
    /// 改訂番号が一致せず更新を拒否しました。
    /// Từ chối cập nhật vì bản sửa đổi không khớp.
    RevisionConflict {
        /// 呼び出し元が期待した改訂番号。
        /// Bản sửa đổi nơi gọi kỳ vọng.
        expected: u64,
        /// ファイル上の実際の改訂番号。
        /// Bản sửa đổi thực tế trong tệp.
        actual: u64,
    },
    /// 改訂番号が上限に達しました。
    /// Bản sửa đổi đã đạt giới hạn.
    RevisionOverflow,
    /// 破損ファイルの退避に失敗しました。
    /// Không thể cách ly tệp hỏng.
    QuarantineFailed {
        /// 退避元のパス。
        /// Đường dẫn nguồn cần cách ly.
        source: PathBuf,
        /// 退避時の入出力エラー。
        /// Lỗi vào/ra khi cách ly.
        error: io::Error,
    },
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "config I/O error: {error}"),
            Self::Schema(error) => write!(f, "config validation error: {error}"),
            Self::Path(error) => write!(f, "config path error: {error}"),
            Self::RevisionConflict { expected, actual } => {
                write!(f, "revision conflict: expected {expected}, actual {actual}")
            }
            Self::RevisionOverflow => f.write_str("config revision overflow"),
            Self::QuarantineFailed { source, error } => {
                write!(f, "cannot quarantine {}: {error}", source.display())
            }
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<io::Error> for ConfigError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<SchemaError> for ConfigError {
    fn from(value: SchemaError) -> Self {
        Self::Schema(value)
    }
}

impl From<PathError> for ConfigError {
    fn from(value: PathError) -> Self {
        Self::Path(value)
    }
}

struct FileLock {
    file: fs::File,
}

impl Drop for FileLock {
    fn drop(&mut self) {
        unlock(&self.file);
    }
}

/// 原子的保存と改訂番号 CAS を行う設定ストアです。
/// Kho cấu hình thực hiện lưu nguyên tử và CAS theo bản sửa đổi.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigStore {
    paths: ConfigPaths,
}

impl ConfigStore {
    /// 指定パスでストアを作成します。
    /// Tạo kho với đường dẫn được chỉ định.
    #[must_use]
    pub fn new(paths: ConfigPaths) -> Self {
        Self { paths }
    }

    /// OS 既定の設定パスでストアを作成します。
    /// Tạo kho với đường dẫn cấu hình mặc định của OS.
    pub fn open_default() -> Result<Self, ConfigError> {
        Ok(Self::new(ConfigPaths::resolve()?))
    }

    /// 使用するパス一式を返します。
    /// Trả về bộ đường dẫn đang dùng.
    #[must_use]
    pub fn paths(&self) -> &ConfigPaths {
        &self.paths
    }

    /// 設定を読み込み、破損時は退避して既定値を返します。
    /// Đọc cấu hình, cách ly tệp hỏng và trả mặc định khi hỏng.
    pub fn load(&self) -> Result<LoadOutcome, ConfigError> {
        let _guard = self.acquire_lock()?;
        self.load_locked()
    }

    /// 改訂番号を確認して更新し、原子的に保存します。
    /// Kiểm tra bản sửa đổi rồi cập nhật và lưu nguyên tử.
    pub fn update<F>(&self, expected_revision: u64, mutate: F) -> Result<AppConfig, ConfigError>
    where
        F: FnOnce(&mut AppConfig) -> Result<(), ConfigError>,
    {
        let _guard = self.acquire_lock()?;
        let current = self.load_locked()?.config;
        if current.revision != expected_revision {
            return Err(ConfigError::RevisionConflict {
                expected: expected_revision,
                actual: current.revision,
            });
        }
        let mut next = current.clone();
        mutate(&mut next)?;
        next.schema_version = CONFIG_SCHEMA_VERSION;
        next.revision = current
            .revision
            .checked_add(1)
            .ok_or(ConfigError::RevisionOverflow)?;
        next.validate()?;
        let bytes = serialize_config(&next)?;
        self.write_atomic(&bytes)?;
        Ok(next)
    }

    fn acquire_lock(&self) -> Result<FileLock, ConfigError> {
        self.paths.ensure_dir()?;
        let file = open_lock_file(&self.paths.lock_file())?;
        lock_exclusive(&file)?;
        Ok(FileLock { file })
    }

    fn load_locked(&self) -> Result<LoadOutcome, ConfigError> {
        let path = self.paths.config_file();
        let metadata = match fs::metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(LoadOutcome {
                    config: AppConfig::default(),
                    warning: None,
                });
            }
            Err(error) => return Err(error.into()),
        };
        if metadata.len() > MAX_CONFIG_BYTES as u64 {
            return self.quarantine_and_default(&path);
        }
        let bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(LoadOutcome {
                    config: AppConfig::default(),
                    warning: None,
                });
            }
            Err(error) => return Err(error.into()),
        };
        match parse_config_bytes(&bytes) {
            Ok(parsed) => Ok(LoadOutcome {
                config: parsed.config,
                warning: parsed
                    .migrated_from
                    .map(|from| ConfigWarning::Migrated { from }),
            }),
            Err(_) => self.quarantine_and_default(&path),
        }
    }

    fn quarantine_and_default(&self, path: &Path) -> Result<LoadOutcome, ConfigError> {
        let backup = self.quarantine_path(path);
        fs::rename(path, &backup).map_err(|error| ConfigError::QuarantineFailed {
            source: path.to_path_buf(),
            error,
        })?;
        Ok(LoadOutcome {
            config: AppConfig::default(),
            warning: Some(ConfigWarning::CorruptFileQuarantined {
                backup_path: backup,
            }),
        })
    }

    fn quarantine_path(&self, path: &Path) -> PathBuf {
        let base = path.with_extension("json.corrupt");
        if !base.exists() {
            return base;
        }
        let mut index = 1_u32;
        loop {
            let candidate = PathBuf::from(format!("{}.{}", base.display(), index));
            if !candidate.exists() {
                return candidate;
            }
            index = index.saturating_add(1);
        }
    }

    fn write_atomic(&self, bytes: &[u8]) -> Result<(), ConfigError> {
        let dir = self.paths.config_dir();
        let target = self.paths.config_file();
        let counter = TEMP_COUNTER.fetch_add(1, Ordering::Relaxed);
        let temporary = dir.join(format!(
            ".config.json.tmp.{}.{}",
            std::process::id(),
            counter
        ));
        let result = (|| -> Result<(), ConfigError> {
            let mut file = open_private_file(&temporary, true)?;
            file.write_all(bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&temporary, &target)?;
            #[cfg(unix)]
            {
                // ディレクトリ同期は一部ファイルシステムで失敗し得るためベストエフォートにします。
                // Đồng bộ thư mục có thể lỗi trên một số hệ tệp nên chỉ thực hiện nỗ lực tốt nhất.
                if let Ok(handle) = fs::File::open(dir) {
                    let _ = handle.sync_all();
                }
            }
            #[cfg(windows)]
            {
                restrict_file(&target)?;
            }
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
        result
    }
}
