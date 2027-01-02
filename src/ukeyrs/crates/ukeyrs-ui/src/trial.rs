//! Ô Gõ thử: đưa phím qua lõi với bảng phím đang hiện, không lưu chữ đã gõ.
//! 試し入力欄：表示中のキー表でコアに通し、入力した文字は保存しない。
use crate::prefs::Prefs;
use gpui_kit::{component::input::InputState, *};
use std::ops::Range;
use unikey_core::{
    CustomMethod, HostCommand, HostEvent, KeyInput, Session, TypingConfig, TypingMethod,
};

/// Từ đang soạn trong ô Gõ thử.
/// 試し入力欄で入力中の単語。
pub struct Trial {
    /// Ô nhập hiển thị kết quả.
    /// 結果を表示する入力欄。
    pub input: Entity<InputState>,
    session: Session,
    /// Khoảng byte của từ đang soạn. `None` khi chưa soạn từ nào.
    word: Option<Range<usize>>,
}

impl Trial {
    /// Tạo bộ gõ thử cho một ô nhập.
    /// 入力欄に試し入力を結び付ける。
    pub fn new(input: Entity<InputState>) -> Self {
        Self {
            input,
            session: Session::new(TypingConfig::default()),
            word: None,
        }
    }

    /// Kết thúc từ đang soạn và giữ nguyên chữ trên màn hình.
    /// 表示中の文字を残して入力中の単語を終える。
    pub fn end_word(&mut self) {
        self.session.reset();
        self.word = None;
    }

    /// Xử lý một phím. Trả `true` khi phím đã được dùng và không được chuyển tiếp.
    /// キーを 1 つ処理する。使用済みで転送してはならない場合は `true` を返す。
    pub fn key_down(
        &mut self,
        event: &KeyDownEvent,
        keys: &[String],
        prefs: &Prefs,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        let key = &event.keystroke;
        // Ô nhập báo Enter sau khi phím đi qua đây, nên phải kết thúc từ trước khi bỏ nó.
        // 入力欄の Enter 通知はこの処理より後に届くため、単語を破棄する前にここで終える。
        if matches!(key.key.as_str(), "enter" | "tab") {
            self.finish_word(window, cx);
            return false;
        }
        let modifiers = key.modifiers;
        let typed = key
            .key_char
            .as_deref()
            .and_then(|text| {
                let mut chars = text.chars();
                chars.next().filter(|_| chars.next().is_none())
            })
            .filter(|ch| !ch.is_control() && !modifiers.control && !modifiers.platform);
        let Some(ch) = typed.filter(|_| !modifiers.function) else {
            self.end_word();
            return false;
        };
        if !self.owns_cursor(cx) {
            self.end_word();
        }
        let target = self
            .word
            .clone()
            .unwrap_or_else(|| self.input.read(cx).selected_range());
        if self.word.is_none() {
            self.session.reset();
            self.configure(keys, prefs);
        }
        let output = self.session.process_key(KeyInput::Char(ch));
        let composing = output.consumed && output.composing;
        let mut text = String::new();
        if output.consumed || output.finalize {
            text.push_str(output.text);
        }
        if !output.consumed {
            text.push(ch);
        }
        self.replace(target, &text, composing, window, cx);
        true
    }

    /// Xóa một chữ trong từ đang soạn. Trả `false` khi không có từ nào để ô nhập tự xóa.
    /// 入力中の単語から 1 文字消す。単語がなければ `false` を返し、入力欄に任せる。
    pub fn backspace(&mut self, window: &mut Window, cx: &mut App) -> bool {
        let Some(target) = self.word.clone().filter(|_| self.owns_cursor(cx)) else {
            self.end_word();
            return false;
        };
        let output = self.session.process_key(KeyInput::Backspace);
        let (text, composing) = (output.text.to_owned(), output.composing);
        self.replace(target, &text, composing, window, cx);
        true
    }

    /// Kết thúc từ như khi nhấn Enter hoặc Tab, gồm cả tự khôi phục.
    /// Enter や Tab と同じように単語を終える。自動復元も行う。
    pub fn finish_word(&mut self, window: &mut Window, cx: &mut App) {
        if let Some(target) = self.word.clone().filter(|_| self.owns_cursor(cx)) {
            let output = self.session.process_event(HostEvent::Command {
                kind: HostCommand::Enter,
                host_cancel: false,
            });
            let text = output.text.to_owned();
            self.replace(target, &text, false, window, cx);
        }
        self.end_word();
    }

    /// Con trỏ đã rời cuối từ (nhấp chuột, chọn chữ) thì không được sửa từ cũ nữa.
    fn owns_cursor(&self, cx: &App) -> bool {
        self.word
            .as_ref()
            .is_some_and(|word| self.input.read(cx).selected_range() == (word.end..word.end))
    }

    fn replace(
        &mut self,
        target: Range<usize>,
        text: &str,
        composing: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.word = composing.then_some(target.start..target.start + text.len());
        self.input.update(cx, |state, cx| {
            let value = state.value();
            let utf16 = |byte: usize| value[..byte].encode_utf16().count();
            let range = utf16(target.start)..utf16(target.end);
            state.replace_text_in_range(Some(range), text, window, cx);
        });
    }

    /// Bảng phím đang trùng hoặc sai thì gõ chữ nguyên trạng.
    fn configure(&mut self, keys: &[String], prefs: &Prefs) {
        let _ = self.session.update_config(TypingConfig {
            method: TypingMethod::Custom,
            modern_style: prefs.tone == 0,
            free_marking: prefs.flex,
            spell_check: prefs.spell,
            auto_restore: prefs.restore,
            ..TypingConfig::default()
        });
        self.session.set_custom_method(
            CustomMethod::parse(keys.iter().map(String::as_str)).unwrap_or_default(),
        );
    }
}

/// Nhận phím trước bộ gõ của hệ điều hành. Nếu không, khi UKeyRs đang được chọn, ô Gõ thử sẽ dùng bảng phím đã lưu.
/// OS の入力メソッドより先にキーを受け取る。そうしないと UKeyRs の選択中は保存済みのキー表が使われる。
pub struct KeysFirst(ElementInputHandler<InputState>);

impl KeysFirst {
    /// Bọc bộ nhận chữ chuẩn của ô nhập.
    /// 入力欄の標準ハンドラーを包む。
    pub fn new(bounds: Bounds<Pixels>, input: Entity<InputState>) -> Self {
        Self(ElementInputHandler::new(bounds, input))
    }
}

impl InputHandler for KeysFirst {
    fn prefers_ime_for_printable_keys(&mut self, _: &mut Window, _: &mut App) -> bool {
        false
    }
    fn selected_text_range(
        &mut self,
        ignore_disabled_input: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<UTF16Selection> {
        self.0
            .selected_text_range(ignore_disabled_input, window, cx)
    }
    fn marked_text_range(&mut self, window: &mut Window, cx: &mut App) -> Option<Range<usize>> {
        self.0.marked_text_range(window, cx)
    }
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<String> {
        self.0.text_for_range(range, adjusted, window, cx)
    }
    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0.replace_text_in_range(range, text, window, cx);
    }
    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.0
            .replace_and_mark_text_in_range(range, text, selected, window, cx);
    }
    fn unmark_text(&mut self, window: &mut Window, cx: &mut App) {
        self.0.unmark_text(window, cx);
    }
    fn paste(&mut self, item: ClipboardItem, window: &mut Window, cx: &mut App) {
        self.0.paste(item, window, cx);
    }
    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Bounds<Pixels>> {
        self.0.bounds_for_range(range, window, cx)
    }
    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<usize> {
        self.0.character_index_for_point(point, window, cx)
    }
    fn set_selected_text_range(&mut self, range: Range<usize>, window: &mut Window, cx: &mut App) {
        self.0.set_selected_text_range(range, window, cx);
    }
    fn element_bounds(&mut self, window: &mut Window, cx: &mut App) -> Option<Bounds<Pixels>> {
        self.0.element_bounds(window, cx)
    }
    fn text_length_utf16(&mut self, window: &mut Window, cx: &mut App) -> Option<usize> {
        self.0.text_length_utf16(window, cx)
    }
    fn accepts_text_input(&mut self, window: &mut Window, cx: &mut App) -> bool {
        self.0.accepts_text_input(window, cx)
    }
}
