//! Hộp thoại GPUI Kit phủ theme token, giữ focus trap/Esc/Enter của framework.
//! フレームワークのフォーカストラップ／Esc／Enter を保つ GPUI Kit ダイアログ。

use std::rc::Rc;

use gpui_kit::component::WindowExt as _;
use gpui_kit::component::button::ButtonVariant;
use gpui_kit::component::dialog::{AlertDialog, Dialog, DialogContent, DialogId};
use gpui_kit::component::label::Label;
use gpui_kit::{
    AnyElement, App, ClickEvent, FontWeight, IntoElement, Pixels, RenderOnce, SharedString, Styled,
    Window, px,
};

use crate::components::{DialogActionHandler, DialogContentBuilder, ElementBuilder};
use crate::tokens;

/// Cấu hình AlertDialog xác nhận hành động.
/// 操作確認用 AlertDialog の設定。
#[derive(Clone)]
pub struct AlertDialogConfig {
    /// Tiêu đề hộp thoại.
    /// ダイアログタイトル。
    pub title: SharedString,
    /// Mô tả nghiệp vụ.
    /// 業務説明。
    pub description: SharedString,
    /// Nhãn nút xác nhận.
    /// 確認ボタンのラベル。
    pub confirm_label: SharedString,
    /// Nhãn nút hủy.
    /// キャンセルボタンのラベル。
    pub cancel_label: SharedString,
    /// Dùng màu nguy hiểm cho nút xác nhận.
    /// 確認ボタンに危険色を使う。
    pub danger: bool,
    /// Chiều rộng hộp thoại; mặc định 280 px.
    /// ダイアログ幅。既定 280 px。
    pub width: Pixels,
    /// Callback xác nhận; trả `true` để đóng.
    /// 確認コールバック。`true` で閉じる。
    pub on_confirm: Option<DialogActionHandler>,
    /// Callback hủy; trả `true` để đóng.
    /// キャンセルコールバック。`true` で閉じる。
    pub on_cancel: Option<DialogActionHandler>,
}

impl AlertDialogConfig {
    /// Tạo cấu hình cơ bản.
    /// 基本設定を生成する。
    pub fn new(
        title: impl Into<SharedString>,
        description: impl Into<SharedString>,
        confirm_label: impl Into<SharedString>,
        cancel_label: impl Into<SharedString>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            confirm_label: confirm_label.into(),
            cancel_label: cancel_label.into(),
            danger: false,
            width: px(280.),
            on_confirm: None,
            on_cancel: None,
        }
    }

    /// Chọn màu nguy hiểm cho nút xác nhận.
    /// 確認ボタンを危険色にする。
    pub fn danger(mut self, danger: bool) -> Self {
        self.danger = danger;
        self
    }

    /// Đặt chiều rộng.
    /// 幅を設定する。
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into();
        self
    }
    /// Đặt callback xác nhận.
    /// 確認コールバックを設定する。
    pub fn on_confirm(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_confirm = Some(Rc::new(handler));
        self
    }

    /// Đặt callback hủy.
    /// キャンセルコールバックを設定する。
    pub fn on_cancel(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) -> bool + 'static,
    ) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }
}

/// Mở AlertDialog với nút hủy đứng trước để focus khởi tạo an toàn.
/// キャンセルを先に置き、初期フォーカスを安全にする AlertDialog を開く。
pub fn open_alert_dialog(window: &mut Window, cx: &mut App, config: AlertDialogConfig) -> DialogId {
    window.open_alert_dialog(cx, move |alert: AlertDialog, _, _| {
        let mut alert = alert
            .title(config.title.clone())
            .description(config.description.clone())
            .bg(tokens::DIALOG_SURFACE)
            .border_1()
            .border_color(tokens::DIALOG_BORDER)
            .rounded(tokens::RADIUS_GROUP)
            .p(px(20.))
            .confirm()
            .ok_text(config.confirm_label.clone())
            .cancel_text(config.cancel_label.clone())
            .width(config.width);
        if config.danger {
            alert = alert
                .ok_variant(ButtonVariant::Danger)
                .cancel_variant(ButtonVariant::Secondary);
        }
        if let Some(on_confirm) = config.on_confirm.clone() {
            alert = alert.on_ok(move |event, window, cx| on_confirm(event, window, cx));
        }
        if let Some(on_cancel) = config.on_cancel.clone() {
            alert = alert.on_cancel(move |event, window, cx| on_cancel(event, window, cx));
        }
        alert
    })
}

/// Cấu hình Dialog tổng quát.
/// 汎用 Dialog の設定。
#[derive(Clone)]
pub struct DialogConfig {
    /// Tiêu đề hộp thoại.
    /// ダイアログタイトル。
    pub title: SharedString,
    /// Chiều rộng; mặc định 300 px.
    /// 幅。既定 300 px。
    pub width: Pixels,
    /// Hiện nút đóng góc trên.
    /// 右上の閉じるボタンを表示する。
    pub close_button: bool,
    /// Builder nội dung nhận `DialogContent`.
    /// `DialogContent` を受け取る内容ビルダー。
    pub content: DialogContentBuilder,
    /// Builder footer tùy chọn.
    /// 任意のフッタービルダー。
    pub footer: Option<ElementBuilder>,
    /// Căn giữa theo chiều dọc thay vì lệch trên.
    /// 上寄せではなく垂直中央に配置する。
    pub centered: bool,
    /// Bật lớp phủ tối phía sau dialog.
    /// ダイアログ背後の暗いオーバーレイを設定する。
    pub overlay: bool,
    /// Khoảng cách trên tùy chọn thay cho mặc định 1/10 chiều cao.
    /// 既定の高さ 1/10 の代わりに使う上部余白。
    pub margin_top: Option<Pixels>,
}

impl DialogConfig {
    /// Tạo cấu hình Dialog.
    /// Dialog 設定を生成する。
    pub fn new(
        title: impl Into<SharedString>,
        content: impl Fn(DialogContent, &mut Window, &mut App) -> DialogContent + 'static,
    ) -> Self {
        Self {
            title: title.into(),
            width: px(300.),
            close_button: true,
            content: Rc::new(content),
            footer: None,
            centered: false,
            overlay: true,
            margin_top: None,
        }
    }

    /// Đặt chiều rộng.
    /// 幅を設定する。
    pub fn width(mut self, width: impl Into<Pixels>) -> Self {
        self.width = width.into();
        self
    }
    /// Bật/tắt lớp phủ tối phía sau dialog.
    /// ダイアログ背後の暗いオーバーレイを設定する。
    pub fn overlay(mut self, overlay: bool) -> Self {
        self.overlay = overlay;
        self
    }

    /// Đặt khoảng cách trên của dialog.
    /// ダイアログの上部余白を設定する。
    pub fn margin_top(mut self, margin_top: impl Into<Pixels>) -> Self {
        self.margin_top = Some(margin_top.into());
        self
    }

    /// Bật/tắt nút đóng của dialog.
    /// ダイアログの閉じるボタンを設定する。
    pub fn close_button(mut self, close_button: bool) -> Self {
        self.close_button = close_button;
        self
    }

    /// Căn giữa theo chiều dọc.
    /// 垂直中央に配置する。
    pub fn centered(mut self, centered: bool) -> Self {
        self.centered = centered;
        self
    }

    /// Đặt footer.
    /// フッターを設定する。
    pub fn footer(
        mut self,
        footer: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        self.footer = Some(Rc::new(footer));
        self
    }
}

/// Mở Dialog tổng quát với focus trap của GPUI Kit.
/// GPUI Kit のフォーカストラップ付き汎用 Dialog を開く。
pub fn open_dialog(window: &mut Window, cx: &mut App, config: DialogConfig) -> DialogId {
    window.open_dialog(cx, move |dialog: Dialog, window, cx| {
        let build = config.content.clone();
        let mut dialog = dialog
            .title(
                Label::new(config.title.clone())
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD),
            )
            .width(config.width)
            .close_button(config.close_button);
        if config.centered {
            dialog = dialog.centered();
        }
        if !config.overlay {
            dialog = dialog.overlay(false);
        }
        if let Some(margin_top) = config.margin_top {
            dialog = dialog.margin_top(margin_top);
        }
        let mut dialog = dialog
            .px(px(18.))
            .pt(px(20.))
            .pb(px(18.5))
            .gap(px(21.5))
            .bg(tokens::GROUP_BOX_BG)
            .border_1()
            .border_color(tokens::DIALOG_BORDER)
            .rounded(tokens::RADIUS_WINDOW)
            .content(move |content, window, cx| build(content, window, cx));
        if let Some(footer) = config.footer.clone() {
            dialog = dialog.footer(footer(window, cx));
        }
        dialog
    })
}

/// Đóng dialog trên cùng.
/// 最上位ダイアログを閉じる。
pub fn close_dialog(window: &mut Window, cx: &mut App) {
    window.close_dialog(cx);
}

/// Wrapper dialog khai báo cho gallery/test.
/// ギャラリー／テスト用の宣言型ダイアログラッパー。
#[derive(IntoElement)]
pub struct UiDialog {
    inner: Dialog,
}

impl UiDialog {
    /// Tạo wrapper từ `Dialog` đang dựng.
    /// 構築済み `Dialog` からラッパーを作る。
    pub fn new(inner: Dialog) -> Self {
        Self { inner }
    }
}

impl RenderOnce for UiDialog {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.inner
    }
}
