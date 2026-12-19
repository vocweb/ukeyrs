//! メニュー操作 ID を固定コマンドへ変換します。
//! Chuyển mã thao tác menu thành lệnh cố định.

use ukeyrs_config::TypingMethod;
use ukeyrs_platform::menu::MenuAction;

/// メニューから開く GPUI ウィンドウの種別です（C ABI と共有）。
/// Loại cửa sổ GPUI mở từ menu (dùng chung với C ABI).
pub const OPEN_NONE: u32 = 0;
/// 操作パネル。
/// Bảng điều khiển.
pub const OPEN_PANEL: u32 = 1;
/// 設定ウィンドウ。
/// Cửa sổ cài đặt.
pub const OPEN_SETTINGS: u32 = 2;
/// アプリ情報。
/// Thông tin ứng dụng.
pub const OPEN_ABOUT: u32 = 3;

/// メニュー操作が表す固定コマンドです。
/// Lệnh cố định mà thao tác menu đại diện.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuCommand {
    /// V/E モードを設定します。
    /// Đặt chế độ V/E.
    SetMode {
        /// ベトナム語モードへ設定するか。
        /// Có đặt sang chế độ tiếng Việt hay không.
        viet: bool,
    },
    /// 入力方式を設定します。
    /// Đặt kiểu gõ.
    SetMethod {
        /// 設定する入力方式。
        /// Kiểu gõ cần đặt.
        method: TypingMethod,
    },
    /// 出力文字集合を Unicode NFC に設定します。
    /// Đặt bảng mã đầu ra Unicode NFC.
    SetEncodingUnicodeNfc,
    /// 操作パネルを開きます。
    /// Mở bảng điều khiển.
    OpenPanel,
    /// 設定ウィンドウを開きます。
    /// Mở cửa sổ cài đặt.
    OpenSettings,
    /// アプリ情報を開きます。
    /// Mở thông tin ứng dụng.
    OpenAbout,
}

impl MenuCommand {
    /// 開く GPUI ターゲットコードを返します。
    /// Trả mã đích GPUI cần mở.
    #[must_use]
    pub const fn open_target(self) -> u32 {
        match self {
            Self::OpenPanel => OPEN_PANEL,
            Self::OpenSettings => OPEN_SETTINGS,
            Self::OpenAbout => OPEN_ABOUT,
            Self::SetMode { .. } | Self::SetMethod { .. } | Self::SetEncodingUnicodeNfc => {
                OPEN_NONE
            }
        }
    }
}

/// 操作 ID を固定コマンドへ変換します。未知やシステム項目は `None` です。
/// Chuyển mã thao tác thành lệnh cố định; mã lạ hoặc hệ thống trả `None`.
#[must_use]
pub fn command_for_action(action_id: u32) -> Option<MenuCommand> {
    if action_id == MenuAction::ModeVietnamese.id() {
        Some(MenuCommand::SetMode { viet: true })
    } else if action_id == MenuAction::ModeDirect.id() {
        Some(MenuCommand::SetMode { viet: false })
    } else if action_id == MenuAction::MethodTelex.id() {
        Some(MenuCommand::SetMethod {
            method: TypingMethod::Telex,
        })
    } else if action_id == MenuAction::MethodVni.id() {
        Some(MenuCommand::SetMethod {
            method: TypingMethod::Vni,
        })
    } else if action_id == MenuAction::EncodingUnicodeNfc.id() {
        Some(MenuCommand::SetEncodingUnicodeNfc)
    } else if action_id == MenuAction::OpenControlPanel.id() {
        Some(MenuCommand::OpenPanel)
    } else if action_id == MenuAction::OpenSettings.id() {
        Some(MenuCommand::OpenSettings)
    } else if action_id == MenuAction::OpenAbout.id() {
        Some(MenuCommand::OpenAbout)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_user_menu_actions_map_to_fixed_commands() {
        let cases = [
            (
                MenuAction::ModeVietnamese.id(),
                MenuCommand::SetMode { viet: true },
            ),
            (
                MenuAction::ModeDirect.id(),
                MenuCommand::SetMode { viet: false },
            ),
            (
                MenuAction::MethodTelex.id(),
                MenuCommand::SetMethod {
                    method: TypingMethod::Telex,
                },
            ),
            (
                MenuAction::MethodVni.id(),
                MenuCommand::SetMethod {
                    method: TypingMethod::Vni,
                },
            ),
            (
                MenuAction::EncodingUnicodeNfc.id(),
                MenuCommand::SetEncodingUnicodeNfc,
            ),
            (MenuAction::OpenControlPanel.id(), MenuCommand::OpenPanel),
            (MenuAction::OpenSettings.id(), MenuCommand::OpenSettings),
            (MenuAction::OpenAbout.id(), MenuCommand::OpenAbout),
        ];
        for (id, expected) in cases {
            assert_eq!(command_for_action(id), Some(expected));
        }
    }

    #[test]
    fn system_and_unknown_actions_are_rejected_and_targets_are_fixed() {
        assert_eq!(command_for_action(1001), None);
        assert_eq!(command_for_action(9999), None);
        assert_eq!(MenuCommand::OpenPanel.open_target(), OPEN_PANEL);
        assert_eq!(MenuCommand::OpenSettings.open_target(), OPEN_SETTINGS);
        assert_eq!(MenuCommand::OpenAbout.open_target(), OPEN_ABOUT);
        assert_eq!(MenuCommand::SetMode { viet: true }.open_target(), OPEN_NONE);
    }

    #[test]
    fn native_menu_icon_ids_remain_stable_for_mode_entries() {
        assert_eq!(MenuAction::ModeVietnamese.id(), 1);
        assert_eq!(MenuAction::ModeDirect.id(), 2);
    }
}
