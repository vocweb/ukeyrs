//! 所有する marked text の UTF-16 範囲と世代を管理します。
//! Quản lý vùng marked text UTF-16 đang sở hữu và thế hệ.

/// クライアント文書内の UTF-16 単位の範囲です。
/// Vùng đo bằng đơn vị UTF-16 trong tài liệu của client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Utf16Range {
    /// 開始位置（UTF-16 単位）。
    /// Vị trí bắt đầu (đơn vị UTF-16).
    pub location: usize,
    /// 長さ（UTF-16 単位）。
    /// Độ dài (đơn vị UTF-16).
    pub length: usize,
}

impl Utf16Range {
    /// 範囲を構築します。
    /// Tạo vùng.
    #[must_use]
    pub const fn new(location: usize, length: usize) -> Self {
        Self { location, length }
    }
}

/// クライアントが報告する marked range と所有範囲の整合結果です。
/// Kết quả đối chiếu marked range client báo với vùng đang sở hữu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeConsistency {
    /// 現在構成を所有していません。
    /// Không đang sở hữu vùng soạn.
    Inactive,
    /// 報告範囲が所有範囲と一致するか、クライアントが報告しません。
    /// Vùng báo khớp vùng sở hữu hoặc client không báo.
    Consistent,
    /// 報告範囲が所有範囲と食い違います。
    /// Vùng báo không khớp vùng sở hữu.
    Mismatch,
}

/// 1 セッションが所有する marked text の状態です。
/// Trạng thái marked text một phiên đang sở hữu.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Composition {
    active: bool,
    owned: Option<Utf16Range>,
    generation: u64,
}

impl Composition {
    /// 空の構成状態を作ります。
    /// Tạo trạng thái soạn rỗng.
    #[must_use]
    pub fn new() -> Self {
        Self {
            active: false,
            owned: None,
            generation: 1,
        }
    }

    /// 現在 marked text を所有しているか返します。
    /// Trả về có đang sở hữu marked text hay không.
    #[must_use]
    pub const fn active(&self) -> bool {
        self.active
    }

    /// 所有範囲が分かっている場合に返します。
    /// Trả vùng đang sở hữu nếu đã biết.
    #[must_use]
    pub const fn owned(&self) -> Option<Utf16Range> {
        self.owned
    }

    /// 現在の構成世代を返します。
    /// Trả thế hệ soạn hiện tại.
    #[must_use]
    pub const fn generation(&self) -> u64 {
        self.generation
    }

    /// クライアント報告範囲と所有範囲を照合し、必要なら未把握範囲を取り込みます。
    /// Đối chiếu vùng client báo với vùng sở hữu, tiếp nhận vùng chưa biết khi cần.
    pub fn reconcile(&mut self, client_marked: Option<Utf16Range>) -> RangeConsistency {
        if !self.active {
            return RangeConsistency::Inactive;
        }
        match (self.owned, client_marked) {
            (Some(a), Some(b)) if a == b => RangeConsistency::Consistent,
            (Some(_), Some(_)) => RangeConsistency::Mismatch,
            (Some(_), None) => RangeConsistency::Consistent,
            (None, Some(b)) => {
                self.owned = Some(b);
                RangeConsistency::Consistent
            }
            (None, None) => RangeConsistency::Consistent,
        }
    }

    /// marked text 更新時に渡す置換範囲を返します。未知なら `None` です。
    /// Trả vùng thay thế khi cập nhật marked text; `None` nếu chưa biết.
    #[must_use]
    pub fn replacement_range(&self, client_marked: Option<Utf16Range>) -> Option<Utf16Range> {
        if self.active {
            self.owned.or(client_marked)
        } else {
            None
        }
    }

    /// marked text 更新後の所有範囲を記録します。
    /// Ghi vùng sở hữu sau khi cập nhật marked text.
    pub fn apply_marked_update(
        &mut self,
        replacement: Option<Utf16Range>,
        new_text: &str,
        still_composing: bool,
    ) {
        if still_composing {
            self.active = true;
            self.owned = replacement.map(|range| Utf16Range {
                location: range.location,
                length: utf16_units(new_text),
            });
        } else {
            self.end();
        }
    }

    /// 確定または取消の前に置換範囲を取り出して構成を終了します。
    /// Lấy vùng thay thế rồi kết thúc soạn trước khi chốt hoặc hủy.
    pub fn take_replacement_and_end(&mut self) -> Option<Utf16Range> {
        let range = self.owned;
        self.end();
        range
    }

    /// 構成状態を終了し世代を進めます。
    /// Kết thúc trạng thái soạn và tăng thế hệ.
    pub fn end(&mut self) {
        self.active = false;
        self.owned = None;
        self.generation = self.generation.wrapping_add(1);
        if self.generation == 0 {
            self.generation = 1;
        }
    }
}

/// 文字列の UTF-16 コード単位長を返します。
/// Trả độ dài đơn vị mã UTF-16 của chuỗi.
#[must_use]
pub fn utf16_units(text: &str) -> usize {
    text.encode_utf16().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selection_range_uses_utf16_units_for_emoji_and_vietnamese() {
        assert_eq!(utf16_units("tiếng"), 5);
        assert_eq!(utf16_units("😀"), 2);
        assert_eq!(utf16_units("a😀e\u{0301}"), 5);
    }

    #[test]
    fn reconcile_detects_changed_client_range_and_adopts_unknown() {
        let mut composition = Composition::new();
        assert_eq!(
            composition.reconcile(Some(Utf16Range::new(4, 2))),
            RangeConsistency::Inactive
        );
        composition.apply_marked_update(Some(Utf16Range::new(4, 2)), "an", true);
        assert_eq!(composition.owned(), Some(Utf16Range::new(4, 2)));
        assert_eq!(
            composition.reconcile(Some(Utf16Range::new(4, 2))),
            RangeConsistency::Consistent
        );
        assert_eq!(
            composition.reconcile(Some(Utf16Range::new(5, 2))),
            RangeConsistency::Mismatch
        );
        let mut unknown = Composition::new();
        unknown.apply_marked_update(None, "an", true);
        assert_eq!(unknown.owned(), None);
        assert_eq!(
            unknown.reconcile(Some(Utf16Range::new(9, 2))),
            RangeConsistency::Consistent
        );
        assert_eq!(unknown.owned(), Some(Utf16Range::new(9, 2)));
    }

    #[test]
    fn ending_composition_increments_generation_and_drops_owned_range() {
        let mut composition = Composition::new();
        let first = composition.generation();
        composition.apply_marked_update(Some(Utf16Range::new(0, 0)), "tiếng", true);
        let replacement = composition.take_replacement_and_end();
        assert_eq!(replacement, Some(Utf16Range::new(0, 5)));
        assert!(!composition.active());
        assert_eq!(composition.owned(), None);
        assert_ne!(composition.generation(), first);
    }
}
