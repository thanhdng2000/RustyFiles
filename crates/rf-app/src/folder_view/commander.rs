//! Commander mode's part of the file list (fork custom, see `crate::commander`): the keyboard cursor moves apart from the marks
//! (Space marks, Esc clears), and a `[..]` row heads the list (↑ from the first row, Enter or a double click goes up). A child
//! module of `folder_view.rs`, so it reaches the view's private parts; `folder_view.rs` keeps the calls, and with the mode off
//! [`FolderView::uses_keyboard_marks`] and [`FolderView::commander_parent_row`] are false, which leaves every call site upstream's.

use super::*;

impl FolderView {
    /// Two panes, not a file dialog, and the mode on: the cursor moves apart from the marks.
    pub(super) fn uses_keyboard_marks(&self) -> bool {
        crate::commander::enabled() && self.dual && !self.picking
    }

    pub(super) fn point_at(&mut self, vi: usize) {
        self.commander_parent_focus = false;
        if self.uses_keyboard_marks() {
            self.cursor = Some(vi);
            self.anchor = Some(vi);
        } else {
            self.select_only(vi);
        }
    }

    pub(super) fn toggle_cursor_selection(&mut self, cx: &mut Context<Self>) {
        if self.commander_parent_focus {
            return;
        }
        if let Some(&ei) = self.cursor.and_then(|vi| self.visible.get(vi)) {
            if !self.selected.remove(&ei) {
                self.selected.insert(ei);
            }
            cx.notify();
        }
    }

    pub(super) fn shows_marking_cursor(&self, vi: usize, window: &Window) -> bool {
        self.marking_cursor_at(vi, self.focus.is_focused(window))
    }

    /// [`shows_marking_cursor`](Self::shows_marking_cursor) for code that has no `window`, with the focus asked beforehand.
    pub(super) fn marking_cursor_at(&self, vi: usize, focused: bool) -> bool {
        !self.commander_parent_focus && self.uses_keyboard_marks() && self.cursor == Some(vi) && focused
    }

    /// The `[..]` row heads the list: a real folder with a parent, not a file dialog, and the mode on.
    pub(super) fn commander_parent_row(&self) -> bool {
        crate::commander::enabled() && !self.picking && matches!(self.location(), Location::Path(_)) && self.location().parent().is_some()
    }

    pub(super) fn commander_focus_parent_row(&mut self, cx: &mut Context<Self>) {
        // Navigation has focus without becoming part of the file selection.
        self.commander_parent_focus = true;
        self.focus_walk = false;
        self.cursor = None;
        self.anchor = None;
        cx.notify();
    }

    pub(super) fn move_vertical(&mut self, down: bool, cx: &mut Context<Self>) {
        if self.renaming.is_some() {
            return;
        }
        let step = self.row_step();
        if self.commander_parent_focus {
            if !down || self.visible.is_empty() {
                return;
            }
            self.cursor = None;
        } else if !down && self.commander_parent_row() && self.cursor.is_none_or(|row| row < step as usize) {
            self.commander_focus_parent_row(cx);
            return;
        } else if self.visible.is_empty() && self.commander_parent_row() {
            self.commander_focus_parent_row(cx);
            return;
        }
        self.move_cursor(if down { step } else { -step }, false, cx);
    }

    pub(super) fn render_commander_parent_row(&self, p: &Palette, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        div()
            .id("parent-directory")
            .flex()
            .items_center()
            .flex_shrink_0()
            .h(self.row_h())
            .mx(px(6.))
            .px(px(4.))
            .gap(px(8.))
            .rounded(theme::RADIUS_SM)
            .cursor_pointer()
            .hover(|row| row.bg(p.hover))
            .when(self.commander_parent_focus && self.focus.is_focused(window), |row| {
                row.child(div().absolute().inset_0().rounded(theme::RADIUS_SM).border_1().border_color(p.accent))
            })
            .child(Icon::new(L::ArrowUp).size(px(16.)).text_color(p.text))
            .text_size(crate::settings::list_text_px(window))
            .child(div().flex_shrink_0().child("[..]"))
            // The pane's full path, left-aligned right after "[..]" (the owner's rule, 2026-12-18; first right-aligned, then moved to
            // the left the same day): with the small path bar hidden, this is where each pane says where it is. Too long a path is
            // cut at the START ("…\Reports\Final"), so the open folder's own name always shows (the owner's choice).
            .children(parent_row_path(&self.location()).map(|path| {
                div().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_ellipsis_start().text_color(p.text_secondary).child(path)
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, ev: &MouseDownEvent, window, cx| {
                this.commit_rename_if_open(window, cx);
                window.focus(&this.focus, cx);
                this.commander_focus_parent_row(cx);
                if is_second_click(ev.click_count) {
                    this.up(cx);
                }
                cx.stop_propagation();
            }))
            .into_any_element()
    }
}

/// The text the `[..]` row shows after "[..]": the folder's full path, as Windows writes it.
pub(super) fn parent_row_path(loc: &Location) -> Option<String> {
    match loc {
        Location::Path(path) => Some(path.display().to_string()),
        _ => None,
    }
}

#[cfg(test)]
mod parent_row_tests {
    // (not `super::*`: the view's glob imports bring a `test` that shadows the attribute)
    use super::parent_row_path;
    use rf_core::Location;

    #[test]
    fn the_parent_row_shows_the_folders_full_path() {
        let loc = Location::Path(std::path::PathBuf::from(r"F:\GMPIT Workspace\vtpms2010\GMPIT\DHNP\Deploy"));
        assert_eq!(parent_row_path(&loc).as_deref(), Some(r"F:\GMPIT Workspace\vtpms2010\GMPIT\DHNP\Deploy"));
        assert_eq!(parent_row_path(&Location::Home), None);
    }
}
