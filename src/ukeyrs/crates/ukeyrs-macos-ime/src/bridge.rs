//! セッション、構成、設定同期、メニュー操作を統合するブリッジ本体です。
//! Thân cầu nối tích hợp phiên, composition, đồng bộ cấu hình và thao tác menu.

use std::fmt;
use std::str::from_utf8;

use ukeyrs_config::{AppConfig, Charset, ConfigPaths, InputMode};

use crate::BridgeError;
use crate::client_guard::GuardTransition;
use crate::commands::{self, MenuCommand};
use crate::composition::{RangeConsistency, Utf16Range, utf16_units};
use crate::config_sync::{ConfigRuntime, ConfigSyncOptions};
use crate::event_mapper::{MappedEvent, RawKeyEvent, map_event};
use crate::menu::{self, MenuSnapshot};
use crate::raw_ffi::{MAX_DECISION_TEXT, RawEvent, RawOutcome, outcome_code};
use crate::session_registry::{BridgeSession, SessionHandle, SessionRegistry};

/// ホストへ適用するアクション種別です。
/// Loại hành động áp dụng lên chủ phiên.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecisionAction {
    /// ホストへ書き込まず、消費可否だけ返します。
    /// Không ghi vào chủ phiên, chỉ trả việc có tiêu thụ hay không.
    None,
    /// `setMarkedText` で構成中テキストを更新します。
    /// Cập nhật văn bản đang soạn bằng `setMarkedText`.
    SetMarked,
    /// marked text を空にして構成を終了します。
    /// Đặt marked text rỗng để kết thúc soạn.
    ClearMarked,
    /// `insertText` でテキストを確定します。
    /// Chốt văn bản bằng `insertText`.
    InsertText,
}

impl DecisionAction {
    /// C ABI の整数コードを返します。
    /// Trả mã số nguyên C ABI.
    #[must_use]
    pub const fn code(self) -> u32 {
        match self {
            Self::None => 0,
            Self::SetMarked => 1,
            Self::ClearMarked => 2,
            Self::InsertText => 3,
        }
    }
}

/// クライアントから観測した選択・マーク範囲と Unicode 対応です。
/// Vùng chọn/marked và hỗ trợ Unicode quan sát từ client.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ClientState {
    /// Unicode テキスト入力に対応するか。
    /// Có hỗ trợ nhập văn bản Unicode hay không.
    pub supports_unicode: bool,
    /// marked text の範囲（UTF-16）。
    /// Vùng marked text (UTF-16).
    pub marked: Option<Utf16Range>,
    /// 選択範囲（UTF-16）。
    /// Vùng chọn (UTF-16).
    pub selection: Option<Utf16Range>,
}

/// ブリッジの判断結果です。固定長バッファで鍵ループ中の追加割り当てを避けます。
/// Kết quả quyết định của cầu nối; bộ đệm cố định tránh cấp phát trong vòng lặp phím.
pub struct Decision {
    /// ホストへ適用するアクション。
    /// Hành động áp dụng lên chủ phiên.
    pub action: DecisionAction,
    /// キーを消費するか（`YES` を返す）。
    /// Có tiêu thụ phím hay không (trả `YES`).
    pub consume: bool,
    /// 処理後のベトナム語モード。
    /// Chế độ tiếng Việt sau xử lý.
    pub mode_viet: bool,
    /// メニュー・アイコン更新が必要か。
    /// Có cần cập nhật menu/biểu tượng hay không.
    pub menu_changed: bool,
    /// メニューから開くターゲットコード。
    /// Mã đích mở từ menu.
    pub open_target: u32,
    /// 付加フラグ（テスト・診断用）。
    /// Cờ bổ sung (kiểm thử/chẩn đoán).
    pub flags: u32,
    /// 対象セッション番号。
    /// Số hiệu phiên đích.
    pub session_id: u64,
    /// セッション世代。
    /// Thế hệ phiên.
    pub generation: u64,
    /// クライアント令牌。
    /// Token client.
    pub client_token: u64,
    /// 置換範囲（UTF-16、不明なら `None` で NSNotFound 相当）。
    /// Vùng thay thế (UTF-16, `None` tương đương NSNotFound).
    pub replacement: Option<Utf16Range>,
    /// marked text 内の選択位置（UTF-16）。
    /// Vị trí chọn trong marked text (UTF-16).
    pub selection_utf16: usize,
    /// 構成世代。
    /// Thế hệ soạn.
    pub composition_generation: u64,
    text: [u8; MAX_DECISION_TEXT],
    text_len: usize,
}

impl fmt::Debug for Decision {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Decision")
            .field("action", &self.action)
            .field("consume", &self.consume)
            .field("mode_viet", &self.mode_viet)
            .field("menu_changed", &self.menu_changed)
            .field("open_target", &self.open_target)
            .field("replacement", &self.replacement)
            .field("selection_utf16", &self.selection_utf16)
            .field("composition_generation", &self.composition_generation)
            .field("text", &self.text())
            .finish()
    }
}

impl Decision {
    /// 何も書き込まない判断を作ります。
    /// Tạo quyết định không ghi gì.
    #[must_use]
    pub fn new(handle: SessionHandle, client_token: u64) -> Self {
        Self {
            action: DecisionAction::None,
            consume: false,
            mode_viet: false,
            menu_changed: false,
            open_target: 0,
            flags: 0,
            session_id: handle.id,
            generation: handle.generation,
            client_token,
            replacement: None,
            selection_utf16: 0,
            composition_generation: 0,
            text: [0_u8; MAX_DECISION_TEXT],
            text_len: 0,
        }
    }

    /// 判断に含まれる UTF-8 テキストを返します。
    /// Trả văn bản UTF-8 trong quyết định.
    #[must_use]
    pub fn text(&self) -> &str {
        from_utf8(&self.text[..self.text_len]).unwrap_or("")
    }

    /// 判断テキストの UTF-8 バイト列を返します。
    /// Trả dãy byte UTF-8 của văn bản trong quyết định.
    #[must_use]
    pub fn text_bytes(&self) -> &[u8] {
        &self.text[..self.text_len]
    }

    /// 判断テキストの長さ（バイト）を返します。
    /// Trả độ dài byte của văn bản trong quyết định.
    #[must_use]
    pub fn text_len(&self) -> usize {
        self.text_len
    }

    fn set_text(&mut self, text: &str) {
        let bytes = text.as_bytes();
        let mut length = bytes.len().min(MAX_DECISION_TEXT);
        while length > 0 && !text.is_char_boundary(length) {
            length -= 1;
        }
        self.text[..length].copy_from_slice(&bytes[..length]);
        self.text_len = length;
        if length < bytes.len() {
            self.flags |= 1;
        }
    }

    /// `setMarkedText` を指示する判断にします。
    /// Đặt quyết định yêu cầu `setMarkedText`.
    pub fn set_marked_text(&mut self, text: &str, replacement: Option<Utf16Range>) {
        self.action = DecisionAction::SetMarked;
        self.consume = true;
        self.replacement = replacement;
        self.selection_utf16 = utf16_units(text);
        self.set_text(text);
    }

    /// marked text を空にする判断にします。
    /// Đặt quyết định xóa marked text rỗng.
    pub fn set_clear_marked(&mut self, replacement: Option<Utf16Range>, consume: bool) {
        self.action = DecisionAction::ClearMarked;
        self.consume = consume;
        self.replacement = replacement;
        self.selection_utf16 = 0;
        self.text_len = 0;
    }

    /// `insertText` で確定する判断にします。
    /// Đặt quyết định chốt bằng `insertText`.
    pub fn set_insert_text(&mut self, text: &str, replacement: Option<Utf16Range>, consume: bool) {
        self.action = DecisionAction::InsertText;
        self.consume = consume;
        self.replacement = replacement;
        self.selection_utf16 = 0;
        self.set_text(text);
    }
}

struct PendingCommit {
    text: String,
    replacement: Option<Utf16Range>,
}

/// ブリッジ実行時エンジンです。
/// Bộ máy chạy cầu nối.
pub struct BridgeEngine {
    config: ConfigRuntime,
    sessions: SessionRegistry,
}

impl BridgeEngine {
    /// 設定ディレクトリでエンジンを開き、IPC と監視を開始します。
    /// Mở bộ máy với thư mục cấu hình, bắt đầu IPC và theo dõi.
    pub fn open(paths: ConfigPaths, options: ConfigSyncOptions) -> Result<Self, BridgeError> {
        crate::raw_ffi::verify_ffi_abi()?;
        let config = ConfigRuntime::open(paths, options)?;
        Ok(Self {
            config,
            sessions: SessionRegistry::new(),
        })
    }

    /// 設定同期とセッションを停止します。
    /// Dừng đồng bộ cấu hình và các phiên.
    pub fn shutdown(self) {
        self.config.shutdown();
    }

    /// RAM 上の最新設定を返します。
    /// Trả cấu hình mới nhất trong RAM.
    #[must_use]
    pub fn current_config(&mut self) -> &AppConfig {
        self.config.refresh();
        self.config.current()
    }

    /// 設定チャネルの改訂番号を返します。
    /// Trả bản sửa đổi kênh cấu hình.
    #[must_use]
    pub fn channel_revision(&self) -> u64 {
        self.config.channel_revision()
    }

    /// 新しいコントローラセッションを作成します。
    /// Tạo phiên controller mới.
    pub fn create_session(&mut self) -> Result<SessionHandle, BridgeError> {
        self.config.refresh();
        self.sessions.create(self.config.current())
    }

    /// セッションを破棄します。
    /// Hủy phiên.
    pub fn destroy_session(&mut self, handle: SessionHandle) -> Result<(), BridgeError> {
        self.sessions.destroy(handle)
    }

    /// 現在のセッション数を返します。
    /// Trả số phiên hiện tại.
    #[must_use]
    pub fn session_count(&self) -> usize {
        self.sessions.len()
    }

    /// クライアント有効化を処理し、古い一時状態を破棄します。
    /// Xử lý kích hoạt client và xóa trạng thái tạm cũ.
    pub fn activate(
        &mut self,
        handle: SessionHandle,
        client_token: u64,
        client_state: ClientState,
    ) -> Result<Decision, BridgeError> {
        self.config.refresh();
        let mut decision = Decision::new(handle, client_token);
        {
            let session = self.sessions.get_mut(handle)?;
            session.guard.activate(client_token);
            session.supports_unicode = client_state.supports_unicode;
            session.clear_core_now()?;
        }
        let _ = self.apply_config_to_session(handle)?;
        let session = self.sessions.get(handle)?;
        decision.mode_viet = session.mode_viet;
        decision.composition_generation = session.composition.generation();
        Ok(decision)
    }

    /// クライアント非アクティブを処理し、所有中なら marked text を空にします。
    /// Xử lý ngừng kích hoạt client và xóa marked text nếu đang sở hữu.
    pub fn deactivate(
        &mut self,
        handle: SessionHandle,
        client_token: u64,
        client_state: ClientState,
    ) -> Result<Decision, BridgeError> {
        self.config.refresh();
        let mut decision = Decision::new(handle, client_token);
        let session = self.sessions.get_mut(handle)?;
        if session.guard.deactivate(client_token) == GuardTransition::Stale {
            decision.mode_viet = session.mode_viet;
            decision.composition_generation = session.composition.generation();
            return Ok(decision);
        }
        let consistency = session.composition.reconcile(client_state.marked);
        let replacement = if consistency == RangeConsistency::Mismatch {
            None
        } else {
            session.composition.replacement_range(client_state.marked)
        };
        let had_composition =
            session.composition.active() && consistency != RangeConsistency::Mismatch;
        session.clear_core_now()?;
        decision.mode_viet = session.mode_viet;
        decision.composition_generation = session.composition.generation();
        if had_composition {
            decision.set_clear_marked(replacement, false);
        }
        Ok(decision)
    }

    /// ホストの明示的な確定要求を処理します。
    /// Xử lý yêu cầu chốt rõ ràng của chủ phiên.
    pub fn commit_composition(
        &mut self,
        handle: SessionHandle,
        client_token: u64,
        client_state: ClientState,
    ) -> Result<Decision, BridgeError> {
        self.config.refresh();
        let mut decision = Decision::new(handle, client_token);
        let session = self.sessions.get_mut(handle)?;
        if !session.guard.is_current(client_token) {
            decision.mode_viet = session.mode_viet;
            decision.composition_generation = session.composition.generation();
            return Ok(decision);
        }
        let consistency = session.composition.reconcile(client_state.marked);
        if consistency == RangeConsistency::Mismatch {
            session.clear_core_now()?;
            decision.mode_viet = session.mode_viet;
            decision.composition_generation = session.composition.generation();
            return Ok(decision);
        }
        let had_composition = session.composition.active();
        let replacement = session.composition.replacement_range(client_state.marked);
        let mut buffer = [0_u8; MAX_DECISION_TEXT];
        let mut length = 0_usize;
        if had_composition {
            length = session.copy_output(&mut buffer)?;
        }
        session.clear_core_now()?;
        decision.mode_viet = session.mode_viet;
        decision.composition_generation = session.composition.generation();
        if had_composition {
            let text = from_utf8(&buffer[..length]).map_err(|_| BridgeError::Internal)?;
            decision.set_insert_text(text, replacement, false);
        }
        Ok(decision)
    }

    /// クライアント変更・喪失を処理し、新クライアントを未検証にします。
    /// Xử lý đổi/mất client và để client mới ở trạng thái chưa xác minh.
    pub fn client_changed(
        &mut self,
        handle: SessionHandle,
        client_token: u64,
    ) -> Result<Decision, BridgeError> {
        self.config.refresh();
        let mut decision = Decision::new(handle, client_token);
        let session = self.sessions.get_mut(handle)?;
        let current = session.guard.token();
        if current != 0 && client_token <= current {
            // 旧クライアントの遅延コールバックは新クライアント状態へ触れません。
            // Callback trễ của client cũ không được chạm trạng thái client mới.
            decision.mode_viet = session.mode_viet;
            decision.composition_generation = session.composition.generation();
            return Ok(decision);
        }
        session.guard.client_changed(client_token);
        session.clear_core_now()?;
        decision.mode_viet = session.mode_viet;
        decision.composition_generation = session.composition.generation();
        Ok(decision)
    }

    /// keyDown を処理してホストへ適用する判断を返します。
    /// Xử lý keyDown và trả quyết định áp dụng lên chủ phiên.
    pub fn handle_key(
        &mut self,
        handle: SessionHandle,
        client_token: u64,
        event: &RawKeyEvent<'_>,
        client_state: ClientState,
        source_active: bool,
    ) -> Result<Decision, BridgeError> {
        self.config.refresh();
        let mut decision = Decision::new(handle, client_token);
        {
            let session = self.sessions.get_mut(handle)?;
            decision.mode_viet = session.mode_viet;
            decision.composition_generation = session.composition.generation();
            if !session.guard.is_current(client_token) {
                return Ok(decision);
            }
            session.supports_unicode = client_state.supports_unicode;
            if !source_active || !client_state.supports_unicode {
                session.clear_core_now()?;
                decision.mode_viet = session.mode_viet;
                decision.composition_generation = session.composition.generation();
                return Ok(decision);
            }
            if session.composition.reconcile(client_state.marked) == RangeConsistency::Mismatch {
                session.clear_core_now()?;
                decision.mode_viet = session.mode_viet;
                decision.composition_generation = session.composition.generation();
                return Ok(decision);
            }
        }

        let (config_applied, pending_commit) = self.apply_config_to_session(handle)?;
        if config_applied {
            decision.menu_changed = true;
        }
        let mapped = map_event(event, self.config.current());
        let mut mode_persist = None;

        match mapped {
            MappedEvent::PassThrough => {}
            MappedEvent::Char(ch) => {
                let session = self.sessions.get_mut(handle)?;
                let outcome = session.core.process_char(ch)?;
                apply_core_outcome(session, outcome, client_state, &mut decision)?;
            }
            MappedEvent::Backspace => {
                let session = self.sessions.get_mut(handle)?;
                let outcome = session.core.process_backspace()?;
                apply_core_outcome(session, outcome, client_state, &mut decision)?;
            }
            MappedEvent::Paste => {
                let session = self.sessions.get_mut(handle)?;
                let outcome = session.core.process_event(&RawEvent::paste())?;
                apply_core_outcome(session, outcome, client_state, &mut decision)?;
            }
            MappedEvent::HostCommand { kind, host_cancel } => {
                let session = self.sessions.get_mut(handle)?;
                let outcome = session
                    .core
                    .process_event(&RawEvent::command(kind, host_cancel))?;
                apply_core_outcome(session, outcome, client_state, &mut decision)?;
            }
            MappedEvent::ModeToggle {
                viet_key,
                auto_repeat,
            } => {
                let mut buffer = [0_u8; MAX_DECISION_TEXT];
                let mut length = 0_usize;
                let mut replacement = None;
                let outcome = {
                    let session = self.sessions.get_mut(handle)?;
                    let outcome = session
                        .core
                        .process_event(&RawEvent::mode_toggle(viet_key, auto_repeat))?;
                    session.mode_viet = outcome.mode_viet();
                    if outcome.outcome == outcome_code::MODE_CHANGED {
                        if outcome.finalize() {
                            length = session.copy_output(&mut buffer)?;
                            replacement =
                                session.composition.replacement_range(client_state.marked);
                            session.composition.take_replacement_and_end();
                            session.clear_core_now()?;
                        } else {
                            session.composition.end();
                        }
                    }
                    outcome
                };
                if outcome.outcome == outcome_code::MODE_CHANGED {
                    decision.consume = outcome.consumed();
                    if outcome.finalize() {
                        let text =
                            from_utf8(&buffer[..length]).map_err(|_| BridgeError::Internal)?;
                        decision.set_insert_text(text, replacement, outcome.consumed());
                    }
                    mode_persist = Some(outcome.mode_viet());
                } else {
                    decision.consume = outcome.consumed();
                }
            }
        }

        if let Some(viet) = mode_persist {
            let updated = self.config.update_config(|config| {
                config.mode = if viet {
                    InputMode::Vietnamese
                } else {
                    InputMode::Direct
                };
            })?;
            let session = self.sessions.get_mut(handle)?;
            session.core.update_config(&updated)?;
            session.applied_revision = updated.revision;
            session.mode_viet = viet;
            decision.menu_changed = true;
        }

        let had_pending = pending_commit.is_some();
        if let Some(pending) = pending_commit {
            let consume = decision.consume || matches!(mapped, MappedEvent::ModeToggle { .. });
            decision.set_insert_text(&pending.text, pending.replacement, consume);
        }

        let session = self.sessions.get(handle)?;
        decision.mode_viet = session.mode_viet;
        decision.composition_generation = session.composition.generation();
        if had_pending {
            // 保留確定の後は新しい構成世代です。
            // Sau khi chốt đang chờ, dùng thế hệ soạn mới.
            decision.composition_generation = session.composition.generation();
        }
        decision.generation = handle.generation;
        Ok(decision)
    }

    /// メニュー操作を設定とセッションへ適用します。
    /// Áp dụng thao tác menu vào cấu hình và phiên.
    pub fn apply_menu_action(
        &mut self,
        handle: SessionHandle,
        client_token: u64,
        client_state: ClientState,
        action_id: u32,
    ) -> Result<Decision, BridgeError> {
        self.config.refresh();
        let command =
            commands::command_for_action(action_id).ok_or(BridgeError::InvalidArgument)?;
        let mut decision = Decision::new(handle, client_token);
        match command {
            MenuCommand::SetMode { viet } => {
                let is_current = self.sessions.get(handle)?.guard.is_current(client_token);
                let mut pending_text: Option<(String, Option<Utf16Range>)> = None;
                if is_current {
                    let session = self.sessions.get_mut(handle)?;
                    if session.composition.reconcile(client_state.marked)
                        != RangeConsistency::Mismatch
                    {
                        let outcome = session
                            .core
                            .process_event(&RawEvent::mode_toggle(viet, false))?;
                        session.mode_viet = outcome.mode_viet();
                        if outcome.finalize() {
                            let mut buffer = [0_u8; MAX_DECISION_TEXT];
                            let length = session.copy_output(&mut buffer)?;
                            let text = from_utf8(&buffer[..length])
                                .map_err(|_| BridgeError::Internal)?
                                .to_string();
                            let replacement =
                                session.composition.replacement_range(client_state.marked);
                            session.composition.take_replacement_and_end();
                            pending_text = Some((text, replacement));
                        } else {
                            session.composition.end();
                        }
                    } else {
                        session.clear_core_now()?;
                    }
                }
                let updated = self.config.update_config(|config| {
                    config.mode = if viet {
                        InputMode::Vietnamese
                    } else {
                        InputMode::Direct
                    };
                })?;
                if let Ok(session) = self.sessions.get_mut(handle) {
                    if pending_text.is_some() {
                        session.clear_core_now()?;
                    }
                    session.core.update_config(&updated)?;
                    session.applied_revision = updated.revision;
                    session.mode_viet = viet;
                    decision.composition_generation = session.composition.generation();
                }
                if let Some((text, replacement)) = pending_text {
                    decision.set_insert_text(&text, replacement, false);
                }
                decision.mode_viet = viet;
                decision.menu_changed = true;
            }
            MenuCommand::SetMethod { method } => {
                let updated = self
                    .config
                    .update_config(|config| config.typing_method = method)?;
                if let Ok(session) = self.sessions.get_mut(handle) {
                    session.core.update_config(&updated)?;
                    session.applied_revision = updated.revision;
                    session.mode_viet = updated.mode.is_vietnamese();
                    decision.mode_viet = session.mode_viet;
                    decision.composition_generation = session.composition.generation();
                }
                decision.menu_changed = true;
            }
            MenuCommand::SetEncodingUnicodeNfc => {
                let updated = self
                    .config
                    .update_config(|config| config.charset = Charset::UnicodeNfc)?;
                if let Ok(session) = self.sessions.get_mut(handle) {
                    session.core.update_config(&updated)?;
                    session.applied_revision = updated.revision;
                    decision.mode_viet = session.mode_viet;
                    decision.composition_generation = session.composition.generation();
                }
                decision.menu_changed = true;
            }
            MenuCommand::OpenPanel | MenuCommand::OpenSettings | MenuCommand::OpenAbout => {
                decision.open_target = command.open_target();
                if let Ok(session) = self.sessions.get(handle) {
                    decision.mode_viet = session.mode_viet;
                    decision.composition_generation = session.composition.generation();
                }
            }
        }
        decision.generation = handle.generation;
        Ok(decision)
    }

    /// 現在設定から IMK 用メニュースナップショットを構築します。
    /// Dựng ảnh chụp menu IMK từ cấu hình hiện tại.
    pub fn menu_snapshot(&mut self) -> Result<MenuSnapshot, BridgeError> {
        self.config.refresh();
        Ok(menu::build_menu(self.config.current()))
    }

    /// セッションのコア設定を RAM 上の最新設定に同期します。
    /// Đồng bộ cấu hình lõi của phiên theo cấu hình mới nhất trong RAM.
    fn apply_config_to_session(
        &mut self,
        handle: SessionHandle,
    ) -> Result<(bool, Option<PendingCommit>), BridgeError> {
        let global_revision = self.config.current().revision;
        let needs_update = self.sessions.get(handle)?.applied_revision != global_revision;
        if !needs_update {
            return Ok((false, None));
        }
        let new_config = self.config.current().clone();
        let new_viet = new_config.mode.is_vietnamese();
        let session = self.sessions.get_mut(handle)?;
        if new_viet != session.mode_viet && session.composition.active() {
            let mut buffer = [0_u8; MAX_DECISION_TEXT];
            let length = session.copy_output(&mut buffer)?;
            let replacement = session.composition.take_replacement_and_end();
            session.clear_core_now()?;
            session.core.update_config(&new_config)?;
            session.applied_revision = new_config.revision;
            session.mode_viet = new_viet;
            let text = from_utf8(&buffer[..length])
                .map_err(|_| BridgeError::Internal)?
                .to_string();
            return Ok((true, Some(PendingCommit { text, replacement })));
        }
        session.core.update_config(&new_config)?;
        session.applied_revision = new_config.revision;
        session.mode_viet = new_viet;
        Ok((true, None))
    }
}

fn apply_core_outcome(
    session: &mut BridgeSession,
    outcome: RawOutcome,
    client_state: ClientState,
    decision: &mut Decision,
) -> Result<(), BridgeError> {
    let code = outcome.outcome;
    decision.consume = outcome.consumed();
    match code {
        outcome_code::COMPOSE => {
            let mut buffer = [0_u8; MAX_DECISION_TEXT];
            let length = session.copy_output(&mut buffer)?;
            let text = from_utf8(&buffer[..length]).map_err(|_| BridgeError::Internal)?;
            if outcome.composing() {
                let replacement = session.composition.replacement_range(client_state.marked);
                session
                    .composition
                    .apply_marked_update(replacement, text, true);
                decision.set_marked_text(text, replacement);
            } else {
                let replacement = session.composition.replacement_range(client_state.marked);
                session.composition.take_replacement_and_end();
                session.clear_core_now()?;
                if text.is_empty() {
                    decision.set_clear_marked(replacement, outcome.consumed());
                } else {
                    decision.set_insert_text(text, replacement, outcome.consumed());
                }
            }
        }
        outcome_code::COMMIT_BEFORE_SEPARATOR
        | outcome_code::COMMIT_INCLUDING_SEPARATOR
        | outcome_code::COMMIT_AND_HAND_COMMAND
        | outcome_code::COMMIT_BEFORE_MOVE => {
            let mut buffer = [0_u8; MAX_DECISION_TEXT];
            let length = session.copy_output(&mut buffer)?;
            let text = from_utf8(&buffer[..length]).map_err(|_| BridgeError::Internal)?;
            let replacement = session.composition.replacement_range(client_state.marked);
            session.composition.take_replacement_and_end();
            session.clear_core_now()?;
            decision.set_insert_text(text, replacement, outcome.consumed());
        }
        outcome_code::LIMIT_REACHED => {
            let mut buffer = [0_u8; MAX_DECISION_TEXT];
            let length = session.copy_output(&mut buffer)?;
            let text = from_utf8(&buffer[..length]).map_err(|_| BridgeError::Internal)?;
            let replacement = session.composition.replacement_range(client_state.marked);
            session.composition.take_replacement_and_end();
            // 制限到達後は区切り文字まで素通しを維持するため、コア状態を残します。
            // Sau khi chạm giới hạn, giữ trạng thái lõi để tiếp tục cho qua tới dấu phân cách.
            decision.set_insert_text(text, replacement, outcome.consumed());
        }
        outcome_code::PASTE_PASS_THROUGH => {
            if outcome.finalize() {
                let mut buffer = [0_u8; MAX_DECISION_TEXT];
                let length = session.copy_output(&mut buffer)?;
                let text = from_utf8(&buffer[..length]).map_err(|_| BridgeError::Internal)?;
                let replacement = session.composition.replacement_range(client_state.marked);
                session.composition.take_replacement_and_end();
                session.clear_core_now()?;
                decision.set_insert_text(text, replacement, outcome.consumed());
            }
        }
        outcome_code::CANCELED | outcome_code::COMPOSITION_REJECTED => {
            let had_composition = session.composition.active();
            let replacement = session.composition.replacement_range(client_state.marked);
            session.composition.take_replacement_and_end();
            session.clear_core_now()?;
            if had_composition {
                decision.set_clear_marked(replacement, outcome.consumed());
            } else {
                decision.consume = outcome.consumed();
            }
        }
        outcome_code::PROTECTED => {
            session.composition.end();
            decision.consume = outcome.consumed();
        }
        outcome_code::MODE_CHANGED | outcome_code::IGNORED => {
            decision.consume = outcome.consumed();
        }
        _ => {
            if outcome.cancel() {
                session.composition.take_replacement_and_end();
            }
            decision.consume = outcome.consumed();
        }
    }
    Ok(())
}
