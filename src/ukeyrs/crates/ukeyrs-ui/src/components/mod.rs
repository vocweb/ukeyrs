//! Thư viện component dùng chung của UKeyRs trên nền GPUI Kit.
//! UKeyRs の GPUI Kit ベース共通コンポーネント群。

pub mod alert;
pub mod badge;
pub mod button;
pub mod checkbox_radio;
pub mod dialog;
pub mod input;
pub mod kbd;
pub mod popover;
pub mod select;
pub mod settings;
pub mod sidebar;
pub mod status_bar;
pub mod stepper;
pub mod switch;
pub mod title_bar;
pub mod toggle_group;
pub mod window;

pub use alert::*;
pub use badge::*;
pub use button::*;
pub use checkbox_radio::*;
pub use dialog::*;
pub use input::*;
pub use kbd::*;
pub use popover::*;
pub use select::*;
pub use settings::*;
pub use sidebar::*;
pub use status_bar::*;
pub use stepper::*;
pub use switch::*;
pub use title_bar::*;
pub use toggle_group::*;
pub use window::*;

use std::rc::Rc;

use gpui_kit::component::Size as GpuiSize;
use gpui_kit::component::dialog::DialogContent;
use gpui_kit::{AnyElement, App, ClickEvent, Pixels, Window};

use crate::tokens;

/// Callback sự kiện click chung của control.
/// コントロール共通のクリックコールバック。
pub type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
/// Callback thay đổi trạng thái bool.
/// bool 状態変更コールバック。
pub type BoolHandler = Rc<dyn Fn(&bool, &mut Window, &mut App)>;
/// Callback thay đổi chỉ số mục.
/// 項目インデックス変更コールバック。
pub type IndexHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
/// Callback hành động dialog trả `true` để đóng.
/// ダイアログ操作コールバック（`true` で閉じる）。
pub type DialogActionHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static>;
/// Builder nội dung dialog theo `DialogContent`.
/// `DialogContent` に内容を追加するビルダー。
pub type DialogContentBuilder =
    Rc<dyn Fn(DialogContent, &mut Window, &mut App) -> DialogContent + 'static>;
/// Builder phần tử tùy biến không phụ thuộc kiểu.
/// 任意要素を返すビルダー。
pub type ElementBuilder = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement + 'static>;

/// Kích thước control theo thang của Foundations.
/// Foundations のコントロールサイズ段階。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UiSize {
    /// 20 px, dùng cho segmented/toggle và nút nhỏ.
    /// 20 px。セグメント／トグルと小型ボタン用。
    XSmall,
    /// 24 px.
    /// 24 px。
    Small,
    /// 26 px, mặc định cho nút và ô nhập.
    /// 26 px。ボタンと入力欄の既定。
    #[default]
    Medium,
    /// 28 px.
    /// 28 px。
    Large,
    /// 30 px, dùng cho nút chuyển chế độ chính.
    /// 30 px。メイン切替ボタン用。
    XLarge,
}

impl UiSize {
    /// Chiều cao pixel thực tế của control.
    /// コントロールの実ピクセル高さ。
    pub const fn height(self) -> Pixels {
        match self {
            Self::XSmall => tokens::CONTROL_HEIGHT_XS,
            Self::Small => tokens::CONTROL_HEIGHT_SM,
            Self::Medium => tokens::CONTROL_HEIGHT_MD,
            Self::Large => tokens::CONTROL_HEIGHT_LG,
            Self::XLarge => tokens::CONTROL_HEIGHT_XL,
        }
    }

    /// Kích thước tương ứng cho API GPUI Kit.
    /// GPUI Kit API 用の対応サイズ。
    pub const fn gpui(self) -> GpuiSize {
        match self {
            Self::XSmall => GpuiSize::XSmall,
            Self::Small | Self::Medium => GpuiSize::Small,
            Self::Large | Self::XLarge => GpuiSize::Medium,
        }
    }
}
