//! Đích khởi động từ dòng lệnh hoặc tín hiệu đơn phiên.
//! コマンドライン・単一インスタンス通知の起動先。

/// Đích khởi động được chỉ định từ dòng lệnh hoặc tín hiệu.
/// コマンドライン・通知から指定された起動先。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartupTarget {
    /// Bảng điều khiển.
    /// 操作パネル。
    Main,
    /// Cửa sổ cài đặt.
    /// 設定ウィンドウ。
    Settings,
    /// Thông tin ứng dụng.
    /// アプリ情報。
    About,
}

impl StartupTarget {
    /// Chuỗi ổn định ghi vào tệp tín hiệu.
    /// シグナルファイルへ書く安定文字列。
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Main => "main",
            Self::Settings => "settings",
            Self::About => "about",
        }
    }

    /// Chuyển chuỗi thành đích khởi động.
    /// 文字列から起動先へ変換する。
    #[must_use]
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "main" => Some(Self::Main),
            "settings" => Some(Self::Settings),
            "about" => Some(Self::About),
            _ => None,
        }
    }

    /// Phân tích `--open <target>` từ tham số dòng lệnh.
    /// コマンドライン引数から `--open <target>` を解析する。
    pub fn parse_args<I>(args: I) -> Option<Self>
    where
        I: IntoIterator<Item = String>,
    {
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            if arg == "--open" {
                return args.next().and_then(|value| Self::parse(&value));
            }
        }
        None
    }
}
