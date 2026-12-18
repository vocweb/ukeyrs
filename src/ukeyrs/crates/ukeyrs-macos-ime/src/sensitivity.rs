//! macOS で観測できる信号からセッション保護の判断を導きます。
//! Suy ra quyết định bảo vệ phiên từ các tín hiệu quan sát được trên macOS.

/// macOS で観測できる保護関連の信号です。
/// Tín hiệu bảo vệ quan sát được trên macOS.
///
/// IMK/AppKit は現在のフィールドがパスワードかを示す API を持ちません。
/// グローバルな Secure Input フラグもフィールド固有の信号ではないため入力に使いません。
/// IMK/AppKit không có API cho biết trường hiện tại là mật khẩu. Cờ Secure Input
/// toàn máy cũng không phải tín hiệu theo từng trường nên không dùng làm đầu vào.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SensitivitySignal {
    /// クライアントが有効化されました。
    /// Client được kích hoạt.
    Activated {
        /// Unicode 入力に対応するクライアントか。
        /// Client có hỗ trợ nhập Unicode hay không.
        supports_unicode: bool,
        /// 入力ソースが UKeyRs として有効か。
        /// Nguồn nhập có đang hoạt động là UKeyRs hay không.
        source_active: bool,
    },
    /// 現在クライアントが非アクティブになりました。
    /// Client hiện tại ngừng hoạt động.
    Deactivated,
    /// クライアントが変更または喪失しました。
    /// Client đã đổi hoặc bị mất.
    ClientChanged,
    /// ホストが明示的に確定を要求しました。
    /// Chủ phiên yêu cầu chốt rõ ràng.
    CommitRequested,
    /// 入力ソースが UKeyRs から離れました。
    /// Nguồn nhập rời khỏi UKeyRs.
    SourceInactive,
}

/// 信号に対する保護判断です。
/// Quyết định bảo vệ cho một tín hiệu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SensitivityDecision {
    /// コアの一時状態を破棄するか。
    /// Có xóa trạng thái tạm của lõi hay không.
    pub reset_session: bool,
    /// 現在クライアントの marked text を空にするか。
    /// Có xóa marked text của client hiện tại hay không.
    pub clear_marked: bool,
    /// 現在クライアントへテキストを挿入してよいか。
    /// Có được chèn văn bản vào client hiện tại hay không.
    pub allow_insert: bool,
    /// 現在クライアントへ書き込みを許可するか。
    /// Có cho phép ghi vào client hiện tại hay không.
    pub allow_writes: bool,
}

/// 観測信号を保護判断へ変換します。
/// Chuyển tín hiệu quan sát thành quyết định bảo vệ.
#[must_use]
pub const fn decide(signal: SensitivitySignal) -> SensitivityDecision {
    match signal {
        SensitivitySignal::Activated {
            supports_unicode,
            source_active,
        } => {
            if supports_unicode && source_active {
                SensitivityDecision {
                    reset_session: true,
                    clear_marked: false,
                    allow_insert: false,
                    allow_writes: true,
                }
            } else {
                SensitivityDecision {
                    reset_session: true,
                    clear_marked: false,
                    allow_insert: false,
                    allow_writes: false,
                }
            }
        }
        SensitivitySignal::Deactivated => SensitivityDecision {
            reset_session: true,
            clear_marked: true,
            allow_insert: false,
            allow_writes: false,
        },
        SensitivitySignal::ClientChanged => SensitivityDecision {
            reset_session: true,
            clear_marked: false,
            allow_insert: false,
            allow_writes: false,
        },
        SensitivitySignal::CommitRequested => SensitivityDecision {
            reset_session: false,
            clear_marked: false,
            allow_insert: true,
            allow_writes: true,
        },
        SensitivitySignal::SourceInactive => SensitivityDecision {
            reset_session: true,
            clear_marked: false,
            allow_insert: false,
            allow_writes: false,
        },
    }
}

/// クライアントが保護により書き込み不可か返します。
/// Trả về client có bị cấm ghi do bảo vệ hay không.
#[must_use]
pub const fn is_protected(supports_unicode: bool, source_active: bool) -> bool {
    !supports_unicode || !source_active
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sensitive_field_protection_never_inserts_old_text() {
        let changed = decide(SensitivitySignal::ClientChanged);
        assert!(changed.reset_session);
        assert!(!changed.allow_insert);
        assert!(!changed.allow_writes);
        assert!(!changed.clear_marked);

        let deactivated = decide(SensitivitySignal::Deactivated);
        assert!(deactivated.reset_session);
        assert!(deactivated.clear_marked);
        assert!(!deactivated.allow_insert);

        let inactive = decide(SensitivitySignal::SourceInactive);
        assert!(inactive.reset_session);
        assert!(!inactive.clear_marked);
        assert!(!inactive.allow_writes);
    }

    #[test]
    fn ordinary_activation_and_commit_are_allowed() {
        let activated = decide(SensitivitySignal::Activated {
            supports_unicode: true,
            source_active: true,
        });
        assert!(activated.reset_session);
        assert!(activated.allow_writes);
        assert!(!activated.allow_insert);
        let commit = decide(SensitivitySignal::CommitRequested);
        assert!(commit.allow_insert);
        assert!(commit.allow_writes);
    }

    #[test]
    fn unsupported_or_inactive_client_is_protected() {
        assert!(is_protected(false, true));
        assert!(is_protected(true, false));
        assert!(!is_protected(true, true));
        let restricted = decide(SensitivitySignal::Activated {
            supports_unicode: false,
            source_active: true,
        });
        assert!(!restricted.allow_writes);
    }
}
