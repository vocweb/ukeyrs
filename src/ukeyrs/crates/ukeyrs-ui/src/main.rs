//! Điểm vào của ứng dụng desktop UKeyRs (GPUI Kit).
//! UKeyRs デスクトップアプリ（GPUI Kit）のエントリポイント。

#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(windows)]
mod tray;

extern crate gpui_kit as gpui;

use gpui_kit::App;
use ukeyrs_config::{ConfigPaths, SingleInstance};

use ukeyrs_ui::app::{self, AppState, AppStateInit};
use ukeyrs_ui::assets::AppAssets;
use ukeyrs_ui::{i18n, platform, theme, windows};

fn main() {
    let paths = match ConfigPaths::resolve() {
        Ok(paths) => paths,
        Err(_) => {
            eprintln!("ukeyrs: cannot resolve the user configuration directory");
            std::process::exit(1);
        }
    };
    let startup_target = windows::StartupTarget::parse_args(std::env::args().skip(1));
    let mut instance_guard = match SingleInstance::try_acquire(&paths) {
        Ok(Some(guard)) => Some(guard),
        Ok(None) => {
            if let Some(target) = startup_target {
                let _ = SingleInstance::signal_existing_target(&paths, target.as_str());
            } else {
                let _ = SingleInstance::signal_existing(&paths);
            }
            return;
        }
        Err(_) => {
            eprintln!("ukeyrs: cannot initialize the single-instance lock");
            std::process::exit(1);
        }
    };

    gpui_kit::application()
        .with_assets(AppAssets)
        .run(move |cx: &mut App| {
            i18n::init(cx);
            gpui_kit::init(cx);
            let platform = platform::system_host(&paths);
            let init = AppStateInit {
                paths: paths.clone(),
                platform,
                ipc_timeout: app::DEFAULT_IPC_TIMEOUT,
                instance_guard: instance_guard.take(),
            };
            if let Err(error) = AppState::install(cx, init) {
                eprintln!("ukeyrs: {error}");
                cx.quit();
                return;
            }
            theme::install(cx);
            windows::watch_instance_activation(cx);
            #[cfg(feature = "driver")]
            if ukeyrs_ui::capture::apply_driver_fixture(cx) {
                return;
            }
            #[cfg(windows)]
            tray::install(cx);
            if let Some(target) = startup_target {
                windows::open_startup_target(cx, target);
            } else {
                app::open_initial_window(cx);
            }
        });
}
