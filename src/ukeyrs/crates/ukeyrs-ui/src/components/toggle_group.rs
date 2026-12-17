//! Nhóm toggle một-chọn dạng segmented đúng Foundations.
//! Foundations 準拠の単一選択セグメント型トグルグループ。

use std::rc::Rc;

use gpui_kit::component::button::{Toggle, ToggleGroup, ToggleVariants as _};
use gpui_kit::component::label::Label;
use gpui_kit::component::{Disableable as _, StyledExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::{
    App, ElementId, FontWeight, IntoElement, ParentElement as _, Pixels, RenderOnce, SharedString,
    StyleRefinement, Styled, Window, div, px,
};

use crate::components::IndexHandler;
use crate::tokens;

/// Nhóm toggle một-chọn có nền segmented.
/// セグメント背景付きの単一選択トグルグループ。
#[derive(Clone, IntoElement)]
pub struct UiToggleGroup {
    id: ElementId,
    options: Vec<SharedString>,
    selected: usize,
    single: bool,
    disabled: bool,
    accessibility_label: Option<SharedString>,
    on_change: Option<IndexHandler>,
    height: Pixels,
    fill: bool,
    badges: Vec<SharedString>,
    plain_badges: bool,
    style: StyleRefinement,
}

impl UiToggleGroup {
    /// Tạo nhóm từ danh sách nhãn.
    /// ラベル一覧からグループを生成する。
    pub fn new(id: impl Into<ElementId>, options: impl IntoIterator<Item = SharedString>) -> Self {
        Self {
            id: id.into(),
            options: options.into_iter().collect(),
            selected: 0,
            single: true,
            disabled: false,
            accessibility_label: None,
            on_change: None,
            height: tokens::CONTROL_HEIGHT_XS,
            fill: false,
            badges: Vec::new(),
            plain_badges: false,
            style: StyleRefinement::default(),
        }
    }
    /// Đặt index đang chọn.
    /// 選択中インデックスを設定する。
    pub fn selected(mut self, selected: usize) -> Self {
        self.selected = selected;
        self
    }
    /// Cho phép chọn nhiều hay một; mặc định một.
    /// 複数選択か単一選択か。既定は単一。
    pub fn single(mut self, single: bool) -> Self {
        self.single = single;
        self
    }
    /// Bật/tắt disabled.
    /// 無効状態を設定する。
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    /// Đặt tên trợ năng cho nhóm.
    /// グループのアクセシブル名を設定する。
    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        self.accessibility_label = Some(label.into());
        self
    }
    /// Callback nhận index mới khi chọn.
    /// 選択時に新しいインデックスを受け取るコールバック。
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }
    /// Đặt chiều cao nút trong segmented (mặc định 20 px).
    /// セグメント内ボタンの高さを設定する（既定 20 px）。
    pub fn height(mut self, height: impl Into<Pixels>) -> Self {
        self.height = height.into();
        self
    }
    /// Kéo giãn segmented hết chiều rộng và chia đều các nút.
    /// セグメントを横幅いっぱいに広げ、各ボタンを均等割り付けする。
    pub fn fill(mut self, fill: bool) -> Self {
        self.fill = fill;
        self
    }
    /// Gắn huy hiệu chữ phía trước nhãn từng tuỳ chọn (ví dụ V/E).
    /// 各選択肢のラベルの前に文字バッジを付ける（例: V/E）。
    pub fn badges(mut self, badges: impl IntoIterator<Item = SharedString>) -> Self {
        self.badges = badges.into_iter().collect();
        self
    }
    /// Hiển thị huy hiệu dạng chữ đậm không khung thay vì ô có viền (trang Cài đặt).
    /// 設定ページ向けに枠なしの太字バッジ文字を表示する。
    pub fn plain_badges(mut self, plain: bool) -> Self {
        self.plain_badges = plain;
        self
    }
}

impl Styled for UiToggleGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for UiToggleGroup {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        let selected = self.selected;
        let disabled = self.disabled;
        let single = self.single;
        let options = self.options;
        let on_change = self.on_change;
        let id = self.id.clone();
        let height = self.height;
        let fill = self.fill;
        let badges = self.badges;
        let plain_badges = self.plain_badges;
        let mut group = ToggleGroup::new(id.clone())
            .children(options.into_iter().enumerate().map(move |(ix, label)| {
                let checked = ix == selected;
                let badge = badges.get(ix).cloned();
                let text_color = if checked {
                    tokens::PRIMARY_FOREGROUND
                } else {
                    tokens::FOREGROUND
                };
                Toggle::new((id.clone(), SharedString::from(format!("toggle-{ix}"))))
                    .ghost()
                    .checked(checked)
                    .disabled(disabled)
                    .when_some(badge, |this, badge| {
                        if plain_badges {
                            this.child(
                                Label::new(badge)
                                    .text_size(tokens::FONT_SIZE_BODY)
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(text_color),
                            )
                        } else {
                            this.child(
                                div()
                                    .w(px(18.))
                                    .h(px(16.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .rounded(px(4.))
                                    .border(px(1.5))
                                    .border_color(text_color)
                                    .text_size(px(10.))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(text_color)
                                    .child(
                                        Label::new(badge).text_size(px(10.)).text_color(text_color),
                                    ),
                            )
                        }
                    })
                    .label(label)
                    .when(fill, |this| this.flex_1())
                    .h(height)
                    .px(tokens::SPACE_12)
                    .gap(px(6.))
                    .text_size(tokens::FONT_SIZE_BODY)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(text_color)
                    .when(checked, |this| {
                        this.bg(tokens::TAB_ACTIVE_BG)
                            .font_weight(FontWeight::SEMIBOLD)
                    })
                    .rounded(tokens::RADIUS_SMALL_CONTROL)
            }))
            .when(fill, |this| this.w_full())
            .on_click(move |states: &Vec<bool>, window, cx| {
                if let Some(on_change) = &on_change
                    && let Some(index) = states.iter().position(|checked| *checked)
                {
                    on_change(index, window, cx);
                }
            });
        if single {
            group = group.single();
        }
        if fill {
            group = group.w_full();
        }
        // ToggleGroup mặc định gap 8 px khi chưa segmented; thiết kế dùng 2 px.
        // セグメント間ギャップはデザインどおり 2px に固定する。
        group = group.gap(px(2.));
        if let Some(label) = self.accessibility_label {
            group = group.accessibility_label(label);
        }
        div()
            .flex()
            .items_center()
            .when(fill, |this| this.w_full())
            .p(gpui_kit::px(2.))
            .gap(gpui_kit::px(2.))
            .rounded(gpui_kit::px(7.))
            .bg(tokens::TAB_BAR_BG)
            .border_1()
            .border_color(gpui_kit::rgba(0xFFFFFF0F))
            .child(group)
            .refine_style(&self.style)
    }
}
