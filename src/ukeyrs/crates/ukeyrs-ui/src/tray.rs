use std::ffi::c_void;
use std::sync::{Arc, OnceLock};

use gpui_kit::{App, QuitMode};
use ukeyrs_config::{Charset, ConfigWatch, InputMode, RevisionGate, TypingMethod};
use ukeyrs_platform::menu::{
    MenuAction, MenuCheckState, MenuEntry, MenuEntryAction, MenuNode, MenuPlatform, MenuSpec,
};
use ukeyrs_ui::app::{self, AppState, state};
use ukeyrs_ui::windows::StartupTarget;

type Handle = *mut c_void;
const QUIT: u32 = 0xffff;
const SEPARATOR: u32 = 0x800;
const DISABLED: u32 = 1;
const CHECKED: u32 = 8;
const POPUP: u32 = 16;

unsafe extern "C" {
    fn tray_open(handler: extern "C" fn(bool), vietnamese: bool) -> bool;
    fn tray_publish(bits: u32) -> bool;
    fn tray_mode(vietnamese: bool) -> bool;
    fn tray_show(menu: Handle) -> u32;
    fn tray_close();
}
#[link(name = "user32")]
unsafe extern "system" {
    fn CreatePopupMenu() -> Handle;
    fn AppendMenuW(menu: Handle, flags: u32, id: usize, label: *const u16) -> i32;
    fn DestroyMenu(menu: Handle) -> i32;
}

struct Popup(Handle);
impl Drop for Popup {
    fn drop(&mut self) {
        unsafe { DestroyMenu(self.0) };
    }
}
impl Popup {
    fn new() -> Option<Self> {
        let menu = unsafe { CreatePopupMenu() };
        (!menu.is_null()).then_some(Self(menu))
    }
    fn append(&self, flags: u32, id: usize, label: &str) -> Option<()> {
        let text: Vec<_> = label.encode_utf16().chain([0]).collect();
        (unsafe { AppendMenuW(self.0, flags, id, text.as_ptr()) } != 0).then_some(())
    }
    fn entry(&self, spec: &MenuSpec, item: &MenuEntry) -> Option<()> {
        let mut label = spec.resolve_label(item.label_key);
        if let Some(shortcut) = &item.shortcut {
            label.push('\t');
            label.push_str(&shortcut.tokens.join("+"));
        }
        let mut flags = if item.enabled { 0 } else { DISABLED };
        if item.check == MenuCheckState::Checked {
            flags |= CHECKED;
        }
        if item.submenu.is_empty() {
            return self.append(flags, item.action.id() as usize, &label);
        }
        let child = Self::new()?;
        for entry in &item.submenu {
            child.entry(spec, entry)?;
        }
        self.append(flags | POPUP, child.0 as usize, &label)?;
        // 親メニューがサブメニューも破棄する。
        // Menu cha sở hữu và giải phóng cả menu con sau khi gắn thành công.
        std::mem::forget(child);
        Some(())
    }
    fn build(spec: &MenuSpec) -> Option<Self> {
        let popup = Self::new()?;
        for node in &spec.nodes {
            match node {
                MenuNode::SectionHeader { label_key, .. } => {
                    popup.append(DISABLED, 0, &spec.resolve_label(label_key))?
                }
                MenuNode::Item(item) => popup.entry(spec, item)?,
                MenuNode::Separator => popup.append(SEPARATOR, 0, "")?,
            }
        }
        popup.append(SEPARATOR, 0, "")?;
        popup.append(0, QUIT as usize, &ukeyrs_ui::tr("lt_exit"))?;
        Some(popup)
    }
}

enum Event {
    Open,
    Menu,
    Reload,
}
static EVENTS: OnceLock<async_channel::Sender<Event>> = OnceLock::new();

fn publish(cx: &App) -> Option<u64> {
    let config = &state(cx).config;
    let bits = ukeyrs_config::windows_input::encode(config)?;
    unsafe { tray_publish(bits) }.then_some(config.revision)
}

extern "C" fn clicked(right: bool) {
    if let Some(events) = EVENTS.get() {
        let _ = events.try_send(if right { Event::Menu } else { Event::Open });
    }
}
fn dispatch(cx: &mut App, action: MenuAction) {
    use MenuAction::*;
    match action {
        OpenControlPanel => ukeyrs_ui::bridge::open_startup_target(cx, StartupTarget::Main),
        OpenSettings => ukeyrs_ui::bridge::open_startup_target(cx, StartupTarget::Settings),
        OpenAbout => ukeyrs_ui::bridge::open_startup_target(cx, StartupTarget::About),
        _ => {
            let result = app::update_config(cx, |config| match action {
                ModeVietnamese => config.mode = InputMode::Vietnamese,
                ModeDirect => config.mode = InputMode::Direct,
                MethodTelex => config.typing_method = TypingMethod::Telex,
                MethodVni => config.typing_method = TypingMethod::Vni,
                EncodingUnicodeNfc => config.charset = Charset::UnicodeNfc,
                _ => unreachable!(),
            });
            if result.is_err() {
                app::reload_config_from_store(cx);
            }
            ukeyrs_ui::bridge::sync_from_app(cx);
        }
    }
}

pub(super) fn install(cx: &mut App) {
    let (tx, rx) = async_channel::unbounded();
    let mut vietnamese = state(cx).config.mode.is_vietnamese();
    if EVENTS.set(tx.clone()).is_err() || !unsafe { tray_open(clicked, vietnamese) } {
        return;
    }
    let mut published = publish(cx);
    cx.set_quit_mode(QuitMode::Explicit);
    cx.on_app_quit(|_| {
        unsafe { tray_close() };
        async {}
    })
    .detach();
    cx.observe_global::<AppState>(move |cx| {
        if published != Some(state(cx).config.revision) {
            published = publish(cx);
        }
        let mode = state(cx).config.mode.is_vietnamese();
        if mode != vietnamese && unsafe { tray_mode(mode) } {
            vietnamese = mode;
        }
    })
    .detach();
    let watch = ConfigWatch::start(
        state(cx).store.clone(),
        Arc::new(RevisionGate::new(state(cx).config.revision)),
        move |_| {
            let _ = tx.try_send(Event::Reload);
        },
    );
    cx.spawn(async move |cx| {
        let _watch = watch;
        while let Ok(event) = rx.recv().await {
            match event {
                Event::Reload => cx.update(|cx| {
                    app::reload_config_from_store(cx);
                    ukeyrs_ui::bridge::sync_from_app(cx);
                }),
                Event::Open => cx.update(|cx| dispatch(cx, MenuAction::OpenControlPanel)),
                Event::Menu => {
                    let spec = cx.update(|cx| {
                        MenuSpec::from_config(&state(cx).config, MenuPlatform::Windows)
                    });
                    let Some(menu) = Popup::build(&spec) else {
                        continue;
                    };
                    // モーダルなメニューの間、GPUI の可変参照を保持しない。
                    // Không giữ tham chiếu ghi GPUI khi vòng lặp thông điệp của menu đang chạy.
                    let id = unsafe { tray_show(menu.0) };
                    if id == QUIT {
                        cx.update(|cx| cx.quit());
                        break;
                    }
                    if let Some(item) = spec.find_entry(id)
                        && item.enabled
                        && let MenuEntryAction::Action(action) = item.action
                    {
                        cx.update(|cx| dispatch(cx, action));
                    }
                }
            }
        }
    })
    .detach();
}
