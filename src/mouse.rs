//! Mouse: where the clickable things are on screen and what a position means. No terminal here, so it is all
//! testable; `ui.rs` fills `Hits` while drawing and `app.rs` acts on what `locate` says.

use std::time::{Duration, Instant};

use ratatui::layout::{Position, Rect};

use crate::detail::Subview;
use crate::model::Kind;

/// Two clicks on the same row closer than this are a double click.
pub const DOUBLE_CLICK: Duration = Duration::from_millis(400);

/// A scrollbar of the last frame: the column it occupies and what it scrolls (empty while it is not drawn).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bar {
    pub area: Rect,
    pub total: usize,
    pub visible: usize,
}

impl Bar {
    pub fn contains(&self, column: u16, row: u16) -> bool {
        self.area.contains(Position::new(column, row))
    }

    /// The first visible line that screen row `row` stands for: the top of the track is the start of the content
    /// and the bottom is the end. Rows outside the track are clamped to it, so a drag can leave the column.
    pub fn target(&self, row: u16) -> usize {
        let max = self.total.saturating_sub(self.visible);
        let span = usize::from(self.area.height.saturating_sub(1));
        if span == 0 {
            return 0;
        }
        let offset = usize::from(row.saturating_sub(self.area.y)).min(span);
        (offset * max + span / 2) / span
    }
}

/// The clickable zones of the last frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hits {
    pub tabs: Vec<(Rect, Kind)>,
    /// The entries of the footer that run a key when clicked (help, menu, actions...).
    pub footer: Vec<(Rect, crate::keys::Action)>,
    /// Inside the border of the table; its first row is the header.
    pub table: Rect,
    /// The pieces of the title path, with the length of the navigation stack that clicking them goes back to.
    pub path: Vec<(Rect, usize)>,
    pub subviews: Vec<(Rect, Subview)>,
    /// The whole detail panel, border included.
    pub detail: Rect,
    /// The filter text on the bottom border of the table.
    pub filter: Rect,
    /// The field name beside the filter text; empty while it is not shown.
    pub filter_field: Rect,
    /// The cells of the header row of the table, one per column, as laid out when drawing.
    pub columns: Vec<Rect>,
    /// The index in the full list of columns of each cell of `columns` (hidden columns are not drawn).
    pub column_ids: Vec<usize>,
    /// The header cells of the table of the panel (processes, layers), one per column; empty when it shows none.
    pub detail_columns: Vec<Rect>,
    /// The data rows of that table, and the index of the first one shown.
    pub detail_rows: Rect,
    pub detail_first: usize,
    /// The log search on the bottom border of the detail panel; empty while there is no search.
    pub search_bar: Rect,
    pub search_prev: Rect,
    pub search_next: Rect,
    /// The case-sensitivity switch of the search.
    pub search_case: Rect,
    /// The table and the panel together (what `ui::split` divides).
    pub body: Rect,
    /// The top border of the detail panel, which can be dragged to change the proportion.
    pub divider: Rect,
    /// The bottom border of the table (its last row), which also drags the proportion; empty while the panel is hidden.
    pub table_edge: Rect,
    /// The scrollbars of the table and of the detail panel.
    pub table_bar: Bar,
    pub detail_bar: Bar,
}

/// What a click position means.
#[derive(Debug, PartialEq)]
pub enum Hit {
    Tab(Kind),
    /// An entry of the footer: does what its key does.
    Key(crate::keys::Action),
    /// Index in the data (not on screen); it may be past the last element.
    Row(usize),
    /// Go back to a navigation stack of this length.
    PathTo(usize),
    Subview(Subview),
    Filter,
    /// The name of the filter field next to the filter text: clicking it changes the field.
    FilterField,
    /// A column header (index in the full list of columns).
    Header(usize),
    /// The border at the right of a column header, which drags to change the width of that column.
    HeaderEdge(usize),
    /// A header of the table of the panel (index of the column).
    DetailHeader(usize),
    /// A row of the table of the panel (index in the order shown; it may be past the last one).
    DetailRow(usize),
    SearchBar,
    SearchPrev,
    SearchNext,
    SearchCase,
    /// The border between the table and the panel (starts a drag).
    Divider,
    TableBar,
    DetailBar,
    Nothing,
}

impl Hits {
    /// Converts a screen position to what it hits. `offset` is `TableState::offset()` of the table.
    pub fn locate(&self, column: u16, row: u16, offset: usize) -> Hit {
        let pos = Position::new(column, row);
        for (zone, hit) in [
            (self.search_bar, Hit::SearchBar),
            (self.search_prev, Hit::SearchPrev),
            (self.search_next, Hit::SearchNext),
            (self.search_case, Hit::SearchCase),
        ] {
            if zone.contains(pos) {
                return hit;
            }
        }
        if self.table_bar.contains(column, row) {
            return Hit::TableBar;
        }
        if self.detail_bar.contains(column, row) {
            return Hit::DetailBar;
        }
        if let Some((_, action)) = self.footer.iter().find(|(r, _)| r.contains(pos)) {
            return Hit::Key(*action);
        }
        if let Some((_, kind)) = self.tabs.iter().find(|(r, _)| r.contains(pos)) {
            return Hit::Tab(*kind);
        }
        if let Some((_, len)) = self.path.iter().find(|(r, _)| r.contains(pos)) {
            return Hit::PathTo(*len);
        }
        if let Some((_, sub)) = self.subviews.iter().find(|(r, _)| r.contains(pos)) {
            return Hit::Subview(*sub);
        }
        if self.filter_field.contains(pos) {
            return Hit::FilterField;
        }
        if self.filter.contains(pos) {
            return Hit::Filter;
        }
        if self.divider.contains(pos) || self.table_edge.contains(pos) {
            return Hit::Divider;
        }
        if let Some(i) = self.detail_columns.iter().position(|r| r.contains(pos)) {
            return Hit::DetailHeader(i);
        }
        if self.detail_rows.contains(pos) {
            return Hit::DetailRow(self.detail_first + usize::from(row - self.detail_rows.y));
        }
        if row == self.table.y {
            let id = |i: usize| self.column_ids.get(i).copied().unwrap_or(i);
            // The space between two cells (and the one after the last) belongs to the cell on its left.
            if self.table.contains(pos)
                && let Some(i) = self.columns.iter().position(|r| !r.is_empty() && r.right() == column)
            {
                return Hit::HeaderEdge(id(i));
            }
            if let Some(i) = self.columns.iter().position(|r| r.contains(pos)) {
                return Hit::Header(id(i));
            }
        }
        // The first row inside the table is the header, which is not data.
        if self.table.contains(pos) && row > self.table.y {
            return Hit::Row(offset + usize::from(row - self.table.y - 1));
        }
        Hit::Nothing
    }

    /// The cell of the header of a column, if it is drawn.
    pub fn column_rect(&self, column: usize) -> Option<Rect> {
        let i = self.column_ids.iter().position(|c| *c == column)?;
        self.columns.get(i).copied()
    }

    pub fn over_table(&self, column: u16, row: u16) -> bool {
        self.table.contains(Position::new(column, row))
    }

    pub fn over_detail(&self, column: u16, row: u16) -> bool {
        self.detail.contains(Position::new(column, row))
    }
}

/// Rectangles of pieces of text laid in one row from column `x`, `separator` columns apart, clipped to `clip`
/// (a piece that does not fit gets an empty rectangle, which contains nothing).
pub fn strip_rects(x: u16, y: u16, widths: &[usize], separator: usize, clip: Rect) -> Vec<Rect> {
    let to_u16 = |n: usize| u16::try_from(n).unwrap_or(u16::MAX);
    let mut x = usize::from(x);
    widths
        .iter()
        .map(|width| {
            let rect = Rect::new(to_u16(x), y, to_u16(*width), 1).intersection(clip);
            x += width + separator;
            rect
        })
        .collect()
}

/// Detects a double click: the same data row twice within `DOUBLE_CLICK`. The time is given, so tests do not wait.
#[derive(Debug, Default)]
pub struct ClickTracker {
    last: Option<(usize, Instant)>,
}

impl ClickTracker {
    /// Registers a click on `row`; true if it completes a double click (the next one starts over).
    pub fn click(&mut self, row: usize, now: Instant) -> bool {
        match self.last.take() {
            Some((previous, at)) if previous == row && now.saturating_duration_since(at) <= DOUBLE_CLICK => true,
            _ => {
                self.last = Some((row, now));
                false
            }
        }
    }

    pub fn reset(&mut self) {
        self.last = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hits() -> Hits {
        Hits {
            footer: vec![(Rect::new(0, 19, 8, 1), crate::keys::Action::Help)],
            tabs: vec![(Rect::new(0, 0, 8, 1), Kind::Images), (Rect::new(9, 0, 8, 1), Kind::Services)],
            table: Rect::new(1, 2, 40, 6),
            path: vec![(Rect::new(3, 1, 6, 1), 1), (Rect::new(12, 1, 4, 1), 2)],
            subviews: vec![(Rect::new(3, 10, 7, 1), Subview::Inspect), (Rect::new(13, 10, 4, 1), Subview::Logs)],
            detail: Rect::new(0, 10, 50, 8),
            filter: Rect::new(2, 9, 10, 1),
            filter_field: Rect::new(12, 9, 8, 1),
            columns: vec![Rect::new(1, 2, 10, 1), Rect::new(12, 2, 20, 1)],
            column_ids: vec![],
            search_bar: Rect::new(2, 17, 8, 1),
            search_prev: Rect::new(20, 17, 6, 1),
            search_next: Rect::new(29, 17, 6, 1),
            search_case: Rect::default(),
            body: Rect::new(0, 1, 50, 17),
            divider: Rect::new(0, 10, 50, 1),
            table_edge: Rect::new(0, 9, 50, 1),
            table_bar: Bar { area: Rect::new(41, 3, 1, 5), total: 30, visible: 5 },
            detail_bar: Bar { area: Rect::new(49, 11, 1, 6), total: 100, visible: 6 },
            detail_columns: vec![],
            detail_rows: Rect::default(),
            detail_first: 0,
        }
    }

    #[test]
    fn the_table_of_the_panel_gives_headers_and_rows_with_its_offset() {
        let h = Hits {
            detail_columns: vec![Rect::new(3, 11, 5, 1), Rect::new(9, 11, 20, 1)],
            detail_rows: Rect::new(1, 12, 40, 4),
            detail_first: 7,
            ..hits()
        };
        assert_eq!(h.locate(4, 11, 0), Hit::DetailHeader(0));
        assert_eq!(h.locate(20, 11, 0), Hit::DetailHeader(1));
        assert_eq!(h.locate(4, 12, 0), Hit::DetailRow(7));
        assert_eq!(h.locate(4, 15, 3), Hit::DetailRow(10));
        assert_eq!(h.locate(4, 16, 0), Hit::Nothing); // under the last row
    }

    #[test]
    fn a_row_on_the_scrollbar_gives_the_first_visible_line() {
        let h = hits();
        assert_eq!(h.locate(41, 5, 0), Hit::TableBar);
        assert_eq!(h.locate(49, 11, 0), Hit::DetailBar);
        assert_eq!(h.locate(49, 17, 0), Hit::Nothing); // below the track: the border
        let bar = h.table_bar; // rows 3..8, 30 lines, 5 visible: 25 is the last start
        assert_eq!((bar.target(3), bar.target(7), bar.target(5)), (0, 25, 13));
        // A drag that leaves the track sticks to its ends.
        assert_eq!((bar.target(0), bar.target(200)), (0, 25));
        let none = Bar { area: Rect::new(0, 0, 1, 1), total: 3, visible: 10 };
        assert_eq!(none.target(0), 0);
        assert_eq!(Bar::default().target(5), 0);
    }

    #[test]
    fn the_border_and_the_footer_are_found() {
        let h = hits();
        assert_eq!(h.locate(40, 10, 0), Hit::Divider);
        assert_eq!(h.locate(40, 9, 0), Hit::Divider); // the bottom border of the table drags too
        assert_eq!(h.locate(40, 8, 0), Hit::Nothing); // the last data row does not
        assert_eq!(h.locate(5, 9, 0), Hit::Filter); // the filter text wins over the border
        assert_eq!(h.locate(4, 10, 0), Hit::Subview(Subview::Inspect)); // the title wins over the border
        assert_eq!(h.locate(2, 19, 0), Hit::Key(crate::keys::Action::Help)); // an entry of the footer
        assert_eq!(h.locate(20, 19, 0), Hit::Nothing); // between the entries
        assert_eq!(h.locate(60, 25, 0), Hit::Nothing);
    }

    #[test]
    fn tabs_path_and_subviews_are_found() {
        let h = hits();
        assert_eq!(h.locate(0, 0, 0), Hit::Tab(Kind::Images));
        assert_eq!(h.locate(16, 0, 0), Hit::Tab(Kind::Services));
        assert_eq!(h.locate(8, 0, 0), Hit::Nothing); // the divider
        assert_eq!(h.locate(3, 1, 0), Hit::PathTo(1));
        assert_eq!(h.locate(15, 1, 0), Hit::PathTo(2));
        assert_eq!(h.locate(10, 1, 0), Hit::Nothing); // the separator
        assert_eq!(h.locate(13, 10, 0), Hit::Subview(Subview::Logs));
        assert_eq!(h.locate(10, 10, 0), Hit::Divider);
    }

    #[test]
    fn the_filter_zone_is_found() {
        let h = hits();
        assert_eq!(h.locate(2, 9, 0), Hit::Filter);
        assert_eq!(h.locate(11, 9, 0), Hit::Filter);
        assert_eq!(h.locate(12, 9, 0), Hit::FilterField);
        assert_eq!(h.locate(19, 9, 0), Hit::FilterField);
        assert_eq!(h.locate(20, 9, 0), Hit::Divider); // past the filter: the border
    }

    #[test]
    fn rows_skip_the_header_and_add_the_offset() {
        let h = hits();
        assert_eq!(h.locate(5, 2, 0), Hit::Header(0)); // the header is not data
        assert_eq!(h.locate(5, 3, 0), Hit::Row(0)); // first row
        assert_eq!(h.locate(5, 7, 0), Hit::Row(4)); // last visible row
        assert_eq!(h.locate(5, 3, 7), Hit::Row(7)); // scrolled table
        assert_eq!(h.locate(5, 7, 7), Hit::Row(11));
        assert_eq!(h.locate(42, 3, 0), Hit::Nothing); // outside, to the right
        assert_eq!(h.locate(5, 8, 0), Hit::Nothing); // below the table
        assert_eq!(h.locate(0, 3, 0), Hit::Nothing); // on the border
    }

    #[test]
    fn headers_are_found_by_their_real_columns() {
        let h = hits();
        assert_eq!(h.locate(1, 2, 0), Hit::Header(0));
        assert_eq!(h.locate(10, 2, 0), Hit::Header(0));
        assert_eq!(h.locate(11, 2, 0), Hit::HeaderEdge(0)); // the spacing between columns drags the one on its left
        assert_eq!(h.locate(12, 2, 5), Hit::Header(1)); // the offset does not matter
        assert_eq!(h.locate(31, 2, 0), Hit::Header(1));
        assert_eq!(h.locate(32, 2, 0), Hit::HeaderEdge(1));
        assert_eq!(h.locate(35, 2, 0), Hit::Nothing); // past the last column, inside the table
        assert_eq!(h.locate(0, 2, 0), Hit::Nothing); // on the border
        assert_eq!(h.locate(30, 1, 0), Hit::Nothing); // above the header (the title row)
        assert_eq!(h.locate(5, 3, 0), Hit::Row(0)); // the row under it is data
        assert_eq!(h.locate(50, 2, 0), Hit::Nothing); // outside
    }

    #[test]
    fn a_hidden_column_does_not_change_the_number_of_the_others() {
        // Columns 0 and 3 are drawn; 1 and 2 are hidden.
        let h = Hits { column_ids: vec![0, 3], ..hits() };
        assert_eq!(h.locate(12, 2, 0), Hit::Header(3));
        assert_eq!(h.locate(32, 2, 0), Hit::HeaderEdge(3));
        assert_eq!(h.column_rect(3), Some(Rect::new(12, 2, 20, 1)));
        assert_eq!(h.column_rect(1), None);
    }

    #[test]
    fn the_search_zones_are_found_and_beat_the_panel() {
        let h = hits();
        assert_eq!(h.locate(2, 17, 0), Hit::SearchBar);
        assert_eq!(h.locate(9, 17, 0), Hit::SearchBar);
        assert_eq!(h.locate(10, 17, 0), Hit::Nothing);
        assert_eq!(h.locate(20, 17, 0), Hit::SearchPrev);
        assert_eq!(h.locate(25, 17, 0), Hit::SearchPrev);
        assert_eq!(h.locate(29, 17, 0), Hit::SearchNext);
        assert_eq!(h.locate(35, 17, 0), Hit::Nothing);
        assert_eq!(Hits::default().locate(0, 0, 0), Hit::Nothing); // no search: empty zones
    }

    #[test]
    fn nothing_is_found_in_an_empty_frame() {
        assert_eq!(Hits::default().locate(0, 0, 0), Hit::Nothing);
        assert!(!Hits::default().over_table(0, 0));
        assert!(!Hits::default().over_detail(0, 0));
    }

    #[test]
    fn wheel_zones() {
        let h = hits();
        assert!(h.over_table(5, 5) && !h.over_detail(5, 5));
        assert!(h.over_detail(5, 12) && !h.over_table(5, 12));
    }

    #[test]
    fn strips_are_laid_out_with_separators_and_clipped() {
        let clip = Rect::new(0, 0, 14, 1);
        let rects = strip_rects(2, 0, &[3, 4, 5], 3, clip);
        assert_eq!(rects, [Rect::new(2, 0, 3, 1), Rect::new(8, 0, 4, 1), Rect::new(15, 0, 0, 1)]);
        assert!(!rects[2].contains(Position::new(15, 0)));
        // A piece cut by the clip keeps its visible part.
        assert_eq!(strip_rects(10, 0, &[8], 0, clip), [Rect::new(10, 0, 4, 1)]);
    }

    #[test]
    fn double_click_needs_the_same_row_in_time() {
        let t0 = Instant::now();
        let ms = Duration::from_millis;
        let mut tracker = ClickTracker::default();
        assert!(!tracker.click(2, t0));
        assert!(tracker.click(2, t0 + ms(399)));
        assert!(!tracker.click(2, t0 + ms(500))); // a double click starts over
        assert!(!tracker.click(2, t0 + ms(500) + ms(401))); // too slow
        assert!(!tracker.click(3, t0 + ms(500) + ms(402))); // another row
        assert!(tracker.click(3, t0 + ms(500) + ms(403)));
        assert!(!tracker.click(3, t0 + ms(2000)));
        tracker.reset();
        assert!(!tracker.click(3, t0 + ms(2001)));
    }
}
