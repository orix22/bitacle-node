//! Which columns of a table are shown and how wide they are. Pure: no terminal, no Docker, so it is all tested.
//!
//! A column is named by its index in the full list of the table (`Kind::columns` followed by the statistics of the
//! containers), the same index the order uses, so it does not change when another column is hidden.

use std::collections::{BTreeMap, BTreeSet};

use ratatui::layout::Constraint;

/// The narrowest a column can be made (room for an arrow and a character).
pub const MIN_WIDTH: u16 = 3;
/// The widest: more than any terminal that makes sense, so a typo in the state file cannot ruin the table.
pub const MAX_WIDTH: u16 = 200;
/// Columns a key adds to or takes from the width.
pub const STEP: u16 = 2;

/// What the user chose for the columns of one kind of table.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Columns {
    pub hidden: BTreeSet<usize>,
    /// Fixed widths; a column that is not here keeps the width the table gives it.
    pub widths: BTreeMap<usize, u16>,
}

impl Columns {
    pub fn is_default(&self) -> bool {
        self.hidden.is_empty() && self.widths.is_empty()
    }

    pub fn is_hidden(&self, column: usize) -> bool {
        self.hidden.contains(&column)
    }

    /// The columns to draw out of `total`, in order. Never empty: a table with nothing to show is a mistake, so
    /// if everything were hidden they all come back.
    pub fn visible(&self, total: usize) -> Vec<usize> {
        let shown: Vec<usize> = (0..total).filter(|c| !self.hidden.contains(c)).collect();
        if shown.is_empty() { (0..total).collect() } else { shown }
    }

    /// Shows a hidden column or hides a shown one. The last shown column cannot be hidden: it returns `false` then.
    pub fn toggle(&mut self, column: usize, total: usize) -> bool {
        if self.hidden.remove(&column) {
            return true;
        }
        if column >= total || self.visible(total).len() <= 1 {
            return false;
        }
        self.hidden.insert(column);
        true
    }

    /// Fixes the width of a column (kept between the limits).
    pub fn set_width(&mut self, column: usize, width: u16) {
        self.widths.insert(column, width.clamp(MIN_WIDTH, MAX_WIDTH));
    }

    /// The constraints of the shown columns. `defaults` are those of the whole table, by column index. A column
    /// with its own width gets it. Once the user changed anything, the shares of the rest are turned into weights,
    /// so what a hidden column leaves is shared out instead of left blank.
    pub fn constraints(&self, defaults: &[Constraint], shown: &[usize]) -> Vec<Constraint> {
        shown
            .iter()
            .map(|column| {
                if let Some(width) = self.widths.get(column) {
                    return Constraint::Length(*width);
                }
                let default = defaults.get(*column).copied().unwrap_or(Constraint::Fill(1));
                match default {
                    Constraint::Percentage(p) if !self.is_default() => Constraint::Fill(p.max(1)),
                    other => other,
                }
            })
            .collect()
    }
}

/// The width of a column being dragged by its right edge: it follows the pointer from where the drag started.
pub fn dragged_width(start_width: u16, start_x: u16, x: u16) -> u16 {
    let width = i32::from(start_width) + i32::from(x) - i32::from(start_x);
    width.clamp(i32::from(MIN_WIDTH), i32::from(MAX_WIDTH)) as u16
}

/// The width after a key made the column wider or narrower by one step.
pub fn stepped_width(current: u16, wider: bool) -> u16 {
    if wider { current.saturating_add(STEP).min(MAX_WIDTH) } else { current.saturating_sub(STEP).max(MIN_WIDTH) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hiding_keeps_the_numbers_of_the_other_columns_and_never_hides_them_all() {
        let mut columns = Columns::default();
        assert_eq!(columns.visible(4), [0, 1, 2, 3]);
        assert!(columns.toggle(1, 4) && columns.toggle(3, 4));
        assert_eq!(columns.visible(4), [0, 2]);
        assert!(columns.toggle(0, 4));
        // Only column 2 is left: it stays.
        assert!(!columns.toggle(2, 4));
        assert_eq!(columns.visible(4), [2]);
        // Showing one again is always possible, and so is a column that does not exist being refused.
        assert!(columns.toggle(1, 4) && !columns.is_hidden(1));
        assert!(!columns.toggle(9, 4));
        // A saved state that hides everything (the table lost columns) shows everything.
        let all = Columns { hidden: BTreeSet::from([0, 1]), ..Columns::default() };
        assert_eq!(all.visible(2), [0, 1]);
    }

    #[test]
    fn a_width_is_kept_between_the_limits() {
        let mut columns = Columns::default();
        columns.set_width(0, 1);
        columns.set_width(1, 5000);
        columns.set_width(2, 20);
        assert_eq!(columns.widths, BTreeMap::from([(0, MIN_WIDTH), (1, MAX_WIDTH), (2, 20)]));
        assert!(!columns.is_default() && Columns::default().is_default());
    }

    #[test]
    fn dragging_follows_the_pointer_from_where_it_started() {
        assert_eq!(dragged_width(10, 30, 35), 15);
        assert_eq!(dragged_width(10, 30, 25), 5);
        assert_eq!(dragged_width(10, 30, 0), MIN_WIDTH);
        assert_eq!(dragged_width(10, 0, 1000), MAX_WIDTH);
        assert_eq!(stepped_width(10, true), 10 + STEP);
        assert_eq!(stepped_width(10, false), 10 - STEP);
        assert_eq!(stepped_width(MIN_WIDTH, false), MIN_WIDTH);
        assert_eq!(stepped_width(MAX_WIDTH, true), MAX_WIDTH);
    }

    #[test]
    fn the_constraints_of_the_shown_columns_use_the_widths_and_share_out_what_is_left() {
        let defaults =
            [Constraint::Length(12), Constraint::Percentage(20), Constraint::Percentage(30), Constraint::Min(8)];
        let untouched = Columns::default();
        assert_eq!(untouched.constraints(&defaults, &[0, 1, 2, 3]), defaults);
        let mut columns = Columns::default();
        columns.toggle(1, 4);
        columns.set_width(0, 20);
        assert_eq!(
            columns.constraints(&defaults, &columns.visible(4)),
            [Constraint::Length(20), Constraint::Fill(30), Constraint::Min(8)]
        );
    }
}
