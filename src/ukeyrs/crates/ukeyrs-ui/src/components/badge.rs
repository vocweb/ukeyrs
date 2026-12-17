//! Nhãn trạng thái dạng viên đúng màu/mô tả Foundations.
//! Foundations の色・説明に沿ったピル型バッジ。

use gpui_kit::component::StyledExt as _;
use gpui_kit::component::tag::Tag;
use gpui_kit::{
    App, IntoElement, ParentElement as _, RenderOnce, SharedString, StyleRefinement, Styled, Window,
};

use crate::tokens;

/// Sắc thái badge theo trạng thái.
/// 状態別のバッジ色。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TagTone {
    /// Mặc định xám.
    /// 既定のグレー。
    #[default]
    Neutral,
    /// Đang hoạt động/thành công.
    /// 有効／成功。
    Success,
    /// Mở rộng/thông tin.
    /// 拡張／情報。
    Info,
    /// Cần chú ý.
    /// 注意。
    Warning,
    /// Nguy hiểm.
    /// 危険。
    Danger,
}

impl TagTone {
    fn colors(self) -> (gpui_kit::Rgba, gpui_kit::Rgba) {
        match self {
            Self::Neutral => (tokens::NEUTRAL_BADGE_BG, tokens::NEUTRAL_BADGE_FG),
            Self::Success => (tokens::SUCCESS_SOFT_BG, tokens::SUCCESS_SOFT_FG),
            Self::Info => (tokens::INFO_BADGE_BG, tokens::INFO_BADGE_FG),
            Self::Warning => (tokens::WARNING_BADGE_BG, tokens::WARNING_BADGE_FG),
            Self::Danger => (tokens::DANGER_BG, tokens::DANGER_FG),
        }
    }
}

/// Nhãn trạng thái 18 px bo tròn 9 px.
/// 18 px・角丸 9 px の状態バッジ。
#[derive(Clone, IntoElement)]
pub struct UiTag {
    label: SharedString,
    tone: TagTone,
    style: StyleRefinement,
}

impl UiTag {
    /// Tạo badge với nội dung và sắc thái.
    /// 内容と色種別を指定してバッジを生成する。
    pub fn new(label: impl Into<SharedString>, tone: TagTone) -> Self {
        Self {
            label: label.into(),
            tone,
            style: StyleRefinement::default(),
        }
    }

    /// Đặt lại sắc thái.
    /// 色種別を設定し直す。
    pub fn tone(mut self, tone: TagTone) -> Self {
        self.tone = tone;
        self
    }
}

impl Styled for UiTag {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiTag {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let (bg, fg) = self.tone.colors();
        Tag::custom(bg.into(), fg.into(), bg.into())
            .h(tokens::BADGE_HEIGHT)
            .px(gpui_kit::px(7.))
            .rounded(tokens::RADIUS_PILL)
            .text_size(tokens::FONT_SIZE_CAPTION)
            .font_weight(gpui_kit::FontWeight::SEMIBOLD)
            .line_height(gpui_kit::relative(1.))
            .border_color(bg)
            .child(self.label)
            .refine_style(&self.style)
    }
}
