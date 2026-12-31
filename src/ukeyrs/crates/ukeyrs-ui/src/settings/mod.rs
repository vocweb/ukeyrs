//! Cửa sổ Cài đặt: mỗi trang là SettingPage, mỗi khối là SettingGroup, mỗi dòng là SettingItem.
mod framework;
pub mod macros;
mod recorder;

use crate::{
    OS, dialogs, fixtures,
    parts::*,
    prefs::{self, CHARSETS, CHARSETS_BASIC, METHODS, METHODS_BASIC, Prefs, System},
    router::{self, Goto, Kind},
    shortcuts::{self, AddMacro, DuplicateMacro, EditMacro, FindSetting, RemoveMacro},
    toasts, tr,
};
use gpui_kit::{
    assets::IconName,
    component::{
        Disableable, StyledExt as _,
        group_box::GroupBoxVariant,
        h_flex,
        radio::{Radio, RadioGroup},
        setting::{
            SelectIndex, SettingField, SettingGroup, SettingItem, SettingPage, SettingSection,
            Settings, SettingsState,
        },
        v_flex,
    },
    *,
};
pub use macros::{MacroStore, open_duplicate_error, open_filled};
use recorder::Recorder;

/// Đổi ngôn ngữ giao diện cho mọi cửa sổ, menu và thông báo.
pub fn set_language(lang: &str, cx: &mut App) {
    let result = crate::bridge::save_language(cx, lang);
    // Danh sách xổ giữ chữ cũ, nên phải báo Prefs đổi để các cửa sổ nạp lại nhãn.
    cx.update_global::<Prefs, _>(|_, _| {});
    cx.refresh_windows();
    crate::router::refresh_window_titles(cx);
    if result.is_err() {
        crate::bridge::report_save_failed(cx);
    }
}

/// Bản cấu hình trước lần khôi phục gần nhất, để toast Hoàn tác trả lại.
#[derive(Default)]
struct Restore(Option<Prefs>);
impl Global for Restore {}

/// Nút khôi phục của kit gọi hàm này cho từng dòng. Chỉ hiện một toast cho cả lượt.
fn reset(
    page: &'static str,
    change: impl FnOnce(&mut Prefs, Prefs),
    window: &mut Window,
    cx: &mut App,
) {
    if cx.try_global::<Restore>().is_none_or(|r| r.0.is_none()) {
        cx.set_global(Restore(Some(prefs::get(cx).clone())));
        window.defer(cx, move |window, cx| {
            let Some(before) = cx.global_mut::<Restore>().0.take() else {
                return;
            };
            toasts::restored(
                page,
                move |_, cx| {
                    let before = before.clone();
                    prefs::update(cx, |p| *p = before);
                },
                window,
                cx,
            );
        });
    }
    prefs::update(cx, |p| change(p, Prefs::default()));
}

type Flag = fn(&mut Prefs) -> &mut bool;
fn read(flag: Flag, prefs: &Prefs) -> bool {
    *flag(&mut prefs.clone())
}
/// Dòng có công tắc.
fn switch_item(page: &'static str, key: &str, desc: Option<&str>, flag: Flag) -> SettingItem {
    let field = SettingField::switch(
        move |cx| read(flag, prefs::get(cx)),
        move |on, cx| prefs::update(cx, |p| *flag(p) = on),
    )
    .on_reset(
        move |cx| read(flag, prefs::get(cx)) != read(flag, &Prefs::default()),
        move |window, cx| reset(page, |p, mut d| *flag(p) = *flag(&mut d), window, cx),
    );
    describe(SettingItem::new(tr(key), field), desc)
}
/// Dòng có phần tử tự dựng ở bên phải.
fn custom_item<E: IntoElement + 'static>(
    key: &str,
    desc: Option<&str>,
    build: impl Fn(&mut Window, &mut App) -> E + 'static,
) -> SettingItem {
    let field = SettingField::render(move |_, window, cx| build(window, cx).into_any_element());
    describe(SettingItem::new(tr(key), field), desc)
}
fn describe(item: SettingItem, desc: Option<&str>) -> SettingItem {
    match desc {
        Some(desc) => item.description(tr(desc)),
        None => item,
    }
}
/// Dòng thông tin có icon ở đầu. SettingItem::new không có chỗ cho icon nên dùng SettingItem::render.
fn info_item(
    icon: IconName,
    tone: Tone,
    title: &'static str,
    desc: &'static str,
    keys_at_end: Option<fn() -> Vec<SharedString>>,
) -> SettingItem {
    SettingItem::render(move |_, _, cx| {
        h_flex()
            .w_full()
            .gap_3()
            .items_start()
            .child(icon_tile(icon, tone, cx))
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .child(tr(title))
                    .child(muted(tr(desc), cx)),
            )
            .children(keys_at_end.map(|list| h_flex().h_full().items_center().child(keys(&list()))))
            .into_any_element()
    })
    .keywords([tr(title), tr(desc)])
}
/// Một lựa chọn: khóa, mô tả nếu có, thuộc nhóm Mở rộng hay không.
type Choice = (&'static str, Option<&'static str>, bool);
fn radio_item(
    page: &'static str,
    name: &'static str,
    rows: Vec<Choice>,
    value: fn(&mut Prefs) -> &mut usize,
) -> SettingItem {
    let words = rows
        .iter()
        .map(|row| tr(row.0))
        .chain([tr(name)])
        .collect::<Vec<_>>();
    SettingItem::render(move |_, _, cx| {
        RadioGroup::vertical(name)
            .gap_3()
            .selected_index(Some(*value(&mut prefs::get(cx).clone())))
            .children(rows.iter().map(|(key, desc, extended)| {
                let line = h_flex()
                    .gap_2()
                    .child(tr(key))
                    .children(extended.then(ext_tag));
                Radio::new(*key)
                    .accessibility_label(tr(key))
                    .child(line)
                    .children(desc.map(|desc| muted(tr(desc), cx)))
            }))
            .on_change(move |ix, _, cx| {
                let ix = *ix;
                prefs::update(cx, |p| *value(p) = ix);
            })
            .into_any_element()
    })
    .keywords(words)
    // Dòng tự dựng phải khai báo on_reset, nếu không nút khôi phục của trang sẽ bỏ sót nó.
    .on_reset(
        move |cx| *value(&mut prefs::get(cx).clone()) != 0,
        move |window, cx| reset(page, |p, mut d| *value(p) = *value(&mut d), window, cx),
    )
}
/// Tiêu đề của SettingGroup chỉ nhận chữ, nên nhãn Mở rộng nằm trong chuỗi.
fn ext_title(key: &str) -> SharedString {
    format!("{} · {}", tr(key), tr("ext")).into()
}
fn link(
    id: &'static str,
    key: &str,
    icon: IconName,
    code: &'static str,
) -> gpui_kit::component::button::Button {
    small_button(id, key)
        .icon(icon)
        .on_click(move |_, _, cx| crate::bridge::dispatch(code, cx))
}

const PAGES: [&str; 8] = [
    "general",
    "typing",
    "shortcuts",
    "charset",
    "macro",
    "framework",
    "privacy",
    "about",
];

/// Các trang đang hiện, đúng thứ tự thanh bên.
fn pages(cx: &App) -> Vec<&'static str> {
    let extended = prefs::extended(cx);
    PAGES
        .into_iter()
        .filter(|p| {
            (*p != "framework" || OS == "linux") && (extended || !["charset", "macro"].contains(p))
        })
        .collect()
}
/// Chỉ số trang trong tên như `settings-typing`.
fn page_of(screen: &str, cx: &App) -> Option<usize> {
    let name = screen.strip_prefix("settings-")?;
    pages(cx).iter().position(|p| name.starts_with(p))
}

/// Cửa sổ Cài đặt gồm thanh bên, các trang cài đặt và danh sách gõ tắt.
/// サイドバー・設定ページ・省略入力一覧を含む設定ウィンドウ。
pub struct SettingsWindow {
    focus: FocusHandle,
    state: Entity<SettingsState>,
    recorder: Entity<Recorder>,
    macros: Entity<MacroStore>,
}
impl SettingsWindow {
    /// Tạo cửa sổ Cài đặt mở ở trang tương ứng tên màn hình.
    /// 画面名に対応するページで設定ウィンドウを生成する。
    pub fn new(screen: &str, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let state = cx.new(|cx| SettingsState::new(window, cx));
        let page = page_of(screen, cx).unwrap_or(0);
        state.update(cx, |s, cx| {
            s.set_selected_index(
                SelectIndex {
                    page_ix: page,
                    group_ix: None,
                },
                cx,
            );
            match screen {
                "settings-search" => s.set_query(crate::trv("q_search", &[]), window, cx),
                "settings-search-empty" => s.set_query("vni windows font", window, cx),
                _ => {}
            }
        });
        let recorder = cx.new(|cx| Recorder::new(screen, cx));
        let macros = MacroStore::global(cx);
        if screen == "settings-macro-empty" {
            macros.update(cx, |m, cx| m.clear(cx));
        }
        cx.observe_global::<Goto>(|this, cx| {
            if let Some(page_ix) = page_of(&cx.global::<Goto>().0, cx) {
                this.state.update(cx, |s, cx| {
                    s.set_selected_index(
                        SelectIndex {
                            page_ix,
                            group_ix: None,
                        },
                        cx,
                    )
                });
            }
        })
        .detach();
        cx.observe(&recorder, |_, _, cx| cx.notify()).detach();
        cx.observe(&macros, |_, _, cx| cx.notify()).detach();
        cx.observe_global::<Prefs>(|_, cx| cx.notify()).detach();
        cx.observe_global::<System>(|_, cx| cx.notify()).detach();
        macros::attach(&macros, window, cx);
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Self {
            focus,
            state,
            recorder,
            macros,
        }
    }

    fn general(&self, cx: &App) -> SettingPage {
        let language = SettingField::dropdown(
            vec![
                ("vi".into(), "Tiếng Việt".into()),
                ("en".into(), "English".into()),
            ],
            |_| SharedString::from(rust_i18n::locale().to_string()),
            |lang: SharedString, cx| set_language(&lang, cx),
        );
        let source = custom_item("g_source", Some("g_source_d"), |_, cx| {
            if cx.global::<System>().source_active {
                h_flex().child(success_tag(tr("active")))
            } else {
                h_flex().gap_2().child(warning_tag(tr("inactive"))).child(
                    small_button("source-guide", "mp_guide")
                        .on_click(|_, _, cx| router::open_at(Kind::Onboarding, "onboarding2", cx)),
                )
            }
        });
        let mode = SettingItem::new(
            tr("g_mode"),
            SettingField::render(|_, _, cx| {
                let active = cx.global::<System>().source_active;
                let selected = if prefs::get(cx).vietnamese { 0 } else { 1 };
                choice_bar(
                    "mode",
                    [tr("mode_v"), tr("mode_e")],
                    selected,
                    false,
                    active,
                    |ix, _, cx| {
                        let vietnamese = *ix == 0;
                        prefs::update(cx, |p| p.vietnamese = vietnamese);
                    },
                )
                .into_any_element()
            }),
        )
        .description(tr(if cx.global::<System>().source_active {
            "g_mode_d"
        } else {
            "g_mode_off"
        }));
        SettingPage::new(tr("p_general"))
            .icon(IconName::Settings2)
            .resettable(false)
            .group(
                SettingGroup::new()
                    .title(tr("g_appearance"))
                    .item(
                        SettingItem::new(tr("g_ui_lang"), language).description(tr("g_ui_lang_d")),
                    )
                    .item(custom_item("g_theme", Some("g_theme_d"), |_, _| {
                        neutral_tag(tr("g_theme_v"))
                    })),
            )
            .group(
                SettingGroup::new()
                    .title(tr("g_status"))
                    .item(source)
                    .item(mode)
                    .item(switch_item("p_general", "g_hud", Some("g_hud_d"), |p| {
                        &mut p.hud
                    }))
                    .item(custom_item("g_notif", Some("g_notif_d"), |_, _| {
                        link(
                            "notifications",
                            "g_notif_btn",
                            IconName::ExternalLink,
                            "SET-GEN-07",
                        )
                    })),
            )
            .group(
                SettingGroup::new()
                    .title(tr("g_macos"))
                    .item(custom_item(
                        "g_switch_src",
                        Some("g_switch_src_d"),
                        |_, _| {
                            link(
                                "keyboard",
                                "g_open_kb",
                                IconName::ExternalLink,
                                "SYS-KEYBOARD",
                            )
                        },
                    ))
                    .item(custom_item("g_guide", Some("g_guide_d"), |_, _| {
                        small_button("guide", "g_guide_btn")
                            .on_click(|_, _, cx| router::open(Kind::Onboarding, cx))
                    })),
            )
    }

    fn typing(&self, cx: &App) -> SettingPage {
        const PAGE: &str = "p_typing";
        let extended = prefs::extended(cx);
        let methods = METHODS
            .iter()
            .enumerate()
            .map(|(ix, key)| {
                (
                    *key,
                    [Some("t_telex_d"), Some("t_vni_d")]
                        .get(ix)
                        .copied()
                        .flatten(),
                    ix >= METHODS_BASIC,
                )
            })
            .take(if extended {
                METHODS.len()
            } else {
                METHODS_BASIC
            })
            .collect();
        let tone = SettingItem::new(
            tr("t_tone_pos"),
            SettingField::render(|_, _, cx| {
                // Thứ tự hiển thị là cũ trước, mới sau. Giá trị lưu thì 0 là mới.
                let selected = if prefs::get(cx).tone == 0 { 1 } else { 0 };
                choice_bar(
                    "tone",
                    [tr("t_tone_old"), tr("t_tone_new")],
                    selected,
                    false,
                    true,
                    |ix, _, cx| {
                        let tone = if *ix == 0 { 1 } else { 0 };
                        prefs::update(cx, |p| p.tone = tone);
                    },
                )
                .into_any_element()
            })
            .on_reset(
                |cx| prefs::get(cx).tone != 0,
                |window, cx| reset(PAGE, |p, d| p.tone = d.tone, window, cx),
            ),
        );
        let mut method = SettingGroup::new()
            .title(tr("t_method"))
            .footer(|_, _| tr("t_method_d"))
            .item(radio_item(PAGE, "t_method", methods, |p| &mut p.method));
        if extended {
            method = method.item(custom_item("cm_title", Some("t_custom_d"), |_, _| {
                small_button("edit-method", "t_custom_edit")
                    .on_click(|_, _, cx| router::open(Kind::CustomMethod, cx))
            }));
        }
        let marks = SettingGroup::new()
            .title(tr("t_marks"))
            .item(tone)
            .item(switch_item(PAGE, "t_flex", Some("t_flex_d"), |p| {
                &mut p.flex
            }))
            .item(switch_item(PAGE, "t_repeat", Some("t_repeat_d"), |p| {
                &mut p.repeat
            }));
        let page = SettingPage::new(tr(PAGE))
            .icon(IconName::Keyboard)
            .group(method)
            .group(marks);
        if !extended {
            return page;
        }
        page.group(
            SettingGroup::new()
                .title(ext_title("t_spell"))
                .item(switch_item(
                    PAGE,
                    "t_spell_check",
                    Some("t_spell_check_d"),
                    |p| &mut p.spell,
                ))
                .item(switch_item(PAGE, "t_restore", Some("t_restore_d"), |p| {
                    &mut p.restore
                })),
        )
    }

    fn shortcuts(&self) -> SettingPage {
        const PAGE: &str = "p_shortcuts";
        let recorder = self.recorder.clone();
        let combo = SettingItem::new(
            tr("s_combo"),
            SettingField::render(move |_, _, cx| {
                let on = prefs::get(cx).hotkey_on;
                h_flex()
                    .gap_2()
                    .child(hotkey(cx).opacity(if on { 1. } else { 0.45 }))
                    .child(recorder::popover(&recorder, on, cx))
                    .into_any_element()
            })
            .on_reset(
                |cx| prefs::get(cx).hotkey != Prefs::default().hotkey,
                |window, cx| reset(PAGE, |p, d| p.hotkey = d.hotkey, window, cx),
            ),
        )
        .description(tr("s_combo_d"));
        let note = SettingItem::render(|_, _, cx| {
            let (title, body) = if prefs::get(cx).hotkey_on {
                ("s_conflict_t", "s_conflict_b")
            } else {
                ("s_off_t", "s_off_b")
            };
            notice("hotkey-note", false, Some(tr(title)), tr(body), cx).into_any_element()
        })
        .keywords([tr("s_conflict_t"), tr("s_off_t")]);
        SettingPage::new(tr(PAGE))
            .icon(IconName::Command)
            .group(
                SettingGroup::new()
                    .title(tr("s_ve"))
                    .item(switch_item(PAGE, "s_enable", None, |p| &mut p.hotkey_on))
                    .item(combo)
                    .item(note),
            )
            .group(
                SettingGroup::new()
                    .title(tr("s_macos"))
                    .footer(|_, _| tr("s_macos_f"))
                    .item(custom_item("s_prev", None, |_, _| keys(&source_keys())))
                    .item(custom_item("s_next", None, |_, _| keys(&next_keys())))
                    .item(custom_item("s_open_sc", None, |_, _| {
                        link(
                            "keyboard",
                            "g_open_kb",
                            IconName::ExternalLink,
                            "SYS-KEYBOARD",
                        )
                    })),
            )
            .group(SettingGroup::new().title(tr("s_term")).item(info_item(
                IconName::Terminal,
                Tone::Neutral,
                "s_term_t",
                "s_term_d",
                None,
            )))
    }

    fn encoding(&self) -> SettingPage {
        const PAGE: &str = "p_charset";
        let rows = CHARSETS
            .iter()
            .enumerate()
            .map(|(ix, key)| {
                let desc = match *key {
                    "unicode_nfc" => Some("c_nfc_d"),
                    "c_vniwin" => Some("c_vniwin_d"),
                    _ => None,
                };
                (*key, desc, ix >= CHARSETS_BASIC)
            })
            .collect();
        SettingPage::new(tr(PAGE))
            .icon(IconName::Binary)
            .group(
                SettingGroup::new()
                    .title(tr("c_out"))
                    .footer(|_, _| tr("c_legacy_f"))
                    .item(radio_item(PAGE, "c_out", rows, |p| &mut p.charset)),
            )
            .group(SettingGroup::new().title(tr("c_tools")).item(custom_item(
                "c_conv",
                Some("c_conv_d"),
                |_, _| {
                    small_button("converter", "open")
                        .on_click(|_, _, cx| router::open(Kind::Converter, cx))
                },
            )))
    }

    fn privacy(&self) -> SettingPage {
        let promise = |icon, title, desc| info_item(icon, Tone::Success, title, desc, None);
        SettingPage::new(tr("p_privacy"))
            .icon(IconName::ShieldCheck)
            .resettable(false)
            .group(SettingGroup::new().title(tr("pv_promise")).items([
                promise(IconName::WifiOff, "pv_offline", "pv_offline_d"),
                promise(IconName::EyeOff, "pv_nolog", "pv_nolog_d"),
                promise(IconName::Clipboard, "pv_noclip", "pv_noclip_d"),
                promise(IconName::Lock, "pv_noperm", "pv_noperm_d"),
            ]))
            .group(SettingGroup::new().title(tr("pv_sensitive")).items([
                info_item(IconName::Lock, Tone::Neutral, "pv_pw", "pv_pw_d", None),
                info_item(
                    IconName::ShieldCheck,
                    Tone::Neutral,
                    "pv_secure",
                    "pv_secure_d",
                    None,
                ),
                info_item(
                    IconName::TriangleAlert,
                    Tone::Warning,
                    "pv_term_t",
                    "pv_term_b",
                    Some(source_keys),
                ),
            ]))
            .group(SettingGroup::new().title(tr("pv_stored")).item(custom_item(
                "pv_cfg",
                Some("pv_cfg_d"),
                |_, _| {
                    link(
                        "reveal",
                        "pv_reveal",
                        IconName::FolderOpen,
                        "SYS-REVEAL-CONFIG",
                    )
                },
            )))
    }

    fn about(&self) -> SettingPage {
        let hero = SettingItem::render(|_, _, cx| {
            v_flex()
                .w_full()
                .items_center()
                .gap_1()
                .child(app_icon(64.))
                .child(div().mt_2().text_xl().font_bold().child(tr("app")))
                .child(muted(tr("a_tag"), cx))
                .into_any_element()
        });
        SettingPage::new(tr("p_about"))
            .icon(IconName::Info)
            .resettable(false)
            .group(
                SettingGroup::new()
                    .variant(GroupBoxVariant::Normal)
                    .item(hero),
            )
            .group(
                SettingGroup::new()
                    .footer(|_, _| tr("a_credit"))
                    .item(custom_item("a_version", None, |_, cx| {
                        muted(
                            fixtures::text("[PHIÊN BẢN] ([BUILD])", || {
                                crate::bridge::app_metadata(cx)
                                    .map_or_else(SharedString::default, |meta| {
                                        format!("{} ({})", meta.version, meta.build).into()
                                    })
                            }),
                            cx,
                        )
                    }))
                    .item(custom_item("a_arch", None, |_, cx| {
                        muted(
                            fixtures::text(&tr("a_arch_v"), || {
                                crate::bridge::app_metadata(cx)
                                    .map_or_else(SharedString::default, |meta| meta.arch.into())
                            }),
                            cx,
                        )
                    }))
                    .item(custom_item("a_license", None, |_, cx| {
                        muted(
                            fixtures::text("[GIẤY PHÉP]", || {
                                crate::bridge::app_metadata(cx)
                                    .map_or_else(SharedString::default, |meta| meta.license.into())
                            }),
                            cx,
                        )
                    }))
                    .item(custom_item("a_notices", None, |_, _| {
                        small_button("licenses", "a_view")
                            .icon(IconName::Scale)
                            .on_click(|_, _, cx| router::open(Kind::Licenses, cx))
                    }))
                    .item(custom_item("a_source", None, |_, _| {
                        link("source", "a_view", IconName::Code, "SET-ABT-05")
                    })),
            )
            .group(SettingGroup::new().item(custom_item(
                "a_uninstall",
                Some("a_uninstall_d"),
                |_, _| {
                    small_button("uninstall", "a_view")
                        .on_click(|_, _, cx| router::open(Kind::Uninstall, cx))
                },
            )))
    }
}
impl Render for SettingsWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut system = SettingSection::new(tr("sec_sys"));
        if OS == "linux" {
            system = system.page(framework::page());
        }
        let extended = prefs::extended(cx);
        let mut input =
            SettingSection::new(tr("sec_input")).pages([self.typing(cx), self.shortcuts()]);
        if extended {
            input = input.page(self.encoding());
        }
        let mut settings = Settings::new("settings")
            .state(&self.state)
            .with_group_variant(GroupBoxVariant::Fill)
            .sidebar_width(px(220.))
            .page(self.general(cx))
            .section(input);
        if extended {
            settings = settings
                .section(SettingSection::new(tr("sec_ext")).page(macros::page(&self.macros)));
        }
        let settings = settings.section(system.pages([self.privacy(), self.about()]));
        // Phím của danh sách gõ tắt chỉ có tác dụng khi đang ở trang Gõ tắt và danh sách đang bật.
        let mut context = KeyContext::default();
        context.add(shortcuts::SETTINGS);
        let page = self.state.read(cx).selected_index().page_ix;
        if pages(cx).get(page) == Some(&"macro") && prefs::get(cx).macros_on {
            context.set("page", "macro");
        }
        let store = &self.macros;
        frame("settings_title", settings, cx)
            .key_context(context)
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &FindSetting, window, cx| {
                // SettingsState công bố focus handle của ô tìm qua trait Focusable.
                // SettingsState は Focusable 経由で検索欄のフォーカスハンドルを公開する。
                let search = this.state.read(cx).focus_handle(cx);
                search.focus(window, cx);
            }))
            .on_action(|_: &AddMacro, window, cx| macros::open_form(None, window, cx))
            .on_action(macros::on_selected(
                store,
                |_: &EditMacro| {},
                |ix, w, cx| macros::open_form(Some(ix), w, cx),
            ))
            .on_action(macros::on_selected(
                store,
                |_: &DuplicateMacro| {},
                macros::duplicate,
            ))
            .on_action(macros::on_selected(
                store,
                |_: &RemoveMacro| {},
                macros::confirm_delete,
            ))
    }
}

/// Xung đột phím tắt, gọi từ recorder.
fn conflict(recorder: Entity<Recorder>, window: &mut Window, cx: &mut App) {
    dialogs::conflict(
        move |window, cx| recorder.update(cx, |r, cx| r.open(window, cx)),
        window,
        cx,
    );
}
/// Nút bị khóa khi điều kiện chưa đủ.
fn locked(
    button: gpui_kit::component::button::Button,
    on: bool,
) -> gpui_kit::component::button::Button {
    button.disabled(!on)
}
