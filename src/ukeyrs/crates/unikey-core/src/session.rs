//! クライアント別入力セッション：単語エンジン、制限、イベント、消去。
//! Phiên nhập theo từng client: bộ máy từ, giới hạn, sự kiện và xóa bộ nhớ.

use crate::config::{ConfigError, TypingConfig};
use crate::encoding::encode_into;
use crate::engine::Word;
use crate::engine::chars::encode_utf8;
use crate::engine::marks::CustomMethod;
use crate::events::{HostCommand, HostEvent, KeyPolicy};
use crate::limits::{LimitReason, Limits, MAX_RAW_KEYS, OUTPUT_BUF_CAP};
use crate::macros::MacroTable;
use crate::output::{CoreOutput, EventOutcome};
use crate::types::KeyInput;
use crate::zeroize::{clear_bytes, reset_byte_buffer};

/// 1 つの独立した入力セッションです。セッションは入力中単語のプレビューのみを固定配列で所有し、キーループで割り当てず、設定や保存領域を読まず、他のセッションと状態を共有しません。
/// Một phiên soạn độc lập. Phiên chỉ sở hữu bản xem trước từ đang soạn trong mảng cố định; không cấp phát trong vòng lặp phím, không đọc cấu hình hay lưu trữ và không chia sẻ trạng thái với phiên khác.
pub struct Session {
    config: TypingConfig,
    config_revision: u32,
    custom: CustomMethod,
    macros: MacroTable,
    limits: Limits,
    word: Word,
    out_buf: [u8; OUTPUT_BUF_CAP],
    out_len: usize,
    mode_viet: bool,
    finalized: bool,
    passthrough_word: bool,
    sensitive: bool,
    ownership_lost: bool,
    closed: bool,
}

/// 単語を終えた操作です。復元と省略入力の可否を決めます。
/// Thao tác kết thúc từ, quyết định có khôi phục và mở rộng gõ tắt hay không.
#[derive(Clone, Copy, PartialEq, Eq)]
enum WordEnd {
    /// 区切り文字、Enter、Tab。
    /// Dấu phân cách, Enter hoặc Tab.
    Typed,
    /// 矢印、ショートカット、フォーカス移動、モード変更、貼り付け。
    /// Mũi tên, phím tắt, đổi focus, đổi chế độ hoặc dán.
    Moved,
    /// Esc。表示中の文字をそのまま残します。
    /// Esc, giữ đúng chữ đang hiển thị.
    Verbatim,
}

impl Session {
    /// 公開された既定制限でセッションを作成します。
    /// Tạo phiên với giới hạn công bố mặc định.
    #[must_use]
    pub fn new(config: TypingConfig) -> Self {
        Self::build(config, Limits::DEFAULT)
    }

    /// 検証済みのカスタム制限でセッションを作成します（制限テスト用）。
    /// Tạo phiên với giới hạn tuỳ chỉnh đã kiểm tra (dùng cho kiểm thử giới hạn).
    pub fn with_limits(config: TypingConfig, limits: Limits) -> Result<Self, ConfigError> {
        config.validate()?;
        limits.validate()?;
        Ok(Self::build(config, limits))
    }

    fn build(config: TypingConfig, limits: Limits) -> Self {
        Self {
            config,
            config_revision: 1,
            custom: CustomMethod::default(),
            macros: MacroTable::default(),
            limits,
            word: Word::new(),
            out_buf: [0_u8; OUTPUT_BUF_CAP],
            out_len: 0,
            mode_viet: config.viet_key,
            finalized: false,
            passthrough_word: false,
            sensitive: false,
            ownership_lost: false,
            closed: false,
        }
    }

    /// 現行設定のスナップショットです。
    /// Ảnh chụp cấu hình hiện tại.
    #[must_use]
    pub const fn config(&self) -> &TypingConfig {
        &self.config
    }

    /// 単調増加する設定リビジョンです。
    /// Phiên bản cấu hình tăng dần.
    #[must_use]
    pub const fn config_revision(&self) -> u32 {
        self.config_revision
    }

    /// このセッションで有効な公開制限です。
    /// Giới hạn công bố đang áp dụng cho phiên này.
    #[must_use]
    pub const fn limits(&self) -> &Limits {
        &self.limits
    }

    /// ベトナム語入力モードが現在有効かどうか。
    /// Chế độ soạn tiếng Việt có đang hoạt động không.
    #[must_use]
    pub const fn mode_viet(&self) -> bool {
        self.mode_viet
    }

    /// 機密フィールドがこのセッションを保護しているか。
    /// Trường nhạy cảm có đang bảo vệ phiên này không.
    #[must_use]
    pub const fn is_sensitive(&self) -> bool {
        self.sensitive
    }

    /// セッションが空でない入力プレビューをまだ所有しているか。
    /// Phiên có còn sở hữu bản xem trước vùng soạn khác rỗng không.
    #[must_use]
    pub fn is_composing(&self) -> bool {
        !self.word.is_empty()
    }

    /// 所有領域の現行 UTF-8 置換テキストです。
    /// Văn bản thay thế UTF-8 hiện tại cho vùng đang sở hữu.
    #[must_use]
    pub fn output(&self) -> &str {
        core::str::from_utf8(&self.out_buf[..self.out_len]).unwrap_or_default()
    }

    /// 入力を破棄せずに生存セッションの設定を更新します。所有中テキストは変更せず、新しい設定は次のキーから有効になります。返却リビジョンは承認済み更新ごとに増え、ブリッジが古いスナップショットを拒否できます。
    /// Cập nhật cấu hình phiên đang sống mà không hủy vùng soạn. Văn bản đang sở hữu được giữ nguyên; tùy chọn mới có hiệu lực từ phím kế tiếp. Phiên bản trả về tăng sau mỗi lần cập nhật hợp lệ để cầu nối loại ảnh chụp cũ.
    pub fn update_config(&mut self, config: TypingConfig) -> Result<u32, ConfigError> {
        config.validate()?;
        self.config = config;
        self.config_revision = self.config_revision.wrapping_add(1);
        if self.config_revision == 0 {
            self.config_revision = 1;
        }
        self.mode_viet = config.viet_key;
        Ok(self.config_revision)
    }

    /// 利用者定義方式のキーを差し替えます。次のキーから有効です。
    /// Thay bảng phím của kiểu gõ tự định nghĩa, có hiệu lực từ phím kế tiếp.
    pub fn set_custom_method(&mut self, custom: CustomMethod) {
        self.custom = custom;
    }

    /// 省略入力表を差し替えます。無効時は空の表を渡し、以前の内容は消去されます。
    /// Thay bảng gõ tắt. Khi tắt tính năng, truyền bảng rỗng; nội dung cũ được xóa khỏi bộ nhớ.
    pub fn set_macros(&mut self, macros: MacroTable) {
        self.macros = macros;
    }

    /// 設定とモードを保ったまま一時入力状態を初期化します。
    /// Đặt lại trạng thái soạn tạm thời trong khi giữ cấu hình và chế độ.
    pub fn reset(&mut self) {
        self.clear_composition();
        self.finalized = false;
        self.passthrough_word = false;
        self.sensitive = false;
        self.ownership_lost = false;
        self.closed = false;
        self.mode_viet = self.config.viet_key;
    }

    /// セッションを閉じ、一時状態をすべて消去します。
    /// Đóng phiên và xóa toàn bộ trạng thái tạm thời.
    pub fn close(&mut self) {
        self.clear_composition();
        self.finalized = false;
        self.passthrough_word = false;
        self.mode_viet = false;
        self.ownership_lost = true;
        self.closed = true;
    }

    /// セッションが閉じられたかどうか。
    /// Phiên đã bị đóng chưa.
    #[must_use]
    pub const fn is_closed(&self) -> bool {
        self.closed
    }

    fn clear_composition(&mut self) {
        self.word.clear_zeroize();
        reset_byte_buffer(&mut self.out_buf, &mut self.out_len);
    }

    fn prepare_call(&mut self) {
        if self.finalized {
            self.clear_composition();
            self.finalized = false;
        }
    }

    fn render_current(&mut self) -> crate::engine::RenderInfo {
        let info = self
            .word
            .render_into(&mut self.out_buf, self.config.charset);
        self.set_output_len(info.utf8_bytes);
        info
    }

    /// 出力が短くなったとき、以前の文字をバッファに残しません。
    /// Khi đầu ra ngắn lại, không để chữ cũ còn trong bộ đệm.
    fn set_output_len(&mut self, len: usize) {
        if len < self.out_len {
            clear_bytes(&mut self.out_buf[len..self.out_len]);
        }
        self.out_len = len;
    }

    /// 単語末尾の記号を出力へ書き足します。
    /// Nối dấu câu ở cuối từ vào đầu ra.
    fn append_trailing_symbols(&mut self) {
        let body = self.word.body_len();
        for ch in self.word.chars().skip(body) {
            self.out_len += encode_utf8(ch, &mut self.out_buf, self.out_len);
        }
    }

    /// 確定する文字列を `out_buf` に作り、単語を終了状態にします。
    /// Dựng chuỗi sẽ chốt vào `out_buf` và đánh dấu từ đã kết thúc.
    fn finish_word(&mut self, end: WordEnd) {
        self.render_current();
        self.finalized = true;
        if end == WordEnd::Verbatim || self.word.is_empty() {
            return;
        }
        let vietnamese = self.word.is_vietnamese(self.config.modern_style);
        if end == WordEnd::Typed {
            // 有効なベトナム語を生キーの略語で上書きしないよう、表示文字列を先に照合します。
            // So chữ đang hiển thị trước để phím gốc trùng chuỗi viết tắt không ghi đè từ tiếng Việt hợp lệ.
            let shown = self.word.chars().take(self.word.body_len());
            let found = self.macros.find(shown).or_else(|| {
                (!vietnamese)
                    .then(|| self.macros.find(self.word.typed_body()))
                    .flatten()
            });
            if let Some(text) = found {
                let capacity = OUTPUT_BUF_CAP - MAX_RAW_KEYS;
                match encode_into(text, self.config.charset, &mut self.out_buf[..capacity]) {
                    Some(len) => {
                        self.set_output_len(len);
                        self.append_trailing_symbols();
                    }
                    None => {
                        clear_bytes(&mut self.out_buf);
                        self.render_current();
                    }
                }
                return;
            }
        }
        // 記号が残っていない単語は利用者が既に取り消した結果なので、そのまま残します。
        // Từ không còn dấu là kết quả người dùng đã tự hủy dấu nên giữ nguyên.
        if self.config.auto_restore && !vietnamese && self.word.has_marks() {
            self.set_output_len(0);
            for key in self.word.typed_body() {
                self.out_len += encode_utf8(key, &mut self.out_buf, self.out_len);
            }
            self.append_trailing_symbols();
        }
    }

    // 内部の結果組み立てを簡潔に保つため引数を明示しています。
    // Giữ hàm dựng kết quả nội bộ đơn giản với các tham số tường minh.
    #[allow(clippy::too_many_arguments)]
    fn make_output(
        &self,
        outcome: EventOutcome,
        consumed: bool,
        finalize: bool,
        cancel: bool,
        pass_through: bool,
        limit: Option<LimitReason>,
        accepted_scalars: usize,
    ) -> CoreOutput<'_> {
        CoreOutput {
            text: self.output(),
            outcome,
            consumed,
            finalize,
            cancel,
            pass_through,
            limit,
            mode_viet: self.mode_viet,
            accepted_scalars,
            composing: !self.word.is_empty(),
        }
    }

    fn limit_reached(&mut self, reason: LimitReason) -> CoreOutput<'_> {
        self.render_current();
        self.finalized = true;
        self.passthrough_word = true;
        self.make_output(
            EventOutcome::LimitReached(reason),
            false,
            true,
            false,
            true,
            Some(reason),
            0,
        )
    }

    fn append_separator_output(&mut self, ch: char) -> bool {
        let mut tmp = [0_u8; 4];
        let bytes = ch.encode_utf8(&mut tmp).as_bytes();
        let Some(end) = self.out_len.checked_add(bytes.len()) else {
            return false;
        };
        if end > self.out_buf.len() {
            return false;
        }
        self.out_buf[self.out_len..end].copy_from_slice(bytes);
        self.out_len = end;
        true
    }

    /// 既定方針でキーを 1 つ処理します（区切り文字はアプリへ）。
    /// Xử lý một phím với chính sách mặc định (dấu phân cách giao cho ứng dụng).
    pub fn process_key(&mut self, input: KeyInput) -> CoreOutput<'_> {
        self.process_key_with_policy(input, KeyPolicy::default())
    }

    /// 明示的な区切り文字配送方針でキーを 1 つ処理します。
    /// Xử lý một phím với chính sách giao dấu phân cách rõ ràng.
    pub fn process_key_with_policy(
        &mut self,
        input: KeyInput,
        policy: KeyPolicy,
    ) -> CoreOutput<'_> {
        self.prepare_call();
        if self.closed {
            return self.make_output(
                EventOutcome::HandledByApp,
                false,
                false,
                false,
                true,
                None,
                0,
            );
        }
        if self.sensitive {
            return self.make_output(EventOutcome::Protected, false, false, false, true, None, 0);
        }
        if self.ownership_lost {
            return self.make_output(
                EventOutcome::HandledByApp,
                false,
                false,
                false,
                true,
                None,
                0,
            );
        }
        if self.passthrough_word {
            if let KeyInput::Char(ch) = input
                && !is_word_char(ch)
            {
                self.passthrough_word = false;
            }
            return self.make_output(
                EventOutcome::HandledByApp,
                false,
                false,
                false,
                true,
                None,
                0,
            );
        }
        if !self.mode_viet {
            return self.make_output(
                EventOutcome::HandledByApp,
                false,
                false,
                false,
                true,
                None,
                0,
            );
        }
        match input {
            KeyInput::Backspace => {
                if self.word.backspace(self.config.modern_style) {
                    self.render_current();
                    self.make_output(EventOutcome::Compose, true, false, false, false, None, 0)
                } else {
                    self.make_output(
                        EventOutcome::HandledByApp,
                        false,
                        false,
                        false,
                        true,
                        None,
                        0,
                    )
                }
            }
            KeyInput::Char(ch) => {
                let symbol = !is_word_char(ch);
                if symbol && !ch.is_ascii_punctuation() {
                    return self.process_separator(ch, policy);
                }
                if self.word.raw_keys() >= self.limits.max_raw_keys {
                    return if symbol {
                        self.process_separator(ch, policy)
                    } else {
                        self.limit_reached(LimitReason::RawKeys)
                    };
                }
                let saved = self.word;
                if !symbol {
                    self.word.process_char(ch, &self.config, &self.custom);
                } else if !self.word.process_symbol(ch, &self.config, &self.custom) {
                    self.word = saved;
                    return self.process_separator(ch, policy);
                }
                let info = self.render_current();
                let raw_keys = self.word.raw_keys();
                if let Some(reason) = self.limits.check(
                    raw_keys,
                    info.utf8_bytes,
                    info.utf16_units,
                    info.scalars,
                    info.graphemes,
                ) {
                    self.word = saved;
                    return self.limit_reached(reason);
                }
                self.make_output(EventOutcome::Compose, true, false, false, false, None, 0)
            }
        }
    }

    fn process_separator(&mut self, ch: char, policy: KeyPolicy) -> CoreOutput<'_> {
        if self.word.is_empty() {
            self.render_current();
            return self.make_output(
                EventOutcome::HandledByApp,
                false,
                false,
                false,
                true,
                None,
                0,
            );
        }
        self.finish_word(WordEnd::Typed);
        let newline = matches!(ch, '\n' | '\r');
        if policy.insert_separators && !newline && self.append_separator_output(ch) {
            self.make_output(
                EventOutcome::CommitIncludingSeparator,
                true,
                true,
                false,
                false,
                None,
                0,
            )
        } else {
            self.make_output(
                EventOutcome::CommitBeforeSeparator,
                false,
                true,
                false,
                true,
                None,
                0,
            )
        }
    }

    /// `core.md` の優先表に従ってホストイベントを 1 件処理します。
    /// Xử lý một sự kiện chủ phiên theo bảng ưu tiên trong `core.md`.
    pub fn process_event(&mut self, event: HostEvent) -> CoreOutput<'_> {
        self.prepare_call();
        if let HostEvent::SensitiveField { active } = event {
            self.clear_composition();
            self.finalized = false;
            self.passthrough_word = false;
            self.sensitive = active;
            return if active {
                self.make_output(EventOutcome::Protected, false, false, true, true, None, 0)
            } else {
                self.make_output(EventOutcome::Ignored, false, false, false, false, None, 0)
            };
        }
        if self.sensitive {
            self.clear_composition();
            return self.make_output(EventOutcome::Protected, false, false, false, true, None, 0);
        }
        if self.closed {
            return self.make_output(
                EventOutcome::HandledByApp,
                false,
                false,
                false,
                true,
                None,
                0,
            );
        }
        if self.ownership_lost && !matches!(event, HostEvent::OwnershipAcquired) {
            return self.make_output(
                EventOutcome::HandledByApp,
                false,
                false,
                false,
                true,
                None,
                0,
            );
        }
        match event {
            // 機密フィールドは上で返却済みであり、panic しない予備分岐を残します。
            // Trường hợp trường nhạy cảm đã trả ở trên; giữ nhánh dự phòng không panic.
            HostEvent::SensitiveField { .. } => {
                self.make_output(EventOutcome::Protected, false, false, false, true, None, 0)
            }
            HostEvent::OwnershipLost => {
                self.clear_composition();
                self.finalized = false;
                self.passthrough_word = false;
                self.ownership_lost = true;
                self.make_output(EventOutcome::Canceled, false, false, true, true, None, 0)
            }
            HostEvent::OwnershipAcquired => {
                self.clear_composition();
                self.finalized = false;
                self.passthrough_word = false;
                self.ownership_lost = false;
                self.make_output(EventOutcome::Ignored, false, false, false, false, None, 0)
            }
            HostEvent::FocusWillChange { host_allows_commit } => {
                self.container_focus_change(host_allows_commit)
            }
            HostEvent::ModeToggle {
                viet_key,
                auto_repeat,
            } => self.mode_toggle(viet_key, auto_repeat),
            HostEvent::CompositionRejected {
                host_accepted_scalars,
            } => {
                let owned_scalars = self.output().chars().count();
                let accepted = host_accepted_scalars.min(owned_scalars);
                self.clear_composition();
                self.finalized = false;
                self.make_output(
                    EventOutcome::CompositionRejected,
                    false,
                    false,
                    true,
                    false,
                    Some(LimitReason::CompositionRejected),
                    accepted,
                )
            }
            HostEvent::Command { kind, host_cancel } => {
                if host_cancel {
                    self.clear_composition();
                    self.finalized = false;
                    self.make_output(EventOutcome::Canceled, false, false, true, true, None, 0)
                } else if self.word.is_empty() {
                    self.make_output(
                        EventOutcome::HandledByApp,
                        false,
                        false,
                        false,
                        true,
                        None,
                        0,
                    )
                } else {
                    self.finish_word(match kind {
                        HostCommand::Enter | HostCommand::Tab => WordEnd::Typed,
                        HostCommand::Escape => WordEnd::Verbatim,
                        _ => WordEnd::Moved,
                    });
                    self.make_output(
                        EventOutcome::CommitAndHandCommand(kind),
                        false,
                        true,
                        false,
                        true,
                        None,
                        0,
                    )
                }
            }
            HostEvent::Paste => {
                if self.word.is_empty() {
                    self.make_output(
                        EventOutcome::PastePassThrough,
                        false,
                        false,
                        false,
                        true,
                        None,
                        0,
                    )
                } else {
                    self.finish_word(WordEnd::Moved);
                    self.make_output(
                        EventOutcome::PastePassThrough,
                        false,
                        true,
                        false,
                        true,
                        None,
                        0,
                    )
                }
            }
            HostEvent::RestoreKeys if !self.word.is_empty() => {
                self.word.restore_keys();
                self.render_current();
                self.make_output(EventOutcome::Compose, true, false, false, false, None, 0)
            }
            HostEvent::RestoreKeys | HostEvent::Other => self.make_output(
                EventOutcome::HandledByApp,
                false,
                false,
                false,
                true,
                None,
                0,
            ),
        }
    }

    fn container_focus_change(&mut self, host_allows_commit: bool) -> CoreOutput<'_> {
        if self.word.is_empty() {
            self.clear_composition();
            self.finalized = false;
            self.ownership_lost = true;
            return self.make_output(
                EventOutcome::HandledByApp,
                false,
                false,
                false,
                true,
                None,
                0,
            );
        }
        if host_allows_commit {
            self.finish_word(WordEnd::Moved);
            self.ownership_lost = true;
            self.make_output(
                EventOutcome::CommitBeforeMove,
                false,
                true,
                false,
                true,
                None,
                0,
            )
        } else {
            self.clear_composition();
            self.finalized = false;
            self.ownership_lost = true;
            self.make_output(EventOutcome::Canceled, false, false, true, true, None, 0)
        }
    }

    fn mode_toggle(&mut self, viet_key: bool, auto_repeat: bool) -> CoreOutput<'_> {
        if auto_repeat {
            self.render_current();
            return self.make_output(EventOutcome::Ignored, true, false, false, false, None, 0);
        }
        let had_word = !self.word.is_empty();
        if had_word {
            self.finish_word(WordEnd::Moved);
        }
        self.mode_viet = viet_key;
        self.make_output(
            EventOutcome::ModeChanged { viet_key },
            true,
            had_word,
            false,
            false,
            None,
            0,
        )
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.word.clear_zeroize();
        clear_bytes(&mut self.out_buf);
        self.out_len = 0;
    }
}

/// 文字が変換対象の ASCII 単語に属するかどうか。
/// Cho biết ký tự có thuộc từ ASCII đang được biến đổi không.
#[must_use]
fn is_word_char(ch: char) -> bool {
    ch.is_ascii_alphanumeric()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorter_output_leaves_no_earlier_text_in_the_buffer() {
        let mut session = Session::new(TypingConfig::default());
        session.set_macros(MacroTable::new([("nghieng", "x")]).unwrap());
        for ch in "nghieng ".chars() {
            let _ = session.process_key(KeyInput::Char(ch));
        }
        assert_eq!(session.output(), "x");
        assert!(session.out_buf[1..].iter().all(|byte| *byte == 0));
        for ch in "nghieng".chars() {
            let _ = session.process_key(KeyInput::Char(ch));
        }
        for _ in 0..6 {
            let _ = session.process_key(KeyInput::Backspace);
        }
        assert!(session.out_buf[1..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn reset_and_close_zeroize_composition_state() {
        let mut session = Session::new(TypingConfig::default());
        for ch in "tieengs".chars() {
            let _ = session.process_key(KeyInput::Char(ch));
        }
        assert_eq!(session.output(), "tiếng");
        session.reset();
        assert_eq!(session.out_len, 0);
        assert!(session.out_buf.iter().all(|byte| *byte == 0));
        assert!(session.word.is_empty());
        for ch in "dduocwj".chars() {
            let _ = session.process_key(KeyInput::Char(ch));
        }
        assert_eq!(session.output(), "được");
        session.close();
        assert_eq!(session.out_len, 0);
        assert!(session.out_buf.iter().all(|byte| *byte == 0));
        assert!(session.word.is_empty());
        assert!(session.is_closed());
    }
}
