//! セッションのホストイベントとキー配送方針です。
//! Sự kiện chủ phiên và chính sách giao phím cho phiên.

/// 入力が有効なときに渡されるホストコマンドです。
/// Lệnh chủ phiên được giao khi đang có vùng soạn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum HostCommand {
    /// 未分類のアプリケーションコマンドです。
    /// Lệnh ứng dụng chưa phân loại.
    Other = 0,
    /// Enter または Return。
    /// Phím Enter hoặc Return.
    Enter = 1,
    /// Tab キー。
    /// Phím Tab.
    Tab = 2,
    /// 左矢印。
    /// Mũi tên trái.
    ArrowLeft = 3,
    /// 右矢印。
    /// Mũi tên phải.
    ArrowRight = 4,
    /// 上矢印。
    /// Mũi tên lên.
    ArrowUp = 5,
    /// 下矢印。
    /// Mũi tên xuống.
    ArrowDown = 6,
    /// Escape キー。
    /// Phím Esc.
    Escape = 7,
    /// アプリケーションのショートカット組合せです。
    /// Tổ hợp phím tắt ứng dụng.
    Shortcut = 8,
}

impl HostCommand {
    /// ABI 整数をホストコマンドへ変換します。
    /// Chuyển số nguyên ABI thành lệnh chủ phiên.
    #[must_use]
    pub const fn from_abi(value: u32) -> Self {
        match value {
            1 => Self::Enter,
            2 => Self::Tab,
            3 => Self::ArrowLeft,
            4 => Self::ArrowRight,
            5 => Self::ArrowUp,
            6 => Self::ArrowDown,
            7 => Self::Escape,
            8 => Self::Shortcut,
            _ => Self::Other,
        }
    }

    /// このコマンドの安定した ABI 整数です。
    /// Số nguyên ABI ổn định cho lệnh này.
    #[must_use]
    pub const fn as_abi(self) -> u32 {
        self as u32
    }
}

/// イベント優先表に従うホスト通知またはコマンドです。
/// Thông báo hoặc lệnh chủ phiên theo bảng ưu tiên sự kiện.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostEvent {
    /// フィールドが機密かどうかを報告しました。
    /// Trường báo trạng thái nhạy cảm.
    SensitiveField {
        /// 機密フィールドが有効な間は true です。
        /// True khi trường nhạy cảm còn hoạt động.
        active: bool,
    },
    /// 旧領域の所有権が終了しました（確定、取消、クライアント切替）。
    /// Quyền sở hữu vùng cũ đã kết thúc (chốt, hủy, đổi client).
    OwnershipLost,
    /// このセッションで新しい所有権が開始されました。
    /// Quyền sở hữu mới bắt đầu cho phiên này.
    OwnershipAcquired,
    /// フォーカス、カーソル、入力元が移動する可能性があり、ホスト許可時のみ確定します。
    /// Focus, con trỏ hoặc nguồn có thể chuyển; chỉ chốt khi chủ phiên cho phép.
    FocusWillChange {
        /// ホストが旧入力を確定することを許可するか。
        /// Chủ phiên có cho phép chốt vùng soạn cũ không.
        host_allows_commit: bool,
    },
    /// 登録済みベトナム語／英語ホットキーがこのセッションへ渡されました。
    /// Phím tắt Việt/Anh đã đăng ký được giao tới phiên này.
    ModeToggle {
        /// 要求されたベトナム語モードです。
        /// Chế độ Việt được yêu cầu.
        viet_key: bool,
        /// 無視すべき自動連続キー押下では true です。
        /// True cho sự kiện tự lặp do giữ phím cần bỏ qua.
        auto_repeat: bool,
    },
    /// ホストが既知の受容済み接頭辞長で入力を拒否しました。
    /// Chủ phiên từ chối vùng soạn với độ dài tiền tố đã nhận.
    CompositionRejected {
        /// ホストが受容したと報告した描画スカラー数です。
        /// Số điểm mã chủ phiên báo đã nhận.
        host_accepted_scalars: usize,
    },
    /// Enter、Tab、矢印、ショートカットなどのアプリコマンドです。
    /// Lệnh ứng dụng như Enter, Tab, mũi tên hoặc phím tắt.
    Command {
        /// コマンド分類です。
        /// Phân loại lệnh.
        kind: HostCommand,
        /// 明示的なホスト取消は暗黙確定より優先されます。
        /// Hủy rõ ràng từ chủ phiên được ưu tiên hơn chốt ngầm.
        host_cancel: bool,
    },
    /// 貼り付けが発生し、貼り付け内容をキー解析へ通してはいけません。
    /// Thao tác dán xảy ra; nội dung dán không bao giờ đi qua phân tích phím gõ.
    Paste,
    /// 入力中の単語を元のキーへ戻し、入力を継続します。
    /// Trả từ đang soạn về phím gốc và tiếp tục soạn.
    RestoreKeys,
    /// その他のホスト通知です。
    /// Thông báo chủ phiên khác.
    Other,
}

/// ブリッジが 1 回のキー呼び出しに要求する方針です。
/// Chính sách cầu nối yêu cầu cho một lần nhận phím.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct KeyPolicy {
    /// 単語終端の区切り文字をアプリへ戻す代わりに自身で挿入・消費します。その区切りキーをアプリケーションへ返しません。
    /// Tự chèn và tiêu thụ dấu phân cách kết thúc từ thay vì giao phím đó lại cho ứng dụng.
    pub insert_separators: bool,
}
