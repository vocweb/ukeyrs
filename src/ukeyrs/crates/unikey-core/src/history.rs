//! 現在の単語の固定容量表示スロット履歴です。
//! Lịch sử ô hiển thị dung lượng cố định cho từ hiện tại.

use crate::limits::MAX_SLOTS;
use crate::types::Shape;
use crate::zeroize::clear_slots;

/// 入力中単語の表示文字または生キー 1 つ分のスロットです。スロットは Backspace が削除する単位です。修飾キーは変更したスロットへ畳み込まれるため、字形付き文字を消すと固定参照の動作と同じく元のキー来歴も消えます。
/// Một ký tự tiếng Việt được hiển thị hoặc phím gốc trong từ đang soạn. Mỗi ô là đơn vị mà Backspace xóa. Phím dấu được gộp vào ô đã thay đổi, nên xóa ký tự có dấu cũng xóa nguồn phím gốc như hành vi tham chiếu đã ghim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Slot {
    /// 小文字 ASCII 基本文字。生文字の場合は 0 です。
    /// Chữ cái ASCII cơ sở dạng thường, hoặc 0 cho ký tự gốc.
    pub base: u8,
    /// 文字が大文字かどうか。
    /// Chữ cái có viết hoa hay không.
    pub upper: bool,
    /// この文字が持つ字形記号です。
    /// Dấu hình chữ trên chữ cái này.
    pub shape: Shape,
    /// `base` が 0 のときの表示生文字です。
    /// Ký tự hiển thị gốc khi `base` bằng không.
    pub literal: Option<char>,
    /// このスロットへ畳み込まれた生キーイベント数です。
    /// Số sự kiện phím gốc được gộp vào ô này.
    pub raw_keys: u16,
    /// uow の o を消して残った ư と、w 単独の ư を区別します。
    /// Phân biệt ư gõ bằng w với ư còn lại sau khi xóa ơ trong ươ.
    pub from_w: bool,
}

impl Slot {
    /// 記憶域消去に使う空の番兵値です。
    /// Giá trị rỗng dùng để xóa vùng lưu trữ.
    pub(crate) const EMPTY: Self = Self {
        base: 0,
        upper: false,
        shape: Shape::None,
        literal: None,
        raw_keys: 0,
        from_w: false,
    };

    /// 入力された ASCII 文字スロットを作ります。
    /// Tạo ô chữ cái ASCII vừa được gõ.
    #[must_use]
    pub(crate) const fn letter(base: u8, upper: bool) -> Self {
        Self {
            base,
            upper,
            shape: Shape::None,
            literal: None,
            raw_keys: 1,
            from_w: false,
        }
    }

    /// ベトナム語文字として解析できない生キースロットを作ります。
    /// Tạo ô phím gốc không thể phân tích thành chữ cái tiếng Việt.
    #[must_use]
    pub(crate) const fn literal(ch: char) -> Self {
        Self {
            base: 0,
            upper: false,
            shape: Shape::None,
            literal: Some(ch),
            raw_keys: 1,
            from_w: false,
        }
    }

    /// このスロットが解析可能な ASCII 基本文字を持つか。
    /// Cho biết ô này có chứa chữ cái ASCII cơ sở để phân tích không.
    #[must_use]
    pub(crate) const fn is_letter(self) -> bool {
        self.base != 0
    }
}

/// 1 単語分の固定スロット配列と生キー数です。
/// Mảng ô cố định kèm số phím gốc cho một từ.
#[derive(Clone, Copy)]
pub(crate) struct History {
    slots: [Slot; MAX_SLOTS],
    len: usize,
    raw_keys: usize,
}

impl History {
    /// ヒープ割り当てなしで空の単語履歴を開始します。
    /// Bắt đầu với lịch sử từ rỗng và không cấp phát heap.
    #[must_use]
    pub(crate) const fn new() -> Self {
        Self {
            slots: [Slot::EMPTY; MAX_SLOTS],
            len: 0,
            raw_keys: 0,
        }
    }

    /// 入力中単語の表示スロット数です。
    /// Số ô hiển thị trong từ đang soạn.
    #[must_use]
    pub(crate) const fn len(&self) -> usize {
        self.len
    }

    /// 単語にスロットがないかどうか。
    /// Từ có rỗng hay không.
    #[must_use]
    pub(crate) const fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// 有効スロットへのスライスです。
    /// Lát cắt qua các ô đang dùng.
    #[must_use]
    pub(crate) fn as_slice(&self) -> &[Slot] {
        &self.slots[..self.len]
    }

    /// スロットを追加し、固定容量が満杯なら false を返します。
    /// Thêm một ô; trả false khi dung lượng cố định đã đầy.
    pub(crate) fn push(&mut self, slot: Slot) -> bool {
        if self.len >= MAX_SLOTS {
            return false;
        }
        self.slots[self.len] = slot;
        self.len += 1;
        self.raw_keys = self.raw_keys.saturating_add(slot.raw_keys as usize);
        true
    }

    /// 末尾スロットとその生キー数を取り除きます。
    /// Xóa ô cuối và số phím gốc của nó.
    pub(crate) fn pop(&mut self) -> Option<Slot> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        let slot = self.slots[self.len];
        self.slots[self.len] = Slot::EMPTY;
        self.raw_keys = self.raw_keys.saturating_sub(slot.raw_keys as usize);
        Some(slot)
    }

    /// 有効スロット 1 つへの可変アクセスです。
    /// Truy cập có thể sửa vào một ô đang dùng.
    #[must_use]
    pub(crate) fn slot_mut(&mut self, index: usize) -> Option<&mut Slot> {
        if index < self.len {
            Some(&mut self.slots[index])
        } else {
            None
        }
    }

    /// 有効スロット 1 つへの読み取りアクセスです。
    /// Truy cập chỉ đọc vào một ô đang dùng.
    #[must_use]
    pub(crate) fn slot(&self, index: usize) -> Option<&Slot> {
        if index < self.len {
            Some(&self.slots[index])
        } else {
            None
        }
    }

    /// 既存スロットと単語合計へ生キーイベントを 1 つ加えます。
    /// Cộng một sự kiện phím gốc vào ô hiện có và tổng của từ.
    pub(crate) fn consume_raw_key(&mut self, index: usize) {
        if index < self.len {
            let next = self.slots[index].raw_keys.saturating_add(1);
            self.slots[index].raw_keys = next;
            self.raw_keys = self.raw_keys.saturating_add(1);
        }
    }

    /// この単語へ畳み込まれた生キーイベント数です。
    /// Số sự kiện phím gốc được gộp vào từ này.
    #[must_use]
    pub(crate) const fn raw_keys(&self) -> usize {
        self.raw_keys
    }

    /// スロットと生キー数を消去し、観測可能なバイトを上書きします。
    /// Xóa các ô và bộ đếm phím gốc, ghi đè byte ở nơi quan sát được.
    pub(crate) fn clear_zeroize(&mut self) {
        clear_slots(&mut self.slots, self.len);
        self.len = 0;
        self.raw_keys = 0;
    }
}

impl Default for History {
    fn default() -> Self {
        Self::new()
    }
}
