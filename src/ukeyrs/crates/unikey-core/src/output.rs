//! 各キーまたはホストイベントで返すコア決定型です。
//! Các kiểu quyết định lõi trả về cho mỗi phím hoặc sự kiện chủ phiên.

use crate::events::HostCommand;
use crate::limits::LimitReason;

/// 1 キーまたはホストイベント処理で生成される論理決定です。
/// Quyết định logic được tạo ra khi xử lý một phím hoặc sự kiện chủ phiên.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventOutcome {
    /// キーが所有中の入力プレビューを更新しました。
    /// Phím đã cập nhật bản xem trước vùng soạn đang sở hữu.
    Compose,
    /// 区切り文字をホストへ渡す前に所有単語を確定します。
    /// Chốt từ đang sở hữu trước khi giao dấu phân cách cho chủ phiên.
    CommitBeforeSeparator,
    /// 所有単語を確定し、区切り文字も出力内で消費します。
    /// Chốt từ đang sở hữu và tiêu thụ luôn dấu phân cách trong đầu ra.
    CommitIncludingSeparator,
    /// 所有単語を確定し、ホストコマンドを 1 回だけ通します。
    /// Chốt từ đang sở hữu rồi giao lệnh chủ phiên đúng một lần.
    CommitAndHandCommand(HostCommand),
    /// フォーカスまたは領域移動前に所有単語を確定します。
    /// Chốt từ đang sở hữu trước khi chuyển ô hoặc vùng soạn.
    CommitBeforeMove,
    /// ホストがキーまたはコマンドを直接処理します。
    /// Chủ phiên tự xử lý phím hoặc lệnh này.
    HandledByApp,
    /// ベトナム語モードが 1 回変更されました。
    /// Chế độ Việt đã đổi đúng một lần.
    ModeChanged {
        /// ベトナム語入力モードが現在有効かどうか。
        /// Chế độ soạn tiếng Việt hiện có hoạt động không.
        viet_key: bool,
    },
    /// 明示取消、所有権喪失、保護により状態を破棄しました。
    /// Hủy rõ ràng, mất quyền hoặc bảo vệ đã dọn trạng thái.
    Canceled,
    /// ホストが入力を拒否したため一時状態を破棄しました。
    /// Chủ phiên từ chối vùng soạn; trạng thái tạm đã bị bỏ.
    CompositionRejected,
    /// 機密フィールドが有効で入力を処理しません。
    /// Trường nhạy cảm đang bật và đầu vào không được xử lý.
    Protected,
    /// 貼り付けイベントをキー解析せずに通過させました。
    /// Sự kiện dán được chuyển tiếp mà không phân tích thành phím gõ.
    PastePassThrough,
    /// 公開制限に達したため、有効な所有テキストを確定しました。
    /// Giới hạn công bố đã chạm; văn bản hợp lệ đang sở hữu đã được chốt.
    LimitReached(LimitReason),
    /// イベントを無視しました（自動連続のモードホットキーなど）。
    /// Sự kiện bị bỏ qua (ví dụ phím tắt đổi chế độ tự lặp).
    Ignored,
}

impl EventOutcome {
    /// 結果識別子の安定した ABI 整数です。
    /// Số nguyên ABI ổn định cho mã phân biệt kết quả.
    #[must_use]
    pub const fn code(self) -> u32 {
        match self {
            Self::Compose => 1,
            Self::CommitBeforeSeparator => 2,
            Self::CommitIncludingSeparator => 3,
            Self::CommitAndHandCommand(_) => 4,
            Self::HandledByApp => 5,
            Self::ModeChanged { .. } => 6,
            Self::Canceled => 7,
            Self::CompositionRejected => 8,
            Self::Protected => 9,
            Self::PastePassThrough => 10,
            Self::LimitReached(_) => 11,
            Self::Ignored => 12,
            Self::CommitBeforeMove => 13,
        }
    }
}

/// セッション処理が返す結果スナップショットです。`text` は所有領域の現行完全な置換テキストです。次のセッション変更呼び出しまで有効です。
/// Ảnh chụp kết quả do phiên xử lý trả về. `text` là văn bản thay thế đầy đủ hiện tại cho vùng đang sở hữu. Nó hợp lệ tới lần gọi làm thay đổi phiên kế tiếp.
#[derive(Debug, Clone, Copy)]
pub struct CoreOutput<'a> {
    /// 所有領域の完全な UTF-8 置換テキストです。
    /// Toàn bộ văn bản UTF-8 thay thế của vùng đang sở hữu.
    pub text: &'a str,
    /// ブリッジ向けの論理決定です。
    /// Quyết định logic cho cầu nối.
    pub outcome: EventOutcome,
    /// ブリッジがキー／イベントを使用済みとして扱うか。
    /// Cho biết cầu nối có phải coi phím/sự kiện đã được dùng hay không.
    pub consumed: bool,
    /// ホストが `text` を確定し入力を終えるべきか。
    /// Cho biết chủ phiên có nên chốt `text` và kết thúc vùng soạn ngay không.
    pub finalize: bool,
    /// ホストが所有中の入力を破棄すべきか。
    /// Cho biết chủ phiên có phải bỏ vùng soạn đang sở hữu không.
    pub cancel: bool,
    /// 元のキーまたはコマンドをアプリへ渡すべきか。
    /// Cho biết phím hoặc lệnh gốc có phải chuyển cho ứng dụng không.
    pub pass_through: bool,
    /// このイベント処理中に公開制限に達したか。
    /// Giới hạn công bố đã chạm khi xử lý sự kiện này.
    pub limit: Option<LimitReason>,
    /// このイベント処理後のベトナム語モードです。
    /// Chế độ Việt sau khi xử lý sự kiện này.
    pub mode_viet: bool,
    /// 入力拒否時にホストが受け入れたスカラー数です。
    /// Số điểm mã chủ phiên đã nhận khi vùng soạn bị từ chối.
    pub accepted_scalars: usize,
    /// このイベント後もセッションが空でない入力を所有するか。
    /// Phiên có còn sở hữu vùng soạn khác rỗng sau sự kiện này không.
    pub composing: bool,
}

/// セッション利用側の呼び出し元向け別名です。
/// Tên bí danh dùng cho nơi gọi phía phiên.
pub type SessionOutput<'a> = CoreOutput<'a>;
