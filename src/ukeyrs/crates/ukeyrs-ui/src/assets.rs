//! Tài nguyên nhúng và nguồn asset tổng hợp của UKeyRs.
//! UKeyRs の同梱アセットと合成アセットソース。

use std::borrow::Cow;
use std::collections::BTreeSet;

use gpui_kit::assets::IconName as LucideName;
use gpui_kit::component::Icon;
use gpui_kit::{AssetSource, Result, SharedString};

/// Font Inter đã ghim, dùng cho Windows/Linux và kiểm tra baseline.
/// 固定版 Inter。Windows/Linux とベースライン検証に使用する。
pub const INTER_FONT: &[u8] = include_bytes!("../assets/fonts/Inter-Variable.ttf");

/// SHA-256 của file font Inter đã ghim.
/// 固定 Inter フォントファイルの SHA-256。
pub const INTER_FONT_SHA256: &str =
    "29160a80ff49ddcab2c97711247e08b1fab27a484a329ce8b813d820dc559031";

/// Giấy phép SIL OFL của Inter đi kèm font.
/// Inter に同梱する SIL OFL ライセンス。
pub const INTER_LICENSE: &[u8] = include_bytes!("../assets/fonts/LICENSE-Inter.txt");

/// Một icon trong bộ thiết kế Foundations và đường dẫn asset tương ứng.
/// Foundations デザインの 1 アイコンと対応アセットパス。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DesignIcon {
    /// Tên Lucide/thiết kế (ví dụ `arrow-left-right`).
    /// Lucide／デザイン名（例 `arrow-left-right`）。
    pub name: &'static str,
    /// Variant trong catalog GPUI Kit nếu có; `trash-2` không có variant.
    /// GPUI Kit カタログのバリアント。`trash-2` は存在しない。
    pub variant: Option<LucideName>,
}

impl DesignIcon {
    /// Đường dẫn asset đầy đủ mà `AppAssets` phục vụ.
    /// `AppAssets` が提供する完全なアセットパス。
    pub fn path(self) -> String {
        icon_asset_path(self.name)
    }
}

/// 41 icon Lucide của Foundations, nét 1.8 px từ oracle.
/// Foundations の 41 Lucide アイコン。オラクル由来の線幅 1.8 px。
pub const DESIGN_ICONS: [DesignIcon; 41] = [
    design("arrow-left-right", Some(LucideName::ArrowLeftRight)),
    design("binary", Some(LucideName::Binary)),
    design("book-open", Some(LucideName::BookOpen)),
    design("check", Some(LucideName::Check)),
    design("chevron-left", Some(LucideName::ChevronLeft)),
    design("chevron-right", Some(LucideName::ChevronRight)),
    design("chevrons-up-down", Some(LucideName::ChevronsUpDown)),
    design("circle", Some(LucideName::Circle)),
    design("circle-check", Some(LucideName::CircleCheck)),
    design("clipboard", Some(LucideName::Clipboard)),
    design("code", Some(LucideName::Code)),
    design("command", Some(LucideName::Command)),
    design("copy", Some(LucideName::Copy)),
    design("cpu", Some(LucideName::Cpu)),
    design("download", Some(LucideName::Download)),
    design("external-link", Some(LucideName::ExternalLink)),
    design("eye-off", Some(LucideName::EyeOff)),
    design("file-text", Some(LucideName::FileText)),
    design("folder-open", Some(LucideName::FolderOpen)),
    design("info", Some(LucideName::Info)),
    design("keyboard", Some(LucideName::Keyboard)),
    design("languages", Some(LucideName::Languages)),
    design("lock", Some(LucideName::Lock)),
    design("minus", Some(LucideName::Minus)),
    design("mouse-pointer-click", Some(LucideName::MousePointerClick)),
    design("pencil", Some(LucideName::Pencil)),
    design("plus", Some(LucideName::Plus)),
    design("rotate-ccw", Some(LucideName::RotateCcw)),
    design("scale", Some(LucideName::Scale)),
    design("search", Some(LucideName::Search)),
    design("settings-2", Some(LucideName::Settings2)),
    design("shield-check", Some(LucideName::ShieldCheck)),
    design("spell-check", Some(LucideName::SpellCheck)),
    design("square-plus", Some(LucideName::SquarePlus)),
    design("terminal", Some(LucideName::Terminal)),
    design("trash-2", None),
    design("triangle-alert", Some(LucideName::TriangleAlert)),
    design("upload", Some(LucideName::Upload)),
    design("wifi-off", Some(LucideName::WifiOff)),
    design("x", Some(LucideName::X)),
    design("zap", Some(LucideName::Zap)),
];

const fn design(name: &'static str, variant: Option<LucideName>) -> DesignIcon {
    DesignIcon { name, variant }
}

/// Tìm icon thiết kế theo tên và trả về phần tử GPUI sẵn sàng render.
/// デザインアイコンを名前で検索し、描画可能な GPUI 要素を返す。
pub fn design_icon(name: &str) -> Option<Icon> {
    DESIGN_ICONS
        .iter()
        .find(|icon| icon.name == name)
        .map(|icon| Icon::default().path(icon.path()))
}

/// Trả về đường dẫn asset đầy đủ của icon thiết kế.
/// デザインアイコンの完全なアセットパスを返す。
pub fn icon_asset_path(name: &str) -> String {
    format!("icons/{name}.svg")
}

/// Nguồn asset tổng hợp: file ứng dụng, Lucide fallback, rồi bundle mặc định.
/// 複合アセットソース。アプリファイル、Lucide フォールバック、既定バンドル順。
#[derive(Clone, Copy, Debug, Default)]
pub struct AppAssets;

gpui_kit::assets::icon_assets!(
    LucideFallback,
    [
        ArrowLeftRight,
        Binary,
        BookOpen,
        Check,
        ChevronLeft,
        ChevronRight,
        ChevronsUpDown,
        Circle,
        CircleCheck,
        Clipboard,
        Code,
        Command,
        Copy,
        Cpu,
        Download,
        ExternalLink,
        EyeOff,
        FileText,
        FolderOpen,
        Info,
        Keyboard,
        Languages,
        Lock,
        Minus,
        MousePointerClick,
        Package,
        Pencil,
        Plus,
        Puzzle,
        RefreshCw,
        RotateCcw,
        Scale,
        Search,
        Settings2,
        ShieldCheck,
        SpellCheck,
        SquarePlus,
        Terminal,
        Trash,
        TriangleAlert,
        Upload,
        WifiOff,
        X,
        Zap,
    ]
);

macro_rules! app_files {
    ($($path:literal => $bytes:expr),* $(,)?) => {
        &[$(($path, $bytes as &'static [u8])),*]
    };
}

const APP_FILES: &[(&str, &[u8])] = app_files! {
    "icons/arrow-left-right.svg" => include_bytes!("../assets/icons/arrow-left-right.svg"),
    "icons/binary.svg" => include_bytes!("../assets/icons/binary.svg"),
    "icons/book-open.svg" => include_bytes!("../assets/icons/book-open.svg"),
    "icons/check.svg" => include_bytes!("../assets/icons/check.svg"),
    "icons/chevron-left.svg" => include_bytes!("../assets/icons/chevron-left.svg"),
    "icons/chevron-right.svg" => include_bytes!("../assets/icons/chevron-right.svg"),
    "icons/chevrons-up-down.svg" => include_bytes!("../assets/icons/chevrons-up-down.svg"),
    "icons/circle.svg" => include_bytes!("../assets/icons/circle.svg"),
    "icons/circle-check.svg" => include_bytes!("../assets/icons/circle-check.svg"),
    "icons/clipboard.svg" => include_bytes!("../assets/icons/clipboard.svg"),
    "icons/code.svg" => include_bytes!("../assets/icons/code.svg"),
    "icons/command.svg" => include_bytes!("../assets/icons/command.svg"),
    "icons/copy.svg" => include_bytes!("../assets/icons/copy.svg"),
    "icons/cpu.svg" => include_bytes!("../assets/icons/cpu.svg"),
    "icons/download.svg" => include_bytes!("../assets/icons/download.svg"),
    "icons/external-link.svg" => include_bytes!("../assets/icons/external-link.svg"),
    "icons/eye-off.svg" => include_bytes!("../assets/icons/eye-off.svg"),
    "icons/file-text.svg" => include_bytes!("../assets/icons/file-text.svg"),
    "icons/folder-open.svg" => include_bytes!("../assets/icons/folder-open.svg"),
    "icons/info.svg" => include_bytes!("../assets/icons/info.svg"),
    "icons/keyboard.svg" => include_bytes!("../assets/icons/keyboard.svg"),
    "icons/languages.svg" => include_bytes!("../assets/icons/languages.svg"),
    "icons/lock.svg" => include_bytes!("../assets/icons/lock.svg"),
    "icons/minus.svg" => include_bytes!("../assets/icons/minus.svg"),
    "icons/mouse-pointer-click.svg" => include_bytes!("../assets/icons/mouse-pointer-click.svg"),
    "icons/pencil.svg" => include_bytes!("../assets/icons/pencil.svg"),
    "icons/plus.svg" => include_bytes!("../assets/icons/plus.svg"),
    "icons/rotate-ccw.svg" => include_bytes!("../assets/icons/rotate-ccw.svg"),
    "icons/scale.svg" => include_bytes!("../assets/icons/scale.svg"),
    "icons/search.svg" => include_bytes!("../assets/icons/search.svg"),
    "icons/settings-2.svg" => include_bytes!("../assets/icons/settings-2.svg"),
    "icons/shield-check.svg" => include_bytes!("../assets/icons/shield-check.svg"),
    "icons/spell-check.svg" => include_bytes!("../assets/icons/spell-check.svg"),
    "icons/square-plus.svg" => include_bytes!("../assets/icons/square-plus.svg"),
    "icons/terminal.svg" => include_bytes!("../assets/icons/terminal.svg"),
    "icons/trash-2.svg" => include_bytes!("../assets/icons/trash-2.svg"),
    "icons/triangle-alert.svg" => include_bytes!("../assets/icons/triangle-alert.svg"),
    "icons/upload.svg" => include_bytes!("../assets/icons/upload.svg"),
    "icons/wifi-off.svg" => include_bytes!("../assets/icons/wifi-off.svg"),
    "icons/x.svg" => include_bytes!("../assets/icons/x.svg"),
    "icons/zap.svg" => include_bytes!("../assets/icons/zap.svg"),
    "brand/logo.svg" => include_bytes!("../assets/brand/logo.svg"),
    "brand/app-icon.svg" => include_bytes!("../assets/brand/app-icon.svg"),
    "brand/logo@2x.png" => include_bytes!("../assets/brand/logo@2x.png"),
    "brand/app-icon-16.png" => include_bytes!("../assets/brand/app-icon-16.png"),
    "brand/app-icon-32.png" => include_bytes!("../assets/brand/app-icon-32.png"),
    "brand/app-icon-64.png" => include_bytes!("../assets/brand/app-icon-64.png"),
    "brand/app-icon-128.png" => include_bytes!("../assets/brand/app-icon-128.png"),
    "brand/app-icon-256.png" => include_bytes!("../assets/brand/app-icon-256.png"),
    "brand/app-icon-512.png" => include_bytes!("../assets/brand/app-icon-512.png"),
    "brand/app-icon-1024.png" => include_bytes!("../assets/brand/app-icon-1024.png"),
    "fonts/Inter-Variable.ttf" => INTER_FONT,
    "fonts/LICENSE-Inter.txt" => INTER_LICENSE,
};

/// Số file ứng dụng được nhúng trực tiếp trong `AppAssets`.
/// `AppAssets` に直接埋め込むアプリファイル数。
pub const APP_ASSETS_COUNT: usize = APP_FILES.len();

/// Nguồn asset cho giao diện tham chiếu: icon GPUI Kit trước, rồi bundle mặc định.
#[derive(Clone, Copy, Debug, Default)]
pub struct ReferenceAssets;

impl AssetSource for ReferenceAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some(bytes) = LucideFallback.load(path)? {
            return Ok(Some(bytes));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths: BTreeSet<String> = LucideFallback
            .list(path)?
            .into_iter()
            .map(|item| item.to_string())
            .collect();
        if let Ok(defaults) = gpui_kit::assets::Assets.list(path) {
            paths.extend(defaults.into_iter().map(|item| item.to_string()));
        }
        Ok(paths.into_iter().map(SharedString::from).collect())
    }
}

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        if let Some((_, bytes)) = APP_FILES.iter().find(|(candidate, _)| *candidate == path) {
            return Ok(Some(Cow::Borrowed(bytes)));
        }
        if let Some(bytes) = LucideFallback.load(path)? {
            return Ok(Some(bytes));
        }
        gpui_kit::assets::Assets.load(path)
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let mut paths: BTreeSet<String> = APP_FILES
            .iter()
            .map(|(candidate, _)| *candidate)
            .filter(|candidate| candidate.starts_with(path))
            .map(str::to_owned)
            .collect();
        paths.extend(
            LucideFallback
                .list(path)?
                .into_iter()
                .map(|item| item.to_string()),
        );
        if let Ok(defaults) = gpui_kit::assets::Assets.list(path) {
            paths.extend(defaults.into_iter().map(|item| item.to_string()));
        }
        Ok(paths.into_iter().map(SharedString::from).collect())
    }
}
