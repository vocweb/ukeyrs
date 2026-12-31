//! クライアント令牌と有効状態を検証し、古い呼び出しを拒否します。
//! Kiểm tra token client và trạng thái hợp lệ, từ chối lời gọi cũ.

/// クライアント切替の結果です。
/// Kết quả đổi client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardTransition {
    /// 現在のクライアントで処理しました。
    /// Đã xử lý với client hiện tại.
    Accepted,
    /// 古いクライアントの呼び出しだったため無視しました。
    /// Bỏ qua vì là lời gọi của client cũ.
    Stale,
}

/// クライアントごとの検証状態です。
/// Trạng thái xác minh theo từng client.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClientGuard {
    token: u64,
    verified: bool,
    active: bool,
}

impl ClientGuard {
    /// 新しいクライアントを有効化します。既存の所有権は呼び出し側で破棄済みです。
    /// Kích hoạt client mới; quyền sở hữu cũ được nơi gọi dọn trước.
    pub fn activate(&mut self, token: u64) {
        self.token = token;
        self.verified = true;
        self.active = true;
    }

    /// 現在クライアントを非アクティブにします。古い令牌なら無視します。
    /// Ngừng client hiện tại; bỏ qua nếu token cũ.
    pub fn deactivate(&mut self, token: u64) -> GuardTransition {
        if token != self.token {
            return GuardTransition::Stale;
        }
        self.active = false;
        self.verified = false;
        GuardTransition::Accepted
    }

    /// クライアントが変わったことを記録し、新クライアントを未検証にします。
    /// Ghi nhận đổi client và để client mới ở trạng thái chưa xác minh.
    pub fn client_changed(&mut self, token: u64) {
        self.token = token;
        self.verified = false;
        self.active = false;
    }

    /// 現在の有効なクライアントが指定令牌か返します。
    /// Trả về client hợp lệ hiện tại có đúng token hay không.
    #[must_use]
    pub const fn is_current(&self, token: u64) -> bool {
        self.token != 0 && token == self.token && self.verified && self.active
    }

    /// 有効かつ検証済みのクライアントがいるか返します。
    /// Trả về có client đang hoạt động và đã xác minh hay không.
    #[must_use]
    pub const fn is_active_verified(&self) -> bool {
        self.token != 0 && self.verified && self.active
    }

    /// 現在の令牌を返します。
    /// Trả token hiện tại.
    #[must_use]
    pub const fn token(&self) -> u64 {
        self.token
    }

    /// 現在の状態を破棄します。
    /// Xóa trạng thái hiện tại.
    pub fn clear(&mut self) {
        self.verified = false;
        self.active = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_callback_cannot_affect_new_client() {
        let mut guard = ClientGuard::default();
        guard.activate(1);
        assert!(guard.is_current(1));
        assert_eq!(guard.deactivate(9), GuardTransition::Stale);
        assert!(guard.is_current(1));
        guard.deactivate(1);
        assert!(!guard.is_current(1));
        guard.client_changed(2);
        assert!(!guard.is_current(2));
        assert!(!guard.is_active_verified());
    }

    #[test]
    fn changing_client_requires_new_activation_before_writes() {
        let mut guard = ClientGuard::default();
        guard.activate(1);
        guard.client_changed(2);
        assert_eq!(guard.token(), 2);
        assert!(!guard.is_current(2));
        guard.activate(2);
        assert!(guard.is_current(2));
    }
}
