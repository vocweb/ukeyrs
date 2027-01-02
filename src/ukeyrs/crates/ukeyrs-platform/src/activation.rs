//! 入力ソースを有効化してよいかを決める、OS に依存しない規則です。
//! Quy tắc độc lập với hệ điều hành để quyết định có được kích hoạt nguồn nhập hay không.

use crate::SourceStatus;

/// 有効化を求める理由です。
/// Lý do yêu cầu kích hoạt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActivationReason {
    /// 新規インストール直後の 1 回だけの要求です。
    /// Yêu cầu một lần duy nhất ngay sau khi cài mới.
    FreshInstall,
    /// 利用者が修復を選びました。
    /// Người dùng chọn sửa.
    UserRepair,
}

/// 有効化の結果です。
/// Kết quả kích hoạt.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActivationOutcome {
    /// 正しいソースが選択され、サービスも応答しました。
    /// Đúng nguồn đang được chọn và dịch vụ đã phản hồi.
    Ready,
    /// 選択は確認しましたが、サービスの応答を待っています。
    /// Đã xác nhận nguồn được chọn nhưng còn chờ dịch vụ phản hồi.
    Pending,
    /// OS 上で利用者の操作が必要です。
    /// Cần người dùng thao tác trên hệ điều hành.
    NeedsUser,
    /// 利用者がソースを変えたため中止しました。
    /// Đã dừng vì người dùng đổi nguồn.
    Cancelled,
    /// この OS では未対応です。
    /// Hệ điều hành này chưa được hỗ trợ.
    Unsupported,
    /// OS API が失敗しました。
    /// API hệ điều hành báo lỗi.
    Failed(String),
}

/// 1 回の試行を識別し、遅れて届いた古い応答を区別します。
/// Định danh một lần thử để phân biệt phản hồi cũ đến muộn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ActivationTicket(u64);

/// プロセス内の有効化状態です。自動の要求は 1 回だけ受け付けます。
/// Trạng thái kích hoạt trong tiến trình. Yêu cầu tự động chỉ được nhận một lần.
#[derive(Debug, Default)]
pub struct Activation {
    attempts: u64,
    outcome: Option<ActivationOutcome>,
}

impl Activation {
    /// OS を呼び出してよい場合だけチケットを返します。
    /// Chỉ trả vé khi được phép gọi hệ điều hành.
    pub fn begin(
        &mut self,
        reason: ActivationReason,
        status: SourceStatus,
    ) -> Option<ActivationTicket> {
        // 自動の切替は、別のソースが選択中だと確認でき、まだ何も試していないときに限ります。
        // Chỉ tự chuyển khi xác nhận được nguồn khác đang chọn và chưa có lần thử nào.
        if reason == ActivationReason::FreshInstall
            && (self.attempts != 0 || status != SourceStatus::Inactive)
        {
            return None;
        }
        self.attempts += 1;
        self.outcome = None;
        Some(ActivationTicket(self.attempts))
    }

    /// 最新の試行の結果だけを記録します。古い応答なら `false` を返します。
    /// Chỉ ghi kết quả của lần thử mới nhất. Trả `false` với phản hồi cũ.
    pub fn finish(&mut self, ticket: ActivationTicket, outcome: ActivationOutcome) -> bool {
        if ticket.0 != self.attempts || self.outcome == Some(ActivationOutcome::Cancelled) {
            return false;
        }
        self.outcome = Some(outcome);
        true
    }

    /// サービスの応答を反映します。選択中のソースも同時に確認できた場合だけ準備完了にします。
    /// Nhận phản hồi của dịch vụ. Chỉ báo sẵn sàng khi đồng thời xác nhận đúng nguồn đang chọn.
    pub fn service_responded(&mut self, ticket: ActivationTicket, status: SourceStatus) -> bool {
        if self.outcome != Some(ActivationOutcome::Pending) {
            return false;
        }
        self.finish(
            ticket,
            match status {
                SourceStatus::Active => ActivationOutcome::Ready,
                SourceStatus::Inactive => ActivationOutcome::Cancelled,
                SourceStatus::Unavailable | SourceStatus::Unverified => return false,
            },
        )
    }

    /// 最新の試行の結果です。
    /// Kết quả của lần thử mới nhất.
    #[must_use]
    pub const fn outcome(&self) -> Option<&ActivationOutcome> {
        self.outcome.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ActivationReason::{FreshInstall, UserRepair};

    #[test]
    fn fresh_install_is_tried_once_and_never_from_an_unclear_state() {
        for status in [
            SourceStatus::Active,
            SourceStatus::Unavailable,
            SourceStatus::Unverified,
        ] {
            assert_eq!(Activation::default().begin(FreshInstall, status), None);
        }
        let mut activation = Activation::default();
        assert!(
            activation
                .begin(FreshInstall, SourceStatus::Inactive)
                .is_some()
        );
        assert_eq!(activation.begin(FreshInstall, SourceStatus::Inactive), None);

        let mut activation = Activation::default();
        assert!(
            activation
                .begin(UserRepair, SourceStatus::Unverified)
                .is_some()
        );
        assert_eq!(activation.begin(FreshInstall, SourceStatus::Inactive), None);
    }

    #[test]
    fn late_answers_of_a_replaced_attempt_are_ignored() {
        let mut activation = Activation::default();
        let old = activation
            .begin(FreshInstall, SourceStatus::Inactive)
            .unwrap();
        assert!(activation.finish(old, ActivationOutcome::Pending));
        let new = activation
            .begin(UserRepair, SourceStatus::Inactive)
            .unwrap();
        assert!(!activation.finish(old, ActivationOutcome::Ready));
        assert!(activation.finish(new, ActivationOutcome::Pending));
        assert!(!activation.service_responded(old, SourceStatus::Active));
        assert_eq!(activation.outcome(), Some(&ActivationOutcome::Pending));
        assert!(activation.service_responded(new, SourceStatus::Active));
        assert_eq!(activation.outcome(), Some(&ActivationOutcome::Ready));
    }

    #[test]
    fn ready_needs_both_the_source_and_the_service() {
        let mut activation = Activation::default();
        let ticket = activation
            .begin(FreshInstall, SourceStatus::Inactive)
            .unwrap();
        assert!(!activation.service_responded(ticket, SourceStatus::Active));
        assert!(activation.finish(ticket, ActivationOutcome::Pending));
        assert!(!activation.service_responded(ticket, SourceStatus::Unverified));
        assert!(activation.service_responded(ticket, SourceStatus::Inactive));
        assert_eq!(activation.outcome(), Some(&ActivationOutcome::Cancelled));
        assert!(!activation.finish(ticket, ActivationOutcome::Ready));
    }
}
