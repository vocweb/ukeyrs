//! Các mảnh dùng chung cho mọi màn hình. Không tự tạo biến thể khác của các mảnh này.
use crate::{OS, prefs, tr};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme, Icon, IndexPath, Sizable, StyledExt as _, TitleBar,
        alert::Alert,
        button::{Button, ButtonVariants},
        h_flex,
        kbd::Kbd,
        searchable_list::SearchableVec,
        select::{SelectGroup, SelectState},
        tab::{Tab, TabBar},
        tag::Tag,
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};

/// Phím đổi nguồn nhập do hệ điều hành quản lý, chỉ hiển thị.
pub fn source_keys() -> Vec<SharedString> {
    labels(if OS == "macos" {
        &["⌃", "Space"]
    } else if OS == "windows" {
        &["Win", "Space"]
    } else {
        &["Ctrl", "Space"]
    })
}
/// Phím chuyển nguồn nhập kế tiếp do hệ điều hành quản lý, chỉ hiển thị.
/// OS が管理する次の入力ソース切り替えキー。表示専用。
pub fn next_keys() -> Vec<SharedString> {
    labels(if OS == "macos" {
        &["⌃", "⌥", "Space"]
    } else if OS == "windows" {
        &["Win", "Shift", "Space"]
    } else {
        &["Super", "Space"]
    })
}
fn labels(keys: &[&'static str]) -> Vec<SharedString> {
    keys.iter().map(|k| SharedString::from(*k)).collect()
}
/// Hiển thị danh sách nhãn phím dạng phím bấm.
/// キーラベルの一覧をキーキャップとして表示する。
pub fn keys(labels: &[SharedString]) -> Div {
    h_flex()
        .gap_1()
        .children(labels.iter().map(|k| Kbd::label(k.clone()).outline()))
}

/// Khung cửa sổ: TitleBar nền đặc rồi đến nội dung.
pub fn frame(title_key: &str, body: impl IntoElement, cx: &App) -> Div {
    let title = tr(title_key);
    let bar = TitleBar::new().bg(cx.theme().title_bar);
    let bar = if OS == "macos" {
        bar.child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .font_semibold()
                .child(title),
        )
    } else {
        bar.child(
            h_flex()
                .gap_2()
                .child(app_icon(16.))
                .child(div().text_xs().child(title)),
        )
    };
    v_flex()
        .size_full()
        .bg(cx.theme().background)
        .text_color(cx.theme().foreground)
        .text_sm()
        .child(bar)
        .child(div().flex_1().min_h_0().child(body))
}

/// Màu ngữ nghĩa cho ô icon nhỏ.
/// 小さなアイコン枠の意味別カラー。
#[derive(Clone, Copy)]
pub enum Tone {
    /// Thành công, màu xanh lá.
    /// 成功（緑）。
    Success,
    /// Trung tính, màu nền phụ.
    /// 中立（副背景色）。
    Neutral,
    /// Cảnh báo, màu vàng nâu.
    /// 警告（黄褐色）。
    Warning,
    /// Nhấn mạnh, màu chính.
    /// 強調（主色）。
    Accent,
}

/// Nhãn chữ. Tag::info() và Tag::success() tô nền đặc, nên dùng Tag::custom để có nền mờ và chữ màu.
fn tag(label: SharedString, bg: u32, fg: u32) -> AnyElement {
    Tag::custom(rgba(bg).into(), rgb(fg).into(), transparent_black())
        .small()
        .rounded_full()
        .child(label)
        .into_any_element()
}
/// Nhãn đánh dấu tính năng Mở rộng.
/// 拡張機能を示すラベル。
pub fn ext_tag() -> AnyElement {
    tag(tr("ext"), 0x0A84FF2E, 0x7DBBFF)
}
/// Nhãn trạng thái trung tính.
/// 中立状態のラベル。
pub fn neutral_tag(label: SharedString) -> AnyElement {
    tag(label, 0x3A3A3CFF, 0xD1D1D6)
}
/// Nhãn trạng thái thành công.
/// 成功状態のラベル。
pub fn success_tag(label: SharedString) -> AnyElement {
    tag(label, 0x30D15829, 0x5FE07F)
}
/// Nhãn trạng thái cảnh báo.
/// 警告状態のラベル。
pub fn warning_tag(label: SharedString) -> AnyElement {
    tag(label, 0xFF9F0A29, 0xFFB86B)
}

/// Thanh chọn một. TabBar::segmented() tô mục đang chọn bằng màu nền cửa sổ nên chìm, vì vậy dùng kiểu pill.
pub fn choice_bar(
    id: &'static str,
    labels: impl IntoIterator<Item = SharedString>,
    selected: usize,
    wide: bool,
    on: bool,
    change: impl Fn(&usize, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let tabs = labels.into_iter().map(|label| {
        let tab = Tab::new().label(label).disabled(!on);
        if wide { tab.flex_1() } else { tab }
    });
    div()
        .when(wide, |this| this.w_full())
        .p(px(2.))
        .rounded_full()
        .bg(rgb(0x3A3A3C))
        .opacity(if on { 1. } else { 0.45 })
        .child(
            TabBar::new(id)
                .pill()
                .small()
                .when(wide, |this| this.w_full())
                .selected_index(selected)
                .children(tabs.collect::<Vec<_>>())
                .on_click(change),
        )
}

/// Alert có chữ nội dung màu thường, chỉ icon và viền mang màu.
pub fn notice(
    id: &'static str,
    warning: bool,
    title: Option<SharedString>,
    body: SharedString,
    cx: &App,
) -> Alert {
    let (alert, icon, color) = if warning {
        (
            Alert::warning(id, body),
            IconName::TriangleAlert,
            cx.theme().warning,
        )
    } else {
        (Alert::info(id, body), IconName::Info, cx.theme().info)
    };
    let alert = alert
        .icon(Icon::new(icon).text_color(color))
        .text_color(cx.theme().foreground)
        .small();
    match title {
        Some(title) => alert.title(title),
        None => alert,
    }
}
/// Alert kèm nút. Alert của kit không có chỗ cho nút, nên nút đứng bên phải.
pub fn notice_with(alert: Alert, button: Button) -> Div {
    h_flex()
        .gap_2()
        .child(div().flex_1().min_w_0().child(alert))
        .child(button)
}
/// Dòng lỗi nằm ngay dưới ô nhập.
/// Dòng lỗi màu đỏ có icon cảnh báo.
/// 警告アイコン付きの赤いエラー行。
pub fn error_line(text: SharedString, cx: &App) -> Div {
    h_flex()
        .gap_1()
        .text_sm()
        .text_color(cx.theme().red)
        .child(Icon::new(IconName::TriangleAlert).small())
        .child(text)
}
/// Chữ phụ màu mờ dùng cho mô tả và trạng thái chưa sẵn sàng.
/// 説明や未準備状態に使う淡色の補助文字。
pub fn muted(text: impl Into<SharedString>, cx: &App) -> Div {
    div()
        .text_sm()
        .text_color(cx.theme().muted_foreground)
        .child(text.into())
}
/// Nút viền cỡ nhỏ, dùng cho mọi nút phụ trong cửa sổ.
pub fn small_button(id: &'static str, key: &str) -> Button {
    Button::new(id).outline().small().label(tr(key))
}
/// Nút chỉ có icon. Bắt buộc có tooltip và nhãn trợ năng.
pub fn icon_button(id: &'static str, icon: IconName, tip: &str) -> Button {
    Button::new(id)
        .ghost()
        .small()
        .icon(icon)
        .tooltip(tr(tip))
        .accessibility_label(tr(tip))
}
/// Ô vuông nhỏ chứa icon theo màu ngữ nghĩa.
/// 意味別カラーのアイコンを入れた小さな角丸枠。
pub fn icon_tile(icon: IconName, tone: Tone, cx: &App) -> Div {
    let bg = match tone {
        Tone::Success => rgb(0x248A3D).into(),
        Tone::Neutral => cx.theme().secondary,
        Tone::Warning => rgb(0x8A5A00).into(),
        Tone::Accent => cx.theme().primary,
    };
    div()
        .flex_shrink_0()
        .size(px(28.))
        .rounded(px(7.))
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .text_color(white())
        .child(Icon::new(icon).small())
}
/// Danh sách bước đánh số trong hộp nền.
pub fn numbered(steps: &[&str], cx: &App) -> impl IntoElement + use<> {
    use gpui_kit::component::group_box::{GroupBox, GroupBoxVariants};
    let badge = cx.theme().secondary;
    GroupBox::new().fill().children(
        steps
            .iter()
            .enumerate()
            .map(|(ix, key)| {
                h_flex()
                    .gap_3()
                    .child(
                        div()
                            .flex_shrink_0()
                            .size_6()
                            .rounded_full()
                            .bg(badge)
                            .flex()
                            .items_center()
                            .justify_center()
                            .text_xs()
                            .font_semibold()
                            .child((ix + 1).to_string()),
                    )
                    .child(div().flex_1().min_w_0().child(tr(key)))
            })
            .collect::<Vec<_>>(),
    )
}
/// Icon ứng dụng vẽ từ SVG gốc, không cần tệp ảnh riêng.
pub fn app_icon(size: f32) -> impl IntoElement {
    const SVG: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" width="256" height="256" viewBox="0 0 100 100"><rect width="100" height="100" rx="23" fill="#0B6BD8"/><g fill="none" stroke="#FFFFFF" stroke-width="10" stroke-linecap="round" stroke-linejoin="round"><path d="M26 32v26a19 19 0 0 0 38 0V32"/><path d="M64 43c11 0 17-7 16-18"/></g></svg>"##;
    img(std::sync::Arc::new(Image::from_bytes(
        ImageFormat::Svg,
        SVG.as_bytes().to_vec(),
    )))
    .size(px(size))
}

/// Danh sách xổ có nhóm và ô tìm kiếm.
/// グループ分けと検索欄付きのドロップダウン。
pub type Grouped = SelectState<SearchableVec<SelectGroup<SharedString>>>;
/// Danh sách xổ phẳng không nhóm.
/// グループなしの単純なドロップダウン。
pub type Plain = SelectState<Vec<SharedString>>;

/// Nội dung danh sách xổ có hai nhóm Cơ bản và Mở rộng.
pub fn grouped_items(
    keys: &[&str],
    basic: usize,
    extended: bool,
) -> SearchableVec<SelectGroup<SharedString>> {
    let group = |title: &str, keys: &[&str]| {
        SelectGroup::new(tr(title)).items(keys.iter().map(|k| tr(k)).collect::<Vec<_>>())
    };
    let mut groups = vec![group("basic", &keys[..basic])];
    if extended {
        groups.push(group("ext", &keys[basic..]));
    }
    SearchableVec::new(groups)
}
/// Đổi chỉ số mục trong danh sách nhóm sang vị trí hiển thị của nhóm đó.
/// グループ付き一覧の項目番号を、該当グループ内の表示位置へ変換する。
pub fn grouped_index(ix: usize, basic: usize) -> IndexPath {
    if ix < basic {
        IndexPath::new(ix)
    } else {
        IndexPath::new(ix - basic).section(1)
    }
}
/// Đổi chữ đang chọn thành chỉ số trong danh sách khóa.
pub fn position(keys: &[&str], value: &SharedString) -> Option<usize> {
    keys.iter().position(|k| tr(k) == *value)
}
/// Màu chấm trạng thái nguồn nhập.
pub fn status_dot(active: bool, cx: &App) -> Div {
    div().size_2().rounded_full().bg(if active {
        cx.theme().green
    } else {
        cx.theme().yellow
    })
}
/// Hiển thị phím tắt chuyển V/E hiện tại.
/// 現在の V/E 切り替えショートカットを表示する。
pub fn hotkey(cx: &App) -> Div {
    keys(&prefs::get(cx).hotkey)
}
