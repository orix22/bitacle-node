//! The columns of the tables: hiding them, and changing their width from the keys (the menu of columns) and from
//! the mouse (dragging the border of a header). What is saved is in `state`, the pure parts in `crate::columns`.

use super::App;
use crate::columns::{Columns, dragged_width, stepped_width};
use crate::i18n::column_text;
use crate::keys::Action;
use crate::model::Kind;
use crate::stats::Stat;
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

/// A column border being dragged: which column, where the pointer was and how wide it was then.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ColumnDrag {
    pub column: usize,
    pub start_x: u16,
    pub start_width: u16,
}

/// The names of every column of a kind, in the order of its index (the statistics of the containers come last).
pub fn column_titles(kind: Kind) -> Vec<String> {
    let mut titles = kind.columns();
    if kind == Kind::Containers {
        titles.extend(Stat::ALL.iter().map(|s| column_text(s.title_key())));
    }
    titles
}

impl App {
    /// What the user chose for the columns of the table shown.
    pub fn columns(&self) -> &Columns {
        static DEFAULT: Columns =
            Columns { hidden: std::collections::BTreeSet::new(), widths: std::collections::BTreeMap::new() };
        self.columns.get(&self.view().kind).unwrap_or(&DEFAULT)
    }

    /// Changes the columns of the table shown; a table back to its defaults forgets them.
    fn change_columns(&mut self, change: impl FnOnce(&mut Columns) -> bool) -> bool {
        let kind = self.view().kind;
        let mut columns = self.columns.get(&kind).cloned().unwrap_or_default();
        let changed = change(&mut columns);
        if columns.is_default() {
            self.columns.remove(&kind);
        } else {
            self.columns.insert(kind, columns);
        }
        changed
    }

    pub fn open_columns_menu(&mut self) {
        self.editing_filter = false;
        self.columns_menu = Some(0);
    }

    /// The entries of the menu of columns: a mark that says whether the column is shown, and its name.
    pub fn columns_labels(&self) -> Vec<String> {
        let columns = self.columns();
        column_titles(self.view().kind)
            .iter()
            .enumerate()
            .map(|(i, title)| {
                let mark = if columns.is_hidden(i) { "[ ]" } else { "[x]" };
                format!("{mark} {title}")
            })
            .collect()
    }

    /// Shows or hides a column. The last one shown stays.
    pub(super) fn toggle_column(&mut self, column: usize) {
        let total = column_titles(self.view().kind).len();
        self.change_columns(|c| c.toggle(column, total));
    }

    /// The width a column has now: the one the user fixed, or the one it is drawn with.
    fn column_width(&self, column: usize) -> Option<u16> {
        self.columns().widths.get(&column).copied().or_else(|| self.hits.column_rect(column).map(|r| r.width))
    }

    fn step_column(&mut self, column: usize, wider: bool) {
        if let Some(width) = self.column_width(column) {
            self.change_columns(|c| {
                c.set_width(column, stepped_width(width, wider));
                true
            });
        }
    }

    /// Keys while the menu of columns is open: the cursor, show/hide, width, reset. Only Ctrl-C still quits.
    pub(super) fn on_columns_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        let Some(cursor) = self.columns_menu else { return };
        let last = column_titles(self.view().kind).len().saturating_sub(1);
        let closes = self.config.keys.pressed(code, modifiers).contains(&Action::Columns);
        match code {
            KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => self.quit = true,
            KeyCode::Esc | KeyCode::Char('q') => self.columns_menu = None,
            _ if closes => self.columns_menu = None,
            KeyCode::Down | KeyCode::Char('j') => self.columns_menu = Some((cursor + 1).min(last)),
            KeyCode::Up | KeyCode::Char('k') => self.columns_menu = Some(cursor.saturating_sub(1)),
            KeyCode::Home | KeyCode::Char('g') => self.columns_menu = Some(0),
            KeyCode::End | KeyCode::Char('G') => self.columns_menu = Some(last),
            KeyCode::Enter | KeyCode::Char(' ') => self.toggle_column(cursor),
            KeyCode::Left | KeyCode::Char('<' | '-') => self.step_column(cursor, false),
            KeyCode::Right | KeyCode::Char('>' | '+' | '=') => self.step_column(cursor, true),
            // The widths and the hidden columns of this table go back to what the table decides.
            KeyCode::Char('r') | KeyCode::Backspace => {
                self.change_columns(|c| std::mem::take(c) != Columns::default());
            }
            _ => {}
        }
    }

    /// The mouse over the menu of columns: a click on an entry shows or hides it, outside closes it, the wheel moves.
    pub(super) fn on_columns_mouse(&mut self, event: MouseEvent) {
        let last = column_titles(self.view().kind).len().saturating_sub(1);
        match event.kind {
            MouseEventKind::ScrollUp => self.columns_menu = self.columns_menu.map(|c| c.saturating_sub(1)),
            MouseEventKind::ScrollDown => self.columns_menu = self.columns_menu.map(|c| (c + 1).min(last)),
            MouseEventKind::Down(MouseButton::Left) => {
                match super::pointer::popup_click(&self.popup, event.column, event.row) {
                    super::pointer::PopupClick::Entry(i) if i <= last => {
                        self.columns_menu = Some(i);
                        self.toggle_column(i);
                    }
                    super::pointer::PopupClick::Outside => self.columns_menu = None,
                    _ => {}
                }
            }
            _ => {}
        }
    }

    /// Starts dragging the right border of a header, if that column is drawn.
    pub(super) fn start_column_drag(&mut self, column: usize, x: u16) {
        self.column_drag =
            self.hits.column_rect(column).map(|rect| ColumnDrag { column, start_x: x, start_width: rect.width });
    }

    /// The pointer moved while a border is held: the column takes the width that follows it.
    pub(super) fn drag_column(&mut self, x: u16) {
        let Some(drag) = self.column_drag else { return };
        let width = dragged_width(drag.start_width, drag.start_x, x);
        self.change_columns(|c| {
            c.set_width(drag.column, width);
            true
        });
    }
}
