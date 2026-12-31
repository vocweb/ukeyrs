//! IMK と AppKit のライフサイクル信号を状態遷移へ写像します。
//! Ánh xạ tín hiệu vòng đời IMK và AppKit sang chuyển trạng thái.

/// ホストから観測したライフサイクル信号です。
/// Tín hiệu vòng đời quan sát từ chủ phiên.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HostSignal {
    /// サーバーが有効化されました。
    /// Server được kích hoạt.
    Activate,
    /// サーバーが非アクティブになりました。
    /// Server ngừng hoạt động.
    Deactivate,
    /// クライアントが切り替わったか失われました。
    /// Client đã đổi hoặc bị mất.
    ClientChanged,
    /// ホストが明示的に構成の確定を要求しました。
    /// Chủ phiên yêu cầu chốt vùng soạn rõ ràng.
    CommitComposition,
    /// 入力ソースが UKeyRs から離れました。
    /// Nguồn nhập rời khỏi UKeyRs.
    SourceInactive,
    /// 入力ソースが UKeyRs として再び有効になりました。
    /// Nguồn nhập UKeyRs hoạt động trở lại.
    SourceActive,
}

/// 信号に対する状態遷移の結果です。
/// Kết quả chuyển trạng thái cho một tín hiệu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostSignalOutcome {
    /// コアと構成状態を破棄するか。
    /// Có xóa lõi và trạng thái soạn hay không.
    pub reset_session: bool,
    /// 現在所有テキストを確定して挿入するか。
    /// Có chốt văn bản đang sở hữu để chèn hay không.
    pub commit_text: bool,
    /// 現在クライアントの marked text を空にするか。
    /// Có xóa marked text của client hiện tại hay không.
    pub clear_marked: bool,
    /// 書き込み可能な状態か。
    /// Có ở trạng thái cho phép ghi hay không.
    pub allow_writes: bool,
}

/// 信号・構成有無・検証状態から遷移結果を決めます。
/// Quyết định chuyển trạng thái từ tín hiệu, trạng thái soạn và xác minh.
#[must_use]
pub const fn decide(
    signal: HostSignal,
    composing: bool,
    verified: bool,
    source_active: bool,
) -> HostSignalOutcome {
    match signal {
        HostSignal::Activate => HostSignalOutcome {
            reset_session: true,
            commit_text: false,
            clear_marked: false,
            allow_writes: true,
        },
        HostSignal::Deactivate => HostSignalOutcome {
            reset_session: true,
            commit_text: false,
            clear_marked: composing && verified,
            allow_writes: false,
        },
        HostSignal::ClientChanged => HostSignalOutcome {
            reset_session: true,
            commit_text: false,
            clear_marked: false,
            allow_writes: false,
        },
        HostSignal::CommitComposition => HostSignalOutcome {
            reset_session: composing && verified,
            commit_text: composing && verified,
            clear_marked: false,
            allow_writes: false,
        },
        HostSignal::SourceInactive => HostSignalOutcome {
            reset_session: true,
            commit_text: false,
            clear_marked: false,
            allow_writes: false,
        },
        HostSignal::SourceActive => HostSignalOutcome {
            reset_session: false,
            commit_text: false,
            clear_marked: false,
            allow_writes: source_active && verified,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_request_commits_only_when_current_client_is_verified() {
        let outcome = decide(HostSignal::CommitComposition, true, true, true);
        assert!(outcome.commit_text);
        assert!(outcome.reset_session);
        let stale = decide(HostSignal::CommitComposition, true, false, true);
        assert!(!stale.commit_text);
        let empty = decide(HostSignal::CommitComposition, false, true, true);
        assert!(!empty.commit_text);
    }

    #[test]
    fn deactivate_and_client_change_never_commit() {
        assert!(!decide(HostSignal::Deactivate, true, true, true).commit_text);
        let changed = decide(HostSignal::ClientChanged, true, true, true);
        assert!(!changed.commit_text);
        assert!(!changed.clear_marked);
        assert!(!changed.allow_writes);
    }

    #[test]
    fn source_inactive_resets_without_writing() {
        let inactive = decide(HostSignal::SourceInactive, true, true, false);
        assert!(inactive.reset_session);
        assert!(!inactive.commit_text);
        assert!(!inactive.clear_marked);
        let active = decide(HostSignal::SourceActive, false, true, true);
        assert!(active.allow_writes);
    }
}
