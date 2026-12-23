//! Commander mode's part of the window (fork custom, see `commander.rs`): Tab / Ctrl+Tab round the sidebar and both panes, the
//! sidebar's own keyboard cursor, the F3–F8 bar, F3 / F4 / F6 on the pointed row, F5 / F6 to the other pane, and a
//! folder asked for from outside brought to the tab that shows it. A child module of `workspace.rs`, so it reaches the window's
//! private parts; `workspace.rs` only calls in here, each call behind `crate::commander::enabled()`.

use std::cell::RefCell;
use std::time::{Duration, Instant};

use super::*;
use crate::commander::{FocusFolderTree, MoveOrRename, SIDEBAR_CTX, ViewFile};

/// The last F5 / F6 and when its key last came, to tell a held key from a new press.
#[derive(Default)]
struct LastTransfer(Option<((bool, Vec<PathBuf>, PathBuf), Instant)>);

impl LastTransfer {
    /// The same request again within a second of the last one. (Windows waits up to a second before a held key repeats.)
    fn is_repeat(&mut self, request: (bool, Vec<PathBuf>, PathBuf), now: Instant) -> bool {
        let repeat = self.0.as_ref().is_some_and(|(last, at)| *last == request && now.duration_since(*at) <= Duration::from_secs(1));
        self.0 = Some((request, now));
        repeat
    }
}

/// The window's Commander state: one field of `Workspace`, so a merge touches one line of its struct.
pub(super) struct CommanderState {
    /// The copy question's keyboard (←/→ + Enter), see `transfer_view::QuestionKeyboard`.
    pub(super) transfer_keyboard: crate::transfer_view::QuestionKeyboard,
    last_transfer: LastTransfer,
    sidebar_focus: FocusHandle,
    sidebar_key_active: bool,
    sidebar_cursor: Option<ElementId>,
    /// The sidebar's rows in their order, gathered while it is drawn: what ↑ / ↓ walk.
    sidebar_items: RefCell<Vec<(ElementId, Location)>>,
}

impl CommanderState {
    pub(super) fn new(cx: &mut App) -> Self {
        Self {
            transfer_keyboard: crate::transfer_view::QuestionKeyboard::new(cx),
            last_transfer: LastTransfer::default(),
            sidebar_focus: cx.focus_handle(),
            sidebar_key_active: false,
            sidebar_cursor: None,
            sidebar_items: RefCell::new(Vec::new()),
        }
    }
}

impl Workspace {
    /// The shell's picture of a place, for the tabs and the sidebar (see `commander_icons::place_icon`).
    pub(super) fn commander_place_icon(&self, place: &Location, size: u32, cx: &mut Context<Self>) -> Option<std::sync::Arc<RenderImage>> {
        if !crate::commander::enabled() {
            return None;
        }
        let state = crate::places::recycle_icon_state(self.places.read(cx).recycle_full);
        self.images.update(cx, |images, cx| crate::commander_icons::place_icon(images, place, state, size, cx))
    }
}

/// A folder asked for from outside (a link, another program) that a tab already shows, in either pane of any window: that tab and
/// pane come to the front instead of a new tab. `true` when one was found.
pub(super) fn focus_open_folder(loc: &Location, select: bool, cx: &mut App) -> bool {
    let Location::Path(path) = loc else { return false };
    if select {
        return false;
    }
    let list = cx.try_global::<OpenWorkspaces>().map(|g| g.0.clone()).unwrap_or_default();
    for (handle, ws) in list.iter().rev() {
        let Some(ws) = ws.upgrade() else { continue };
        let Some((ix, right)) = ws.read(cx).open_folder_pane(path, cx) else { continue };
        if handle
            .update(cx, |_, window, cx| {
                ws.update(cx, |w, cx| {
                    // Set the pane before activating so the address and filter follow it.
                    w.tabs[ix].right_active = right;
                    w.activate(ix, window, cx);
                    w.focus_file_pane(right, window, cx);
                });
                bring_forward(window);
            })
            .is_ok()
        {
            crate::shell::desktop::open::mark("main: focused the already open folder tab");
            return true;
        }
    }
    false
}

/// Compare folder paths without touching the filesystem or waking an offline drive.
fn same_launch_folder(left: &Path, right: &Path) -> bool {
    if rf_win::ftp::is_ftp(left) || rf_win::ftp::is_ftp(right) {
        return left == right;
    }
    #[cfg(target_os = "windows")]
    {
        let mut right = right.components();
        left.components().all(|part| right.next().is_some_and(|other| part.as_os_str().eq_ignore_ascii_case(other.as_os_str())))
            && right.next().is_none()
    }
    #[cfg(not(target_os = "windows"))]
    {
        left == right
    }
}

fn bring_forward(window: &mut Window) {
    // A request from another program can be denied foreground activation by Windows (as upstream's `route_ipc_shown` does).
    let hwnd = crate::look::window::hwnd_of(window);
    if hwnd == 0 || rf_win::switcher::activate::activate(&mut rf_win::switcher::activate::Win32Ops, hwnd) == rf_win::switcher::activate::Outcome::Gone {
        window.activate_window();
    }
}

impl Workspace {
    fn open_folder_pane(&self, path: &Path, cx: &App) -> Option<(usize, bool)> {
        if self.picker.is_some() {
            return None;
        }
        let find = |(ix, tab): (usize, &Tab)| {
            let matches = |right| {
                let view = if right { tab.right.as_ref() } else { Some(&tab.left) };
                view.is_some_and(|v| matches!(v.read(cx).location(), Location::Path(p) if same_launch_folder(p, path)))
            };
            [tab.right_active, !tab.right_active].into_iter().find(|&right| matches(right)).map(|right| (ix, right))
        };
        self.tabs.get(self.active).and_then(|tab| find((self.active, tab))).or_else(|| self.tabs.iter().enumerate().find_map(find))
    }

    /// Tab / Shift+Tab with two panes: sidebar → left pane → right pane, and back. `false`: not handled, upstream's walk goes on.
    pub(super) fn commander_cycle(&mut self, in_tree: bool, in_address: bool, forward: bool, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if in_address || self.picker.is_some() || self.tabs[self.active].right.is_none() {
            return false;
        }
        let in_sidebar = in_tree || self.commander.sidebar_focus.is_focused(window);
        let right = self.tabs[self.active].right_active;
        if in_sidebar {
            self.focus_file_pane(!forward, window, cx);
        } else if self.sidebar_visible() && right == forward {
            self.focus_sidebar(window, cx);
        } else {
            self.focus_file_pane(!right, window, cx);
        }
        true
    }

    /// Ctrl+F6 (and F6 upstream): the other pane, with its keyboard cursor shown.
    pub(super) fn focus_other_file_pane(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.focus_file_pane(!self.tabs[self.active].right_active, window, cx);
    }

    fn focus_file_pane(&mut self, right: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.set_active_pane(right, cx);
        self.focus_active(window, cx);
        if self.tabs[self.active].right.is_some() {
            self.active_tab().clone().update(cx, |view, cx| view.keyboard_entered(cx));
        }
    }

    /// The same rule as upstream's `show_sidebar` in `render`.
    fn sidebar_visible(&self) -> bool {
        let width = if self.sidebar_rail { RAIL_W } else { self.sidebar_w };
        self.sidebar_open && self.compact.is_none() && self.viewport_w >= width + 380.0
    }

    fn focus_sidebar(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.commander.sidebar_cursor.is_none() {
            self.commander.sidebar_cursor = self.commander.sidebar_items.borrow().first().map(|(id, _)| id.clone());
        }
        window.focus(&self.commander.sidebar_focus, cx);
        cx.notify();
    }

    fn commander_sidebar_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.commander.sidebar_focus.is_focused(window) || event.keystroke.modifiers.modified() {
            return;
        }
        let key = event.keystroke.key.as_str();
        let target = {
            let items = self.commander.sidebar_items.borrow();
            if items.is_empty() {
                return;
            }
            let current = self.commander.sidebar_cursor.as_ref().and_then(|cursor| items.iter().position(|(id, _)| id == cursor));
            match key {
                "up" | "down" => {
                    let next = match (current, key) {
                        (Some(i), "up") => i.saturating_sub(1),
                        (Some(i), _) => (i + 1).min(items.len() - 1),
                        (None, "up") => items.len() - 1,
                        (None, _) => 0,
                    };
                    self.commander.sidebar_cursor = Some(items[next].0.clone());
                    None
                }
                "enter" if !event.is_held => Some(items[current.unwrap_or(0)].1.clone()),
                "enter" => None,
                _ => return,
            }
        };
        if let Some(target) = target {
            self.navigate(target, window, cx);
        }
        cx.stop_propagation();
        cx.notify();
    }

    /// The sidebar is drawn anew: its rows are gathered again (see `commander_sidebar_row`).
    pub(super) fn commander_sidebar_begin(&mut self) {
        self.commander.sidebar_items.get_mut().clear();
    }

    /// A sidebar row being drawn: remembered for ↑ / ↓, and `true` when the keyboard cursor is on it.
    pub(super) fn commander_sidebar_row(&self, id: &ElementId, target: &Location) -> bool {
        self.commander.sidebar_items.borrow_mut().push((id.clone(), target.clone()));
        self.commander.sidebar_key_active && self.commander.sidebar_cursor.as_ref() == Some(id)
    }

    /// The sidebar takes the keyboard (Tab reaches it, ↑ / ↓ / Enter walk and open its rows).
    pub(super) fn commander_sidebar_keys(&self, d: Div, cx: &mut Context<Self>) -> Div {
        d.track_focus(&self.commander.sidebar_focus)
            .key_context(SIDEBAR_CTX)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| this.commander_sidebar_key(event, window, cx)))
    }

    /// Each frame: whether the sidebar's cursor is shown, and the keyboard back to the list when the sidebar went away.
    pub(super) fn commander_sidebar_shown(&mut self, shown: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.commander.sidebar_key_active = shown && self.commander.sidebar_focus.is_focused(window);
        if !shown && self.commander.sidebar_focus.is_focused(window) {
            self.focus_active(window, cx);
        }
    }

    /// F5 / F6 to the other pane: started at once, with no question (only a name that is already there is asked about). A held key
    /// repeats itself; that is still one copy.
    pub(super) fn commander_transfer(&mut self, kind: rf_win::fileops::Transfer, paths: Vec<PathBuf>, dest: PathBuf, cx: &mut Context<Self>) {
        if !self.commander.last_transfer.is_repeat((kind == rf_win::fileops::Transfer::Move, paths.clone(), dest.clone()), Instant::now()) {
            crate::status_center::transfer(cx, kind, paths, dest);
        }
    }

    /// F4 with two panes: the pointed file, not the marks. `None`: upstream's choice (the selection).
    pub(super) fn commander_edit_paths(&self, cx: &App) -> Option<Vec<PathBuf>> {
        if self.picker.is_some() || self.tabs[self.active].right.is_none() {
            return None;
        }
        let view = self.active_tab().read(cx);
        Some(view.preview_target().filter(|(_, entry)| !entry.is_dir()).map(|(path, _)| vec![path]).unwrap_or_default())
    }

    /// The mode's own actions, on the window's root element.
    pub(super) fn commander_actions<E: InteractiveElement>(d: E, cx: &mut Context<Self>) -> E {
        d.on_action(cx.listener(|this, _: &FocusFolderTree, window, cx| {
            if this.picker.is_none() && this.sidebar_visible() && this.active_tab().read(cx).focus.is_focused(window) && !this.focus_tree_for_active_folder(window, cx) {
                this.focus_sidebar(window, cx);
            }
        }))
        .on_action(cx.listener(|this, _: &ViewFile, _, cx| this.view_file(cx)))
        .on_action(cx.listener(|this, _: &crate::commander::NewStampedFolder, window, cx| {
            if this.picker.is_none() {
                this.active_tab().clone().update(cx, |v, cx| v.create_stamped_folder(window, cx));
            }
        }))
        .on_action(cx.listener(|this, _: &MoveOrRename, window, cx| {
            if this.picker.is_none() {
                if this.tabs[this.active].right.is_some() {
                    window.dispatch_action(Box::new(MoveToOtherPane), cx);
                } else {
                    window.dispatch_action(Box::new(RenameItem), cx);
                }
            }
        }))
    }

    /// F3: the app picked with Open with › Always for the file's type, Quick Look when there is none (or for a folder).
    fn view_file(&mut self, cx: &mut Context<Self>) {
        if self.picker.is_some() {
            return;
        }
        let Some((path, entry)) = self.active_tab().read(cx).preview_target() else { return };
        #[cfg(target_os = "windows")]
        if !entry.is_dir() && !rf_win::ftp::is_ftp(&path) {
            let check = path.clone();
            // (the registry and the shell may block: off the interface thread)
            let work = cx.background_spawn(async move {
                if !rf_win::shell::has_user_open_choice(&check) || !check.is_file() {
                    return false;
                }
                if let Err(error) = rf_win::shell::open(&check) {
                    log::warn!("F3: could not open {check:?}: {error:#}");
                }
                true
            });
            cx.spawn(async move |this, cx| {
                if !work.await {
                    let _ = this.update(cx, |this, cx| {
                        if this.picker.is_none() && this.active_tab().read(cx).preview_target().is_some_and(|(current, _)| current == path) {
                            this.toggle_quick_look(cx);
                        }
                    });
                }
            })
            .detach();
            return;
        }
        #[cfg(not(target_os = "windows"))]
        let _ = (path, entry);
        self.toggle_quick_look(cx);
    }

    /// The F3–F8 bar at the bottom of the window (clickable).
    pub(super) fn render_file_actions(&self, p: Palette, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let view = self.active_tab().read(cx);
        let has_selection = !view.selection_paths().is_empty();
        let pointed = view.preview_target();
        let can_preview = pointed.is_some();
        let can_create = view.location().path().is_some_and(|path| crate::archive_view::split(path).is_none());
        let has_other_pane = self.tabs[self.active].right.is_some();
        let can_edit = if has_other_pane { pointed.is_some_and(|(_, entry)| !entry.is_dir()) } else { has_selection };
        let actions: [(&str, &str, bool, Option<Box<dyn Action>>); 7] = [
            ("F3", t!("Hızlı Bakış"), can_preview, Some(Box::new(ViewFile))),
            ("F4", t!("Metin düzenleyici (F4)").trim_end_matches(" (F4)"), can_edit, Some(Box::new(EditFiles))),
            ("F5", t!("Kopyala"), has_selection && has_other_pane, Some(Box::new(CopyToOtherPane))),
            ("F6", if has_other_pane { t!("Diğer panele taşı") } else { t!("Yeniden adlandır") }, has_selection, Some(Box::new(MoveOrRename))),
            ("F7", t!("Yeni klasör"), can_create, Some(Box::new(crate::commander::NewStampedFolder))),
            ("F8", t!("Sil"), has_selection, Some(Box::new(DeleteItems))),
            ("Alt+F4", t!("Kapat"), true, None),
        ];
        h_flex()
            .w_full()
            .h(px(32.))
            .flex_shrink_0()
            .px_2()
            .gap_1()
            .border_t_1()
            .border_color(p.border)
            .bg(p.toolbar_bg)
            .children(actions.into_iter().map(|(key, label, enabled, action)| {
                h_flex()
                    .id(key.to_owned())
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .gap_1()
                    .px_1()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_SM)
                    .text_sm()
                    .text_color(if enabled { p.text } else { p.text_tertiary })
                    .child(div().flex_shrink_0().text_color(p.text_secondary).child(key.to_owned()))
                    .child(div().truncate().child(label.to_owned()))
                    .when(enabled, |button| {
                        button.hover(|style| style.bg(p.hover)).active(|style| style.bg(p.pressed)).on_click(cx.listener(
                            move |this, _: &ClickEvent, window, cx| {
                                if let Some(action) = &action {
                                    this.focus_active(window, cx);
                                    window.dispatch_action(action.boxed_clone(), cx);
                                } else {
                                    rf_win::bench::post_close(crate::look::window::hwnd_of(window));
                                }
                            },
                        ))
                    })
            }))
    }

    /// Commander mode: the command bar's Sort and View menus again in the address row, between the search and the Status Center (the
    /// owner's request, 2026-12-22), so they are at hand in the row every page has. The command bar keeps its own.
    pub(super) fn commander_address_buttons(&self, button_px: f32, p: &Palette, cx: &mut Context<Self>) -> AnyElement {
        let windows_icons = cx.global::<crate::settings::Settings>().windows_file_explorer_theme;
        let can_organize = can_sort_or_filter(self.active_tab().read(cx).location());
        let icon = move |icon: L| {
            #[cfg(target_os = "windows")]
            if windows_icons {
                if let Some(glyph) = crate::icons::windows_theme_icon_glyph(icon) {
                    return crate::icons::windows_theme_glyph(glyph, px(16.));
                }
            }
            Icon::new(icon).size(px(16.)).into_any_element()
        };
        let button = |id: &'static str, picture: L, tip: &'static str, enabled: bool, cx: &mut Context<Self>, which: fn(&Self) -> crate::ctx_menu::BarMenu| {
            // (where the button stands: its menu drops down from under it, its left edge under the button's)
            let spot = std::rc::Rc::new(std::cell::Cell::new(Bounds::<Pixels>::default()));
            let reported = spot.clone();
            h_flex()
                .id(id)
                .relative()
                .role(Role::Button)
                .aria_label(crate::i18n::t(tip))
                .h(px(button_px))
                .px_1()
                .gap_1()
                .flex_shrink_0()
                .items_center()
                .rounded(theme::RADIUS_SM)
                .text_color(if enabled { p.text } else { p.text_tertiary })
                .tooltip(move |w, cx| gpui_kit::component::tooltip::Tooltip::new(crate::i18n::t(tip)).build(w, cx))
                .child(icon(picture))
                .child(div().text_color(p.text_secondary).child(icon(L::ChevronDown)))
                .when(enabled, |d| {
                    d.hover(|s| s.bg(p.hover)).active(|s| s.bg(p.pressed)).on_click(cx.listener(move |this, _: &ClickEvent, window, cx| {
                        let menu = which(this);
                        let b = spot.get();
                        this.active_tab().clone().update(cx, |v, cx| v.show_bar_menu(menu, point(b.left(), b.bottom()), window, cx));
                    }))
                })
                .child(canvas(move |b, _, _| reported.set(b), |_, _, _, _| ()).absolute().top_0().left_0().size_full())
        };
        h_flex()
            .flex_shrink_0()
            .items_center()
            .child(button("cmd-sort", L::ArrowUpDown, "Sırala ve gruplandır", can_organize, cx, |_| crate::ctx_menu::BarMenu::Sort))
            .child(button("cmd-view", L::LayoutGrid, "Görünüm", true, cx, |this| crate::ctx_menu::BarMenu::View {
                dual: this.tabs[this.active].right.is_some(),
                shelf: this.shelf_open,
            }))
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    // (not `super::*`: gpui's `test` macro would take the place of `#[test]`)
    use super::{Duration, Instant, LastTransfer, PathBuf};

    #[test]
    fn a_held_f5_is_one_copy() {
        let ask = |to: &str| (false, vec![PathBuf::from(r"C:\a\x.txt")], PathBuf::from(to));
        let (mut last, t) = (LastTransfer::default(), Instant::now());
        assert!(!last.is_repeat(ask(r"C:\b"), t));
        assert!(last.is_repeat(ask(r"C:\b"), t + Duration::from_millis(900)));
        assert!(last.is_repeat(ask(r"C:\b"), t + Duration::from_millis(1800)), "still held: counted from its last repeat");
        assert!(!last.is_repeat(ask(r"C:\c"), t + Duration::from_millis(1850)), "another folder is another copy");
        assert!(!last.is_repeat(ask(r"C:\c"), t + Duration::from_millis(4000)), "pressed again later");
    }
}
