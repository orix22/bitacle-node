//! What the mouse does: clicks, the wheel, dragging a scrollbar or the border of the panel, the popups.

use super::{
    App, Bar, Hit, Instant, KeyModifiers, MenuInput, Modal, MouseButton, MouseEvent, MouseEventKind, Outcome, Position,
    Rect, actions, ratio_at,
};

/// Lines the wheel scrolls the detail panel per notch.
const WHEEL_LINES: isize = 3;
/// Columns a notch of the sideways wheel moves.
const WHEEL_COLUMNS: isize = 8;
/// Where the popup was drawn, for the mouse. Set when drawing; empty while there is no popup.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PopupAreas {
    pub outer: Rect,
    /// One rectangle per entry of the menu.
    pub entries: Vec<Rect>,
    pub yes: Rect,
    pub no: Rect,
    /// The scrollbar of the popup (the help window); empty when there is none.
    pub bar: Bar,
}

/// The scrollbar that a mouse drag is holding.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BarDrag {
    Table,
    Detail,
    Help,
}

/// What a click means for the popup that is open.
#[derive(Debug, PartialEq)]
pub(super) enum PopupClick {
    Entry(usize),
    Yes,
    No,
    /// Outside the popup: cancels it.
    Outside,
    /// Inside the popup but on nothing: ignored.
    Nothing,
}

/// Converts a screen position to what it hits in the popup. Pure, so it is tested without a terminal.
pub(super) fn popup_click(areas: &PopupAreas, column: u16, row: u16) -> PopupClick {
    let pos = ratatui::layout::Position::new(column, row);
    if !areas.outer.contains(pos) {
        return PopupClick::Outside;
    }
    if let Some(i) = areas.entries.iter().position(|r| r.contains(pos)) {
        return PopupClick::Entry(i);
    }
    if areas.yes.contains(pos) {
        PopupClick::Yes
    } else if areas.no.contains(pos) {
        PopupClick::No
    } else {
        PopupClick::Nothing
    }
}

impl App {
    /// Mouse: the popup takes the clicks while it is open; otherwise tabs, rows, path, subviews and the wheel.
    /// `now` is given so the double click can be tested.
    pub fn on_mouse(&mut self, event: MouseEvent, now: Instant) {
        // Some terminals still send events for a moment after the capture is off: they do nothing.
        if !self.mouse_capture {
            return;
        }
        if self.help.is_some() {
            self.clicks.reset();
            return self.on_help_mouse(event);
        }
        if self.columns_menu.is_some() {
            self.clicks.reset();
            return self.on_columns_mouse(event);
        }
        if self.modal.is_some() {
            self.clicks.reset();
            return self.on_popup_mouse(event);
        }
        match event.kind {
            MouseEventKind::Down(MouseButton::Right) => self.on_right_click(event.column, event.row),
            MouseEventKind::Down(MouseButton::Left) => self.on_click(event.column, event.row, now),
            MouseEventKind::Drag(MouseButton::Left) if self.dragging => {
                self.detail_ratio = ratio_at(self.hits.body, event.row);
            }
            MouseEventKind::Drag(MouseButton::Left) if self.bar_drag.is_some() => self.drag_bar(event.row),
            MouseEventKind::Drag(MouseButton::Left) if self.column_drag.is_some() => self.drag_column(event.column),
            MouseEventKind::Up(MouseButton::Left) => {
                (self.dragging, self.bar_drag, self.column_drag) = (false, None, None);
            }
            // `Shift` + the wheel is how many terminals send a sideways wheel; some send the sideways events itself.
            MouseEventKind::ScrollUp | MouseEventKind::ScrollDown if event.modifiers.contains(KeyModifiers::SHIFT) => {
                let direction = if event.kind == MouseEventKind::ScrollUp { -1 } else { 1 };
                self.on_sideways_wheel(event.column, event.row, direction);
            }
            MouseEventKind::ScrollLeft => self.on_sideways_wheel(event.column, event.row, -1),
            MouseEventKind::ScrollRight => self.on_sideways_wheel(event.column, event.row, 1),
            MouseEventKind::ScrollUp => self.on_wheel(event.column, event.row, -1),
            MouseEventKind::ScrollDown => self.on_wheel(event.column, event.row, 1),
            _ => {}
        }
    }

    pub(super) fn on_click(&mut self, column: u16, row: u16, now: Instant) {
        self.action_error = None;
        self.expire_notice();
        let hit = self.hits.locate(column, row, self.view().table.offset());
        let column_x = column;
        self.dragging = hit == Hit::Divider;
        self.column_drag = None;
        self.bar_drag = match hit {
            Hit::TableBar => Some(BarDrag::Table),
            Hit::DetailBar => Some(BarDrag::Detail),
            _ => None,
        };
        match hit {
            Hit::TableBar | Hit::DetailBar => {
                self.clicks.reset();
                self.drag_bar(row);
            }
            Hit::Divider => self.clicks.reset(),
            Hit::FilterField => {
                self.clicks.reset();
                self.editing_filter = true;
                self.next_filter_field();
            }
            Hit::Filter => {
                self.clicks.reset();
                self.editing_alias = None;
                self.editing_filter = true;
            }
            Hit::SearchBar => {
                self.clicks.reset();
                if self.search.is_some() {
                    self.start_search();
                }
            }
            Hit::SearchCase => {
                self.clicks.reset();
                self.toggle_search_case();
            }
            Hit::SearchPrev | Hit::SearchNext => {
                self.clicks.reset();
                self.step_search(hit == Hit::SearchNext);
            }
            Hit::Row(index) if index < self.items().len() => {
                // A click on a row while typing applies the filter and selects the row.
                self.editing_filter = false;
                self.view_mut().table.select(Some(index));
                // The second click of a double click does what Enter does.
                if self.clicks.click(index, now) {
                    self.enter();
                }
            }
            Hit::DetailHeader(column) => {
                self.clicks.reset();
                self.press_detail_column(Some(column));
            }
            Hit::DetailRow(index) => {
                self.clicks.reset();
                self.select_detail_row(index);
            }
            Hit::HeaderEdge(column) => {
                self.clicks.reset();
                self.editing_filter = false;
                self.start_column_drag(column, column_x);
            }
            Hit::Header(column) => {
                self.clicks.reset();
                self.editing_filter = false;
                self.press_column(Some(column));
            }
            Hit::Tab(kind) => {
                self.clicks.reset();
                self.switch_tab(kind);
            }
            Hit::Key(action) => {
                self.clicks.reset();
                self.run_action(action);
            }
            Hit::PathTo(len) => {
                self.clicks.reset();
                self.stack.truncate(len.max(1));
            }
            Hit::Subview(sub) => {
                self.clicks.reset();
                if self.subviews().contains(&sub) {
                    let kind = self.view().kind;
                    self.subviews.insert(kind, sub);
                }
            }
            Hit::Row(_) | Hit::Nothing => self.clicks.reset(),
        }
    }

    /// A right click: on a row (or on the title path, which stands for the selected element) it selects the element
    /// and opens its menu at the pointer; anywhere else it does nothing.
    pub(super) fn on_right_click(&mut self, column: u16, row: u16) {
        self.action_error = None;
        self.expire_notice();
        let hit = self.hits.locate(column, row, self.view().table.offset());
        let id = match hit {
            Hit::Row(index) if index < self.items().len() => {
                self.editing_filter = false;
                self.view_mut().table.select(Some(index));
                self.selected_id()
            }
            Hit::PathTo(_) => self.selected_id(),
            // The right click on a header opens the menu of columns.
            Hit::Header(_) | Hit::HeaderEdge(_) => {
                self.open_columns_menu();
                None
            }
            _ => None,
        };
        let Some(id) = id else { return };
        self.menu_anchor = Some((column, row));
        // An element without entries still gets the popup, which says so.
        self.modal = self.menu_of(&id).or_else(|| {
            Some(Modal::Menu {
                target: actions::target(&self.snapshot, self.view().kind, &id),
                entries: Vec::new(),
                cursor: 0,
            })
        });
    }

    /// The wheel moves the selection over the table and scrolls over the panel, wherever the focus is.
    /// The sideways wheel over the panel scrolls its text across.
    pub(super) fn on_sideways_wheel(&mut self, column: u16, row: u16, direction: isize) {
        if self.hits.over_detail(column, row) {
            self.scroll_across(direction * WHEEL_COLUMNS);
        }
    }

    pub(super) fn on_wheel(&mut self, column: u16, row: u16, direction: isize) {
        // Over the title row of the panel (where the subview names are) the wheel changes the subview.
        if self.hits.divider.contains(Position::new(column, row)) && self.hits.over_detail(column, row) {
            self.step_subview(direction);
        } else if self.hits.over_detail(column, row) {
            self.scroll_detail(direction * WHEEL_LINES);
        } else if self.hits.over_table(column, row) {
            self.move_table(direction);
        }
    }

    /// Moves what the held scrollbar scrolls to the line that screen row `row` stands for.
    pub(super) fn drag_bar(&mut self, row: u16) {
        match self.bar_drag {
            Some(BarDrag::Table) => {
                let bar: Bar = self.hits.table_bar;
                let len = self.items().len();
                if len > 0 {
                    // The table keeps the selected row in view, so the selection goes to the first visible row.
                    let target = bar.target(row).min(len - 1);
                    let table = &mut self.view_mut().table;
                    *table.offset_mut() = target;
                    table.select(Some(target));
                }
            }
            Some(BarDrag::Detail) => {
                let (total, height) = (self.detail_total(), self.detail_height);
                let current = self.detail.scroll.position(total, height);
                self.scroll_detail(self.hits.detail_bar.target(row) as isize - current as isize);
            }
            Some(BarDrag::Help) => {
                if let Some(help) = self.help.as_mut() {
                    help.scroll_by(self.popup.bar.target(row) as isize - help.scroll as isize);
                }
            }
            None => {}
        }
    }

    pub(super) fn on_popup_mouse(&mut self, event: MouseEvent) {
        let Some(modal) = self.modal.take() else { return };
        if event.kind == MouseEventKind::Down(MouseButton::Right)
            && matches!(modal, Modal::Menu { .. })
            && popup_click(&self.popup, event.column, event.row) != PopupClick::Outside
        {
            // The right button inside the menu closes it; anywhere else it does nothing while a popup is open.
            return;
        }
        if event.kind != MouseEventKind::Down(MouseButton::Left) {
            self.modal = Some(modal);
            return;
        }
        let click = popup_click(&self.popup, event.column, event.row);
        let outcome = match click {
            PopupClick::Yes | PopupClick::Outside if matches!(modal, Modal::Alert(_)) => Outcome::Close,
            PopupClick::Entry(_) | PopupClick::No if matches!(modal, Modal::Alert(_)) => Outcome::Keep(modal),
            // Any click closes the message or the output panel.
            _ if modal.is_message() => Outcome::Close,
            PopupClick::Yes if modal.is_confirm() => actions::confirm_step(modal, true),
            PopupClick::No if modal.is_confirm() => Outcome::Close,
            PopupClick::Outside => Outcome::Close,
            PopupClick::Entry(i) if !modal.is_confirm() => {
                actions::step(&self.snapshot, self.daemon_name(), modal, MenuInput::Pick(i))
            }
            _ => Outcome::Keep(modal),
        };
        self.apply(outcome);
    }

    /// Mouse on the help: the wheel scrolls it; a click on Close or outside closes it.
    pub(super) fn on_help_mouse(&mut self, event: MouseEvent) {
        let Some(help) = self.help.as_mut() else { return };
        match event.kind {
            MouseEventKind::ScrollUp => help.scroll_by(-WHEEL_LINES),
            MouseEventKind::ScrollDown => help.scroll_by(WHEEL_LINES),
            MouseEventKind::Down(MouseButton::Left) if self.popup.bar.contains(event.column, event.row) => {
                self.bar_drag = Some(BarDrag::Help);
                self.drag_bar(event.row);
            }
            MouseEventKind::Down(MouseButton::Left) => {
                if matches!(popup_click(&self.popup, event.column, event.row), PopupClick::Outside | PopupClick::Yes) {
                    self.help = None;
                }
            }
            MouseEventKind::Drag(MouseButton::Left) if self.bar_drag == Some(BarDrag::Help) => self.drag_bar(event.row),
            MouseEventKind::Up(MouseButton::Left) => self.bar_drag = None,
            _ => {}
        }
    }
}
