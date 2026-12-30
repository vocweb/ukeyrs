//! Trang Gõ tắt: danh sách, tìm, thêm, sửa, nhân bản, xóa, nhập và xuất.
use super::{ext_title, switch_item};
use crate::{
    dialogs, fixtures,
    parts::*,
    prefs,
    toasts::{self, Toast},
    tr, trn, trv,
};
use gpui_kit::{
    assets::IconName,
    component::{
        ActiveTheme, Disableable, Icon, Sizable, WindowExt as _,
        button::{Button, ButtonVariants},
        dialog::DialogFooter,
        empty::{
            Empty, EmptyContent, EmptyDescription, EmptyHeader, EmptyMedia, EmptyMediaVariant,
            EmptyTitle,
        },
        h_flex,
        input::{Input, InputEvent, InputState},
        menu::{PopupMenu, PopupMenuItem},
        setting::{SettingGroup, SettingItem, SettingPage},
        table::{Column, DataTable, TableDelegate, TableEvent, TableState},
        v_flex,
    },
    prelude::FluentBuilder as _,
    *,
};
use std::rc::Rc;

/// Một dòng gõ tắt gồm viết tắt và nội dung thay thế.
/// 省略入力の1行（略語と置換テキスト）。
#[derive(Clone, Debug, PartialEq)]
pub struct Macro {
    /// Viết tắt người dùng gõ.
    /// ユーザーが入力する略語。
    pub abbr: SharedString,
    /// Nội dung thay thế.
    /// 置換されるテキスト。
    pub text: SharedString,
}
/// Danh sách gõ tắt dùng chung cho cả app.
/// アプリ全体で共有する省略入力一覧。
pub struct MacroStore {
    /// Các dòng gõ tắt hiện có theo thứ tự lưu.
    /// 保存順の省略入力行。
    pub items: Vec<Macro>,
    query: SharedString,
    view: Option<(Entity<TableState<Rows>>, Entity<InputState>)>,
}
#[derive(Clone)]
struct Shared(Entity<MacroStore>);
impl Global for Shared {}

impl MacroStore {
    /// Lấy thực thể dùng chung, nạp từ cấu hình thật nếu chưa có.
    /// 共有エンティティを取得し、未生成なら実設定から読み込む。
    pub fn global(cx: &mut App) -> Entity<Self> {
        if let Some(shared) = cx.try_global::<Shared>() {
            return shared.0.clone();
        }
        let items = if fixtures::on() {
            fixtures::MACROS
                .iter()
                .map(|(a, t)| Macro {
                    abbr: (*a).into(),
                    text: (*t).into(),
                })
                .collect()
        } else {
            crate::bridge::load_macros(cx)
                .into_iter()
                .map(|(a, t)| Macro {
                    abbr: a.into(),
                    text: t.into(),
                })
                .collect()
        };
        let store = cx.new(|_| Self {
            items,
            query: "".into(),
            view: None,
        });
        cx.set_global(Shared(store.clone()));
        store
    }
    /// Xóa toàn bộ danh sách trong RAM và bảng đang hiển thị.
    /// RAM と表示中の表から一覧をすべて消す。
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.items.clear();
        self.changed(cx);
    }
    /// Trùng viết tắt, không phân biệt hoa thường. `skip` là dòng đang sửa.
    pub fn duplicate(&self, abbr: &str, skip: Option<usize>) -> bool {
        let abbr = abbr.to_lowercase();
        self.items
            .iter()
            .enumerate()
            .any(|(ix, m)| Some(ix) != skip && m.abbr.to_lowercase() == abbr)
    }
    /// Lọc theo viết tắt hoặc nội dung, không phân biệt hoa thường.
    fn visible(&self) -> Vec<usize> {
        let query = self.query.to_lowercase();
        self.items
            .iter()
            .enumerate()
            .filter(|(_, m)| {
                m.abbr.to_lowercase().contains(&query) || m.text.to_lowercase().contains(&query)
            })
            .map(|(ix, _)| ix)
            .collect()
    }
    fn changed(&mut self, cx: &mut Context<Self>) {
        let rows = self
            .visible()
            .into_iter()
            .map(|ix| (ix, self.items[ix].clone()))
            .collect::<Vec<_>>();
        if let Some((table, _)) = &self.view {
            table.update(cx, |t, cx| {
                t.delegate_mut().rows = rows;
                t.refresh(cx);
                cx.notify();
            });
        }
        cx.notify();
    }
    /// Chỉ số trong `items` của hàng đang chọn.
    fn selected(&self, cx: &App) -> Option<usize> {
        let table = self.view.as_ref()?.0.read(cx);
        table
            .delegate()
            .rows
            .get(table.selected_row()?)
            .map(|row| row.0)
    }
    /// Vị trí hàng đang hiển thị của một mục sau khi lọc.
    /// フィルター後の表示行における項目の位置。
    fn row_of(&self, item_ix: usize) -> Option<usize> {
        self.visible().iter().position(|ix| *ix == item_ix)
    }
    /// Chọn hàng cần hiển thị và cuộn tới hàng đó; không có thì xóa chọn.
    /// 対象行を選択してスクロールし、なければ選択を解除する。
    fn select_row(&self, cx: &mut Context<Self>, row: Option<usize>) {
        let Some((table, _)) = self.view.as_ref() else {
            return;
        };
        let table = table.clone();
        table.update(cx, |table, cx| {
            if let Some(row) = row.filter(|row| *row < table.delegate().rows.len()) {
                table.set_selected_row(row, cx);
                table.scroll_to_row(row, cx);
            } else {
                table.clear_selection(cx);
            }
        });
    }
    /// Thêm hoặc sửa một dòng rồi lưu; thành công thì chọn dòng vừa lưu.
    /// 行を追加または編集して保存し、成功時にその行を選択する。
    pub fn save(&mut self, at: Option<usize>, item: Macro, cx: &mut Context<Self>) -> bool {
        let before = self.items.clone();
        let saved_ix = match at {
            Some(ix) => {
                self.items[ix] = item;
                ix
            }
            None => {
                self.items.push(item);
                self.items.len() - 1
            }
        };
        let ok = self.persist(cx, before);
        self.changed(cx);
        if ok {
            let row = self.row_of(saved_ix);
            self.select_row(cx, row);
        }
        ok
    }
    fn remove(&mut self, ix: usize, cx: &mut Context<Self>) -> bool {
        let old_row = self.row_of(ix);
        let before = self.items.clone();
        self.items.remove(ix);
        let ok = self.persist(cx, before);
        self.changed(cx);
        if ok {
            let remaining = self.visible().len();
            let next = old_row.and_then(|row| (remaining > 0).then(|| row.min(remaining - 1)));
            self.select_row(cx, next);
        }
        ok
    }
    fn persist(&mut self, cx: &mut App, before: Vec<Macro>) -> bool {
        if fixtures::on() {
            return true;
        }
        let items: Vec<(String, String)> = self
            .items
            .iter()
            .map(|m| (m.abbr.to_string(), m.text.to_string()))
            .collect();
        if crate::bridge::save_macros(cx, &items).is_err() {
            self.items = before;
            return false;
        }
        true
    }
    /// Gộp danh sách nhập vào bộ nhớ và ghi xuống cấu hình.
    /// インポート一覧をメモリに統合し設定へ書き出す。
    fn apply_import(
        &mut self,
        entries: Vec<Macro>,
        overwrite: bool,
        cx: &mut Context<Self>,
    ) -> Option<(usize, usize)> {
        let before = self.items.clone();
        let mut imported = 0;
        let mut skipped = 0;
        for entry in entries {
            let key = entry.abbr.to_lowercase();
            if let Some(pos) = self.items.iter().position(|m| m.abbr.to_lowercase() == key) {
                if overwrite {
                    self.items[pos] = entry;
                    imported += 1;
                } else {
                    skipped += 1;
                }
            } else {
                self.items.push(entry);
                imported += 1;
            }
        }
        let ok = self.persist(cx, before);
        self.changed(cx);
        ok.then_some((imported, skipped))
    }
}

/// Tách nội dung tệp TSV UTF-8; trả số dòng sai đầu tiên (bắt đầu từ 1).
/// UTF-8 TSV を解析し、最初の不正行番号（1 始まり）を返す。
pub fn parse_macros(content: &str) -> Result<Vec<Macro>, usize> {
    let mut entries = Vec::new();
    for (ix, line) in content.lines().enumerate() {
        let Some((abbr, text)) = line.split_once('\t') else {
            return Err(ix + 1);
        };
        if abbr.is_empty() || !abbr.chars().all(char::is_alphanumeric) || text.is_empty() {
            return Err(ix + 1);
        }
        entries.push(Macro {
            abbr: abbr.to_string().into(),
            text: text.to_string().into(),
        });
    }
    Ok(entries)
}

/// Mở hộp chọn tệp và nhập danh sách gõ tắt theo SCREENS mục Nhập và xuất.
/// ファイル選択ダイアログを開き、SCREENS の入出力仕様どおり省略入力を取り込む。
pub fn start_import(window: &mut Window, cx: &mut App) {
    let prompt = tr("m_import");
    let receiver = cx.prompt_for_paths(gpui_kit::PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some(prompt),
    });
    window
        .spawn(cx, async move |cx| {
            let Ok(Ok(Some(paths))) = receiver.await else {
                return;
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("macros.txt")
                .to_string();
            let result = cx
                .background_executor()
                .spawn(async move { (name, std::fs::read_to_string(path)) })
                .await;
            let _ = cx.update(|window, cx| {
                let (name, read) = result;
                let Ok(content) = read else {
                    dialogs::import_failed(&name, 1, start_import, window, cx);
                    return;
                };
                let entries = match parse_macros(&content) {
                    Ok(entries) => entries,
                    Err(line) => {
                        dialogs::import_failed(&name, line, start_import, window, cx);
                        return;
                    }
                };
                let store = MacroStore::global(cx);
                let current = store.read(cx).items.clone();
                let mut duplicates: Vec<String> = Vec::new();
                for entry in &entries {
                    if current
                        .iter()
                        .any(|m| m.abbr.to_lowercase() == entry.abbr.to_lowercase())
                        && !duplicates
                            .iter()
                            .any(|a| a.to_lowercase() == entry.abbr.to_lowercase())
                    {
                        duplicates.push(entry.abbr.to_string());
                    }
                }
                if duplicates.is_empty() {
                    let entries_now = entries.clone();
                    let retry_entries = entries.clone();
                    let retry_store = store.clone();
                    match store.update(cx, |s, cx| s.apply_import(entries_now, false, cx)) {
                        Some((imported, skipped)) => {
                            toasts::show(
                                Toast::Imported {
                                    count: imported,
                                    skipped,
                                },
                                window,
                                cx,
                            );
                        }
                        None => {
                            dialogs::save_failed_with(
                                Rc::new(move |_, cx| {
                                    retry_store
                                        .update(cx, |s, cx| {
                                            s.apply_import(retry_entries.clone(), false, cx)
                                        })
                                        .is_some()
                                }),
                                window,
                                cx,
                            );
                        }
                    }
                } else {
                    let refs: Vec<&str> = duplicates.iter().map(String::as_str).collect();
                    let keep_entries = entries.clone();
                    let over_entries = entries;
                    let store_keep = store.clone();
                    let store_over = store.clone();
                    dialogs::import_duplicates(
                        &refs,
                        move |window, cx| {
                            let entries_now = keep_entries.clone();
                            let retry_entries = keep_entries.clone();
                            let retry_store = store_keep.clone();
                            let store_now = store_keep.clone();
                            match store_now
                                .update(cx, |s, cx| s.apply_import(entries_now, false, cx))
                            {
                                Some((imported, skipped)) => {
                                    toasts::show(
                                        Toast::Imported {
                                            count: imported,
                                            skipped,
                                        },
                                        window,
                                        cx,
                                    );
                                }
                                None => {
                                    dialogs::save_failed_with(
                                        Rc::new(move |_, cx| {
                                            retry_store.update(cx, |s, cx| {
                                                s.apply_import(retry_entries.clone(), false, cx)
                                                    .is_some()
                                            })
                                        }),
                                        window,
                                        cx,
                                    );
                                }
                            }
                        },
                        move |window, cx| {
                            let entries_now = over_entries.clone();
                            let retry_entries = over_entries.clone();
                            let retry_store = store_over.clone();
                            let store_now = store_over.clone();
                            match store_now
                                .update(cx, |s, cx| s.apply_import(entries_now, true, cx))
                            {
                                Some((imported, skipped)) => {
                                    toasts::show(
                                        Toast::Imported {
                                            count: imported,
                                            skipped,
                                        },
                                        window,
                                        cx,
                                    );
                                }
                                None => {
                                    dialogs::save_failed_with(
                                        Rc::new(move |_, cx| {
                                            retry_store.update(cx, |s, cx| {
                                                s.apply_import(retry_entries.clone(), true, cx)
                                                    .is_some()
                                            })
                                        }),
                                        window,
                                        cx,
                                    );
                                }
                            }
                        },
                        window,
                        cx,
                    );
                }
            });
        })
        .detach();
}

/// Mở hộp lưu tệp và ghi danh sách gõ tắt dạng TSV UTF-8.
/// 保存ダイアログを開き、省略入力一覧を UTF-8 TSV として書き出す。
pub fn start_export(window: &mut Window, cx: &mut App) {
    let store = MacroStore::global(cx);
    let entries = store.read(cx).items.clone();
    let directory = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    let receiver = cx.prompt_for_new_path(&directory, Some("ukeyrs-macros.txt"));
    window
        .spawn(cx, async move |cx| {
            let Ok(Ok(Some(path))) = receiver.await else {
                return;
            };
            let count = entries.len();
            let content: String = entries
                .iter()
                .map(|m| format!("{}\t{}\n", m.abbr, m.text))
                .collect();
            let written = cx
                .background_executor()
                .spawn(async move { std::fs::write(path, content) })
                .await;
            let _ = cx.update(|window, cx| match written {
                Ok(()) => toasts::show(Toast::Exported(count), window, cx),
                Err(_) => dialogs::export_failed(start_export, window, cx),
            });
        })
        .detach();
}

/// Dữ liệu hàng cho bảng gõ tắt, ghép mỗi mục với chỉ số gốc của nó.
/// 省略入力表の行データ。各項目を元のインデックスと対応付ける。
pub struct Rows {
    rows: Vec<(usize, Macro)>,
}
impl TableDelegate for Rows {
    fn columns_count(&self, _: &App) -> usize {
        2
    }
    fn rows_count(&self, _: &App) -> usize {
        self.rows.len()
    }
    fn column(&self, ix: usize, _: &App) -> Column {
        let column = if ix == 0 {
            Column::new("abbr", tr("m_abbr")).width(px(170.))
        } else {
            Column::new("text", tr("m_text")).width(px(340.))
        };
        column.movable(false).resizable(false)
    }
    fn render_td(
        &mut self,
        row: usize,
        col: usize,
        _: &mut Window,
        cx: &mut Context<TableState<Self>>,
    ) -> impl IntoElement {
        let item = &self.rows[row].1;
        if col == 0 {
            div()
                .font_family(cx.theme().mono_font_family.clone())
                .child(item.abbr.clone())
        } else {
            div().truncate().child(item.text.clone())
        }
    }
    fn context_menu(
        &mut self,
        row: usize,
        menu: PopupMenu,
        _: &mut Window,
        _: &mut Context<TableState<Self>>,
    ) -> PopupMenu {
        let Some((ix, _)) = self.rows.get(row).cloned() else {
            return menu;
        };
        menu.item(
            PopupMenuItem::new(tr("ctx_edit"))
                .on_click(move |_, window, cx| open_form(Some(ix), window, cx)),
        )
        .item(
            PopupMenuItem::new(tr("ctx_dup"))
                .on_click(move |_, window, cx| duplicate(ix, window, cx)),
        )
        .separator()
        .item(
            PopupMenuItem::new(tr("ctx_del"))
                .danger()
                .on_click(move |_, window, cx| confirm_delete(ix, window, cx)),
        )
    }
}

/// Tạo bảng và ô tìm cho cửa sổ Cài đặt.
pub fn attach(store: &Entity<MacroStore>, window: &mut Window, cx: &mut App) {
    let table =
        cx.new(|cx| TableState::new(Rows { rows: vec![] }, window, cx).col_selectable(false));
    let find = cx.new(|cx| InputState::new(window, cx).placeholder(tr("m_find")));
    store.update(cx, |s, cx| {
        s.query = "".into();
        s.view = Some((table.clone(), find.clone()));
        s.changed(cx);
        cx.subscribe(&find, |s, find, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                s.query = find.read(cx).value();
                s.changed(cx);
            }
        })
        .detach();
    });
    if !store.read(cx).items.is_empty() {
        table.update(cx, |t, cx| t.set_selected_row(0, cx));
    }
    // Nhấp đúp vào một hàng mở form sửa.
    window
        .subscribe(&table, cx, |table, event: &TableEvent, window, cx| {
            if let TableEvent::DoubleClickedRow(row) = event
                && let Some(ix) = table.read(cx).delegate().rows.get(*row).map(|r| r.0)
            {
                open_form(Some(ix), window, cx);
            }
        })
        .detach();
    window
        .observe(&table, cx, |_, window, _| window.refresh())
        .detach();
}

/// Chạy `run` với dòng đang chọn trong bảng. `_action` chỉ để suy ra kiểu của phím tắt.
pub fn on_selected<A: Action>(
    store: &Entity<MacroStore>,
    _action: fn(&A),
    run: fn(usize, &mut Window, &mut App),
) -> impl Fn(&A, &mut Window, &mut App) + 'static {
    let store = store.clone();
    move |_, window, cx| {
        if let Some(ix) = store.read(cx).selected(cx) {
            run(ix, window, cx);
        }
    }
}
/// Hỏi xác nhận rồi xóa dòng gõ tắt tại chỉ số gốc.
/// 確認後に元インデックスの省略入力行を削除する。
pub fn confirm_delete(ix: usize, window: &mut Window, cx: &mut App) {
    let store = MacroStore::global(cx);
    let Some(item) = store.read(cx).items.get(ix).cloned() else {
        return;
    };
    dialogs::delete_macro(
        &item.abbr,
        move |window, cx| {
            if !store.update(cx, |s, cx| s.remove(ix, cx)) {
                let retry_store = store.clone();
                dialogs::save_failed_with(
                    Rc::new(move |_, cx| retry_store.update(cx, |s, cx| s.remove(ix, cx))),
                    window,
                    cx,
                );
            }
        },
        window,
        cx,
    );
}
/// Nhân bản mở form Thêm đã điền sẵn, viết tắt thêm số 2 để không trùng.
pub fn duplicate(ix: usize, window: &mut Window, cx: &mut App) {
    let store = MacroStore::global(cx);
    let Some(mut item) = store.read(cx).items.get(ix).cloned() else {
        return;
    };
    item.abbr = format!("{}2", item.abbr).into();
    form(None, item, window, cx);
}
/// `at` là dòng cần sửa, để trống nghĩa là thêm mới.
pub fn open_form(at: Option<usize>, window: &mut Window, cx: &mut App) {
    let store = MacroStore::global(cx);
    let item = at.and_then(|ix| store.read(cx).items.get(ix).cloned());
    form(
        at,
        item.unwrap_or(Macro {
            abbr: "".into(),
            text: "".into(),
        }),
        window,
        cx,
    );
}
/// Màn chụp: sửa một dòng nhưng viết tắt trùng dòng khác.
pub fn open_duplicate_error(window: &mut Window, cx: &mut App) {
    form(
        Some(1),
        Macro {
            abbr: "vn".into(),
            text: "Việt Nam".into(),
        },
        window,
        cx,
    );
}
/// Màn chụp: form thêm đã có chữ.
pub fn open_filled(window: &mut Window, cx: &mut App) {
    form(
        None,
        Macro {
            abbr: "hcm".into(),
            text: "Thành phố Hồ Chí Minh".into(),
        },
        window,
        cx,
    );
}

struct MacroForm {
    at: Option<usize>,
    abbr: Entity<InputState>,
    text: Entity<InputState>,
    abbr_touched: bool,
    text_touched: bool,
}
impl MacroForm {
    fn values(&self, cx: &App) -> (SharedString, SharedString) {
        (
            self.abbr.read(cx).value().trim().to_string().into(),
            self.text.read(cx).value(),
        )
    }
    fn is_duplicate(&self, cx: &App) -> bool {
        cx.global::<Shared>()
            .0
            .read(cx)
            .duplicate(&self.values(cx).0, self.at)
    }
    /// Viết tắt chỉ gồm chữ và số, nội dung không trống, không trùng dòng khác.
    fn is_valid(&self, cx: &App) -> bool {
        let (abbr, text) = self.values(cx);
        !abbr.is_empty()
            && abbr.chars().all(char::is_alphanumeric)
            && !text.is_empty()
            && !self.is_duplicate(cx)
    }
    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_valid(cx) {
            return;
        }
        let (abbr, text) = self.values(cx);
        let at = self.at;
        let abbr2 = abbr.clone();
        let text2 = text.clone();
        let saved = MacroStore::global(cx).update(cx, |s, cx| s.save(at, Macro { abbr, text }, cx));
        if saved {
            window.close_dialog(cx);
        } else {
            dialogs::save_failed_with(
                Rc::new(move |_, cx| {
                    MacroStore::global(cx).update(cx, |s, cx| {
                        s.save(
                            at,
                            Macro {
                                abbr: abbr2.clone(),
                                text: text2.clone(),
                            },
                            cx,
                        )
                    })
                }),
                window,
                cx,
            );
        }
    }
}
impl Render for MacroForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (abbr, text) = self.values(cx);
        let duplicate = self.is_duplicate(cx);
        let invalid_abbr = !abbr.is_empty() && !abbr.chars().all(char::is_alphanumeric);
        let empty_abbr = self.abbr_touched && abbr.is_empty();
        let empty_text = self.text_touched && text.is_empty();
        let abbr_bad = duplicate || invalid_abbr || empty_abbr;
        let hint = if duplicate {
            error_line(trv("d_macro_dup", &[("abbr", &abbr)]), cx)
        } else if invalid_abbr {
            error_line(tr("d_macro_abbr_d"), cx)
        } else {
            muted(tr("d_macro_abbr_d"), cx)
        };
        v_flex()
            .gap_3()
            .text_sm()
            .child(muted(tr("m_abbr"), cx))
            .child(
                Input::new(&self.abbr)
                    .small()
                    .when(abbr_bad, |input| input.border_color(cx.theme().red)),
            )
            .child(hint)
            .child(muted(tr("m_text"), cx))
            .child(
                Input::new(&self.text)
                    .small()
                    .when(empty_text, |input| input.border_color(cx.theme().red)),
            )
            .child(
                DialogFooter::new()
                    .child(
                        small_button("macro-cancel", "cancel")
                            .on_click(|_, window, cx| window.close_dialog(cx)),
                    )
                    .child(
                        Button::new("macro-save")
                            .primary()
                            .small()
                            .label(tr(if self.at.is_some() { "save" } else { "d_add" }))
                            .disabled(!self.is_valid(cx))
                            .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx))),
                    ),
            )
    }
}
fn form(at: Option<usize>, item: Macro, window: &mut Window, cx: &mut App) {
    let abbr = cx.new(|cx| InputState::new(window, cx).default_value(item.abbr));
    let text = cx.new(|cx| InputState::new(window, cx).default_value(item.text));
    let focus = abbr.clone();
    let view = cx.new(|cx| {
        cx.subscribe_in(
            &abbr,
            window,
            |this: &mut MacroForm, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    this.abbr_touched = true;
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => this.submit(window, cx),
                _ => {}
            },
        )
        .detach();
        cx.subscribe_in(
            &text,
            window,
            |this: &mut MacroForm, _, event: &InputEvent, window, cx| match event {
                InputEvent::Change => {
                    this.text_touched = true;
                    cx.notify();
                }
                InputEvent::PressEnter { .. } => this.submit(window, cx),
                _ => {}
            },
        )
        .detach();
        MacroForm {
            at,
            abbr,
            text,
            abbr_touched: false,
            text_touched: false,
        }
    });
    window.open_dialog(cx, move |dialog, _, _| {
        dialog
            .width(px(360.))
            .close_button(false)
            .title(tr(if at.is_some() { "d_macro_h" } else { "d_add_h" }))
            .child(view.clone())
    });
    window.defer(cx, move |window, cx| {
        focus.update(cx, |input, cx| input.focus(window, cx))
    });
}
fn import_button() -> Button {
    small_button("macro-import", "m_import")
        .icon(IconName::Download)
        .on_click(|_, window, cx| start_import(window, cx))
}
fn empty() -> Empty {
    let add = Button::new("macro-first")
        .primary()
        .small()
        .icon(IconName::Plus)
        .label(tr("m_add"))
        .on_click(|_, window, cx| open_form(None, window, cx));
    Empty::new()
        .header(
            EmptyHeader::new()
                .media(
                    EmptyMedia::new()
                        .with_variant(EmptyMediaVariant::Icon)
                        .child(Icon::new(IconName::Zap)),
                )
                .title(EmptyTitle::new().child(tr("es_macro_t")))
                .description(EmptyDescription::new().child(tr("es_macro_b"))),
        )
        .content(EmptyContent::new().child(h_flex().gap_2().child(add).child(import_button())))
}

/// Dựng trang Cài đặt trang Gõ tắt từ kho danh sách dùng chung.
/// 共有ストアから省略入力設定ページを構築する。
pub fn page(store: &Entity<MacroStore>) -> SettingPage {
    let store = store.clone();
    let list = SettingItem::render(move |_, _, cx| {
        let state = store.read(cx);
        let Some((table, find)) = state.view.clone() else {
            return div().into_any_element();
        };
        let on = prefs::get(cx).macros_on;
        if state.items.is_empty() && on {
            return empty().into_any_element();
        }
        let count = state.items.len();
        let selected = state.selected(cx);
        let has_row = on && selected.is_some();
        let search = h_flex()
            .gap_3()
            .child(
                div().flex_1().child(
                    Input::new(&find)
                        .small()
                        .prefix(Icon::new(IconName::Search).small())
                        .disabled(!on),
                ),
            )
            .child(muted(trn("m_count", count, &[]), cx));
        let toolbar = h_flex()
            .gap_1()
            .child(
                icon_button("macro-add", IconName::Plus, "m_add")
                    .disabled(!on)
                    .on_click(|_, window, cx| open_form(None, window, cx)),
            )
            .child(
                icon_button("macro-remove", IconName::Minus, "m_remove")
                    .disabled(!has_row)
                    .on_click(move |_, window, cx| {
                        if let Some(ix) = selected {
                            confirm_delete(ix, window, cx);
                        }
                    }),
            )
            .child(
                icon_button("macro-edit", IconName::Pencil, "m_edit")
                    .disabled(!has_row)
                    .on_click(move |_, window, cx| open_form(selected, window, cx)),
            )
            .child(div().flex_1())
            .child(import_button().disabled(!on))
            .child(
                small_button("macro-export", "m_export")
                    .icon(IconName::Upload)
                    .disabled(!on || count == 0)
                    .on_click(|_, window, cx| start_export(window, cx)),
            );
        v_flex()
            .gap_3()
            .when(!on, |this| this.child(muted(tr("m_off"), cx)))
            .child(
                v_flex()
                    .gap_3()
                    .opacity(if on { 1. } else { 0.45 })
                    .child(search)
                    .child(
                        div()
                            .h(px(176.))
                            .child(DataTable::new(&table).small().stripe(true)),
                    )
                    .child(toolbar),
            )
            .into_any_element()
    })
    .keywords([tr("m_list"), tr("m_abbr"), tr("m_text")]);
    SettingPage::new(tr("p_macro"))
        .icon(IconName::Zap)
        .resettable(false)
        .group(SettingGroup::new().item(switch_item(
            "p_macro",
            "m_enable",
            Some("m_enable_d"),
            |p| &mut p.macros_on,
        )))
        .group(SettingGroup::new().title(ext_title("m_list")).item(list))
}
