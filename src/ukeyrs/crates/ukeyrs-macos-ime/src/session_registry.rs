//! コントローラごとのコアセッションと世代を管理します。
//! Quản lý phiên lõi và thế hệ theo từng controller.

use std::collections::BTreeMap;

use ukeyrs_config::{AppConfig, ConfigVersion};

use crate::BridgeError;
use crate::client_guard::ClientGuard;
use crate::composition::Composition;
use crate::raw_ffi::CoreSession;

/// ブリッジ内のセッションを識別する世代付きハンドルです。
/// Handle có thế hệ xác định phiên trong cầu nối.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SessionHandle {
    /// セッション番号。
    /// Số hiệu phiên.
    pub id: u64,
    /// 世代番号。
    /// Số thế hệ.
    pub generation: u64,
}

/// 1 コントローラ分のコアセッションと構成・クライアント状態です。
/// Phiên lõi, trạng thái soạn và client cho một controller.
pub struct BridgeSession {
    /// 外部に返すハンドル。
    /// Handle trả ra bên ngoài.
    pub handle: SessionHandle,
    /// unikey-ffi のコアセッション。
    /// Phiên lõi unikey-ffi.
    pub core: CoreSession,
    /// クライアント検証状態。
    /// Trạng thái xác minh client.
    pub guard: ClientGuard,
    /// marked text の所有状態。
    /// Trạng thái sở hữu marked text.
    pub composition: Composition,
    /// コアへ反映済みの設定の版。
    /// Phiên bản cấu hình đã áp dụng vào lõi.
    pub applied_version: ConfigVersion,
    /// 現在のベトナム語モード。
    /// Chế độ tiếng Việt hiện tại.
    pub mode_viet: bool,
    /// 直近のクライアントが Unicode 入力に対応したか。
    /// Client gần nhất có hỗ trợ nhập Unicode hay không.
    pub supports_unicode: bool,
}

impl BridgeSession {
    fn new(
        handle: SessionHandle,
        config: &AppConfig,
        version: ConfigVersion,
    ) -> Result<Self, BridgeError> {
        let core = CoreSession::create(config)?;
        Ok(Self {
            handle,
            core,
            guard: ClientGuard::default(),
            composition: Composition::new(),
            applied_version: version,
            mode_viet: config.mode.is_vietnamese(),
            supports_unicode: true,
        })
    }

    /// コアの一時状態をゼロ化して所有権を再取得し、構成状態も終了します。
    /// Xóa trạng thái tạm của lõi, giành lại quyền sở hữu và kết thúc trạng thái soạn.
    pub fn clear_core_now(&mut self) -> Result<(), BridgeError> {
        // コアの一時バッファをゼロ化し、構成状態も終了します。
        // Zero hóa bộ đệm tạm của lõi và kết thúc trạng thái soạn.
        self.core.reset()?;
        self.composition.end();
        Ok(())
    }

    /// 現在の所有テキストを固定バッファへコピーします。
    /// Sao chép văn bản đang sở hữu vào bộ đệm cố định.
    pub fn copy_output(&self, buffer: &mut [u8]) -> Result<usize, BridgeError> {
        self.core.output_into(buffer)
    }
}

/// セッションレジストリです。破棄済みセッションのハンドルは参照しません。
/// Sổ đăng ký phiên; handle phiên đã hủy không bao giờ được tham chiếu.
#[derive(Default)]
pub struct SessionRegistry {
    next_id: u64,
    next_generation: u64,
    entries: BTreeMap<u64, BridgeSession>,
}

impl SessionRegistry {
    /// 空のレジストリを作ります。
    /// Tạo sổ đăng ký rỗng.
    #[must_use]
    pub fn new() -> Self {
        Self {
            next_id: 1,
            next_generation: 1,
            entries: BTreeMap::new(),
        }
    }

    /// 新しいセッションを作成してハンドルを返します。
    /// Tạo phiên mới và trả handle.
    pub fn create(
        &mut self,
        config: &AppConfig,
        version: ConfigVersion,
    ) -> Result<SessionHandle, BridgeError> {
        let id = self.next_id;
        self.next_id = self.next_id.wrapping_add(1);
        if self.next_id == 0 {
            self.next_id = 1;
        }
        let generation = self.next_generation;
        self.next_generation = self.next_generation.wrapping_add(1);
        if self.next_generation == 0 {
            self.next_generation = 1;
        }
        let handle = SessionHandle { id, generation };
        let session = BridgeSession::new(handle, config, version)?;
        self.entries.insert(id, session);
        Ok(handle)
    }

    /// ハンドルに対応するセッションを返します。
    /// Trả phiên ứng với handle.
    pub fn get(&self, handle: SessionHandle) -> Result<&BridgeSession, BridgeError> {
        let session = self
            .entries
            .get(&handle.id)
            .ok_or(BridgeError::UnknownSession)?;
        if session.handle.generation != handle.generation {
            return Err(BridgeError::StaleGeneration);
        }
        Ok(session)
    }

    /// ハンドルに対応する可変セッションを返します。
    /// Trả phiên có thể sửa ứng với handle.
    pub fn get_mut(&mut self, handle: SessionHandle) -> Result<&mut BridgeSession, BridgeError> {
        let session = self
            .entries
            .get_mut(&handle.id)
            .ok_or(BridgeError::UnknownSession)?;
        if session.handle.generation != handle.generation {
            return Err(BridgeError::StaleGeneration);
        }
        Ok(session)
    }

    /// セッションを破棄し、そのコアハンドルを無効化します。
    /// Hủy phiên và vô hiệu hóa handle lõi của nó.
    pub fn destroy(&mut self, handle: SessionHandle) -> Result<(), BridgeError> {
        let matches = self
            .entries
            .get(&handle.id)
            .is_some_and(|session| session.handle.generation == handle.generation);
        if !matches {
            return Err(BridgeError::UnknownSession);
        }
        self.entries.remove(&handle.id);
        Ok(())
    }

    /// 生きているセッション数を返します。
    /// Trả số phiên đang sống.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stale_handle_is_rejected_without_touching_registry() {
        let mut registry = SessionRegistry::new();
        let config = AppConfig::default();
        let first = registry
            .create(&config, ConfigVersion::initial(&config))
            .unwrap();
        let second = registry
            .create(&config, ConfigVersion::initial(&config))
            .unwrap();
        assert_ne!(first.id, second.id);
        assert_ne!(first.generation, second.generation);
        registry.destroy(first).unwrap();
        assert_eq!(registry.len(), 1);
        assert!(matches!(
            registry.get(first),
            Err(BridgeError::UnknownSession)
        ));
        let wrong_gen = SessionHandle {
            id: second.id,
            generation: first.generation,
        };
        assert!(matches!(
            registry.get(wrong_gen),
            Err(BridgeError::StaleGeneration)
        ));
        registry.destroy(second).unwrap();
        assert_eq!(registry.len(), 0);
    }
}
