//! Drawing. All texts come from `i18n`; the data and the state come from `App`. The popups are drawn in `popup` and
//! the detail panel in `detail`.

mod detail;
mod popup;

use fluent::FluentValue;
use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::layout::{Alignment, Constraint, Flex, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Block, Borders, Cell, Clear, Paragraph, Row, Scrollbar, ScrollbarOrientation, ScrollbarState, Sparkline, Table,
    Tabs, Wrap,
};

use crate::actions::{
    Action, BULK_ACTIONS, BulkGroup, BulkNote, BulkScope, CLEAN_ENTRIES, CleanEntry, ComposeOutput, ComposeStatus,
    Impact, Modal, Target, bulk_label_key,
};
use crate::ansi;
use crate::app::{App, Content, PopupAreas};
use crate::compose::{ComposeAction, Unavailable, display_command};
use crate::detail::Subview;
use crate::events::Link;
use crate::help::{HelpLine, HelpState, help_lines_with};
use crate::host;
use crate::i18n::{PATH_SEPARATOR, SORT_ASCENDING, SORT_DESCENDING, column_text, t, t_args};
use crate::keys::{Action as KeyAction, Keys};
use crate::menu::MenuEntry;
use crate::model::{FilterField, Kind, human_size};
use crate::mouse::{Bar, strip_rects};
use crate::stats::{History, Stat, TABLE_MIN_WIDTH, cell, scale_max};
use crate::status::StatusStyle;
use crate::theme::{self, Theme};
use crate::tools::CleanTool;
use detail::*;
use popup::*;

fn widths(kind: Kind, stats: bool) -> Vec<Constraint> {
    match kind {
        Kind::Containers if stats => vec![
            Constraint::Length(12),
            Constraint::Fill(2),
            Constraint::Fill(3),
            Constraint::Fill(2),
            Constraint::Fill(2),
            Constraint::Length(7),
            Constraint::Length(18),
            Constraint::Length(9),
            Constraint::Length(9),
        ],
        Kind::Images => {
            vec![Constraint::Length(12), Constraint::Percentage(50), Constraint::Length(10), Constraint::Min(8)]
        }
        Kind::Services => {
            vec![Constraint::Length(8), Constraint::Percentage(35), Constraint::Percentage(35), Constraint::Min(8)]
        }
        Kind::Containers => vec![
            Constraint::Length(12),
            Constraint::Percentage(20),
            Constraint::Percentage(30),
            Constraint::Percentage(20),
            Constraint::Percentage(25),
        ],
        Kind::Volumes => vec![Constraint::Percentage(60), Constraint::Percentage(25), Constraint::Min(8)],
        Kind::Networks => {
            vec![Constraint::Percentage(45), Constraint::Percentage(20), Constraint::Percentage(20), Constraint::Min(8)]
        }
    }
}

/// The state of a scrollbar for `total` lines, `visible` of them on screen and the first one shown at `position`;
/// `None` when everything fits (no bar is drawn then). The content length is the number of positions the view can
/// take, so the thumb reaches the bottom exactly when the last line is shown.
pub fn scrollbar_state(total: usize, visible: usize, position: usize) -> Option<ScrollbarState> {
    if visible == 0 || total <= visible {
        return None;
    }
    let max = total - visible;
    Some(ScrollbarState::new(max + 1).viewport_content_length(visible).position(position.min(max)))
}

/// Draws a vertical bar in the one-column `area` (the border of a box, so no cell of text is covered) and returns
/// what the mouse needs to know about it; nothing is drawn, and the bar is empty, when everything fits.
fn draw_scrollbar(frame: &mut Frame, area: Rect, total: usize, visible: usize, position: usize) -> Bar {
    let Some(mut state) = scrollbar_state(total, visible, position) else { return Bar::default() };
    if area.width == 0 || area.height == 0 {
        return Bar::default();
    }
    // The track is the same vertical line as the box border, so the border looks the same with and without a bar;
    // only the thumb differs (a double line), which also reads without colors.
    let (track, thumb) = theme::get().scroll_symbols();
    let bar = Scrollbar::new(ScrollbarOrientation::VerticalRight)
        .begin_symbol(None)
        .end_symbol(None)
        .thumb_symbol(thumb)
        .track_symbol(Some(track));
    frame.render_stateful_widget(bar, area, &mut state);
    Bar { area, total, visible }
}

/// The border column at the right of `area`, from `top` for `height` rows.
fn right_border(area: Rect, top: u16, height: u16) -> Rect {
    Rect::new(area.right().saturating_sub(1), top, 1, height)
}

/// A tab title with its number, the key that jumps to it, in brackets: `[1] Images`.
fn tab_title(index: usize, kind: Kind) -> String {
    format!("[{}] {}", index + 1, kind.title())
}

pub fn draw(app: &mut App, frame: &mut Frame) {
    draw_screen(app, frame);
    theme::get().paint_screen(&mut frame.buffer_mut().content);
    if !app.config.color {
        for cell in &mut frame.buffer_mut().content {
            let plain = ansi::without_color(cell.style());
            theme::clear_colors(cell);
            cell.modifier = plain.add_modifier;
        }
    }
}

fn draw_screen(app: &mut App, frame: &mut Frame) {
    let [tabs_area, main, footer] =
        Layout::vertical([Constraint::Length(1), Constraint::Min(1), Constraint::Length(1)]).areas(frame.area());
    app.hits.body = main;
    let (main, detail_area) = split(main, app.detail_ratio, app.detail_visible);

    let titles: Vec<String> = Kind::ALL.iter().enumerate().map(|(i, k)| tab_title(i, *k)).collect();
    let current_tab = Kind::ALL.iter().position(|k| *k == app.stack[0].kind).unwrap_or(0);
    let th = theme::get();
    let tabs = Tabs::new(titles).select(current_tab).highlight_style(th.tab()).divider("|");
    frame.render_widget(tabs, tabs_area);
    // Each tab is its title with one space of padding on both sides, and a one-column divider between them.
    let tab_widths: Vec<usize> =
        Kind::ALL.iter().enumerate().map(|(i, k)| tab_title(i, *k).chars().count() + 2).collect();
    app.hits.tabs =
        strip_rects(tabs_area.x, tabs_area.y, &tab_widths, 1, tabs_area).into_iter().zip(Kind::ALL).collect();

    let kind = app.view().kind;
    // The sorted column carries an arrow after its title.
    let sort = app.sort();
    // The statistics columns need room: on a narrow table they are left out.
    app.stat_columns =
        app.config.stats.table && kind == Kind::Containers && main.width.saturating_sub(2) >= TABLE_MIN_WIDTH;
    let stats = app.stat_columns;
    let mut titles = kind.columns();
    if stats {
        titles.extend(Stat::ALL.iter().map(|s| column_text(s.title_key())));
    }
    if let Some(sort) = sort
        && let Some(title) = titles.get_mut(sort.column)
    {
        title.push(' ');
        title.push_str(if sort.descending { SORT_DESCENDING } else { SORT_ASCENDING });
    }
    // The columns the user hid are left out of the header and of every row; the others keep their number.
    let columns = app.columns().clone();
    let shown = columns.visible(titles.len());
    let header = Row::new(shown.iter().filter_map(|c| titles.get(*c).cloned()))
        .style(Style::new().add_modifier(Modifier::BOLD).fg(th.header));
    let rows: Vec<Row> = app
        .items()
        .iter()
        .map(|id| {
            let mut texts = app.snapshot.row(kind, id);
            // The user's label goes after the name (the tags of an image).
            if let Some(alias) = app.alias_of(kind, id) {
                let at = usize::from(matches!(kind, Kind::Images | Kind::Services | Kind::Containers));
                if let Some(cell) = texts.get_mut(at) {
                    *cell = t_args("alias-cell", &[("name", cell.as_str().into()), ("alias", alias.into())]);
                }
            }
            let mut cells: Vec<Cell> = texts.into_iter().map(Cell::from).collect();
            if kind == Kind::Containers
                && app.config.ui.status == StatusStyle::Icon
                && let Some(container) = app.snapshot.container(id)
            {
                let (text, color) = crate::status::cell_text(container);
                cells[3] = Cell::new(text).style(Theme::fg(color));
            }
            if stats {
                cells.extend(Stat::ALL.iter().map(|s| Cell::from(cell(app.table_stats.get(id), *s))));
            }
            let cells: Vec<Cell> =
                cells.into_iter().enumerate().filter(|(i, _)| shown.contains(i)).map(|(_, cell)| cell).collect();
            let row = Row::new(cells);
            if app.snapshot.dimmed(kind, id) { row.style(Theme::fg(th.dim)) } else { row }
        })
        .collect();
    let running = app.snapshot.running_containers() as i64;
    let path = app.path();
    let title = match (&app.host_name, host::host_label(app.remote_host.as_deref())) {
        (Some(name), _) => format!("{name}{PATH_SEPARATOR}{path}"),
        (None, Some(host)) => format!("{host}{PATH_SEPARATOR}{path}"),
        (None, None) => path.clone(),
    };
    // The path is clickable: find where it starts inside the title (one space after the corner, then the title).
    let path_start = title.find(&path).map_or(0, |i| title[..i].chars().count());
    let segments = app.path_segments();
    let seg_widths: Vec<usize> = segments.iter().map(|(text, _)| text.chars().count()).collect();
    let title_row = Rect::new(main.x + 1, main.y, main.width.saturating_sub(2), 1);
    let rects =
        strip_rects(main.x + 2 + path_start as u16, main.y, &seg_widths, PATH_SEPARATOR.chars().count(), title_row);
    app.hits.path = rects.into_iter().zip(segments.into_iter().map(|(_, len)| len)).collect();
    // The server the program is connected to: its name in `hosts.toml`, its address, or «local».
    let server = app
        .host_name
        .clone()
        .or_else(|| host::host_label(app.remote_host.as_deref()))
        .unwrap_or_else(|| t("host-local"));
    // The table is the active panel unless the focus is on the detail one.
    let table_block = if app.focus { th.block() } else { th.block_active() };
    let block = table_block.title(format!(" {title} ")).title(
        Line::from(format!(" {} ({server}) ", t_args("title-running", &[("n", FluentValue::from(running))])))
            .alignment(Alignment::Right),
    );
    // The filter sits on the bottom border: what is typed, or a hint that `/` opens it. Clicking it edits it.
    let filter = app.filter();
    let filter_text = if let Some(edit) = &app.editing_alias {
        t_args("alias-editing", &[("text", edit.text.as_str().into())])
    } else if app.editing_filter {
        t_args("filter-editing", &[("text", filter.text.as_str().into())])
    } else if !filter.text.is_empty() {
        t_args("filter-active", &[("text", filter.text.as_str().into())])
    } else {
        // Nothing is being filtered: no hint, the bottom border stays clean (the key is in the help).
        String::new()
    };
    let mut bottom = Vec::new();
    if !filter_text.is_empty() {
        bottom.push(Span::styled(format!(" {filter_text} "), Theme::fg(th.warn)));
    }
    // The field the filter looks in, shown while typing or when it is not "all". Clicking it changes it.
    let field_text = (app.editing_filter || filter.field != FilterField::All)
        .then(|| format!(" [{}] ", t(filter.field.label_key())));
    if let Some(text) = &field_text {
        bottom.push(Span::styled(text.clone(), Theme::fg(th.accent)));
    }
    if filter.hide_stopped {
        bottom.push(Span::styled(format!(" {} ", t("filter-hide-stopped")), Theme::fg(th.warn)));
    }
    let bottom_row = Rect::new(main.x + 1, main.y + main.height.saturating_sub(1), main.width.saturating_sub(2), 1);
    let zone_widths = [
        if filter_text.is_empty() { 0 } else { filter_text.chars().count() + 2 },
        field_text.as_ref().map_or(0, |f| f.chars().count()),
    ];
    let zones = strip_rects(main.x + 1, bottom_row.y, &zone_widths, 0, bottom_row);
    app.hits.filter = zones[0];
    app.hits.filter_field = if field_text.is_some() { zones[1] } else { Rect::default() };
    let block = block.title_bottom(Line::from(bottom));
    app.hits.table = block.inner(main);
    app.hits.table_edge = if detail_area.is_some() {
        Rect::new(main.x, main.y + main.height.saturating_sub(1), main.width, 1)
    } else {
        Rect::default()
    };
    // Where the header cells really are: the table reserves room for the highlight symbol only while a row is
    // selected, then lays the columns out with one column of spacing.
    let symbol_width = if app.view().table.selected().is_some() { 2 } else { 0 };
    let header_row = Rect::new(
        app.hits.table.x + symbol_width,
        app.hits.table.y,
        app.hits.table.width.saturating_sub(symbol_width),
        u16::from(app.hits.table.height > 0),
    );
    let constraints = columns.constraints(&widths(kind, stats), &shown);
    app.hits.columns = Layout::horizontal(constraints.clone()).flex(Flex::Start).spacing(1).split(header_row).to_vec();
    app.hits.column_ids.clone_from(&shown);
    let table = Table::new(rows, constraints)
        .header(header)
        .block(block)
        .row_highlight_style(th.selected())
        .highlight_symbol("> ");
    #[allow(clippy::expect_used, reason = "the stack always holds the base view")]
    let state = &mut app.stack.last_mut().expect("the view stack is never empty").table;
    frame.render_stateful_widget(table, main, state);
    // The bar sits on the right border, beside the data rows (not the header, not the bottom border).
    let data_rows = app.hits.table.height.saturating_sub(1);
    let bar_area = right_border(main, app.hits.table.y + 1, data_rows);
    let offset = app.view().table.offset();
    app.hits.table_bar = draw_scrollbar(frame, bar_area, app.items().len(), usize::from(data_rows), offset);

    match detail_area {
        Some(area) => draw_detail(app, frame, area),
        None => clear_detail_hits(app),
    }

    let link = link_text(app.link);
    let [help_area, link_area] =
        Layout::horizontal([Constraint::Min(1), Constraint::Length(link.chars().count() as u16)]).areas(footer);
    app.hits.footer.clear();
    let footer_text = match (app.action_error.as_ref().or(app.error.as_ref()), &app.notice) {
        (Some(e), _) => Line::styled(t_args("error-line", &[("message", e.as_str().into())]), Theme::fg(th.error)),
        (None, Some(notice)) => Line::styled(notice.as_str(), Theme::fg(th.ok)),
        (None, None) => {
            // Without the capture the line starts with the way to bring it back.
            let prefix = if app.mouse_capture {
                0
            } else {
                t_args("mouse-off", &[("key", crate::help::mentioned_key("mouse-off", &app.config.keys).into())])
                    .chars()
                    .count()
                    + 3
            };
            let width = usize::from(help_area.width).saturating_sub(prefix);
            let entries = crate::help::footer_fit(&app.config.keys, &app.footer_context(), width);
            // Each entry is clickable: it does what its key does (the way to the menu and the help with the mouse).
            let widths: Vec<usize> = entries.iter().map(|(_, text)| text.chars().count()).collect();
            let start = help_area.x + prefix as u16;
            let rects = strip_rects(start, help_area.y, &widths, crate::help::FOOTER_SEPARATOR.len(), help_area);
            app.hits.footer =
                rects.into_iter().zip(&entries).filter_map(|(rect, (action, _))| Some((rect, (*action)?))).collect();
            let text: Vec<&str> = entries.iter().map(|(_, text)| text.as_str()).collect();
            let help = Span::styled(text.join(crate::help::FOOTER_SEPARATOR), Theme::fg(th.dim));
            if app.mouse_capture {
                Line::from(help)
            } else {
                // Without the capture there is no mouse to bring it back: say how.
                Line::from(vec![
                    Span::styled(
                        format!(
                            "{} | ",
                            t_args(
                                "mouse-off",
                                &[("key", crate::help::mentioned_key("mouse-off", &app.config.keys).into())]
                            )
                        ),
                        Theme::fg(th.warn),
                    ),
                    help,
                ])
            }
        }
    };
    frame.render_widget(footer_text, help_area);
    let color = th.warn;
    frame.render_widget(Line::styled(link, Theme::fg(color)), link_area);

    let states = app.option_states();
    let columns_menu = app.columns_menu.map(|cursor| (app.columns_labels(), cursor));
    app.popup = match (&mut app.help, &app.modal) {
        (Some(help), _) => draw_help(frame, help, &app.config.keys, &states, app.remote_host.is_some()),
        (None, Some(modal)) => draw_modal(
            frame,
            modal,
            app.remote_host.is_some(),
            app.menu_anchor,
            app.confirm_focus.unwrap_or(!modal.destructive()),
        ),
        (None, None) => match columns_menu {
            Some((labels, cursor)) => draw_menu_with_intro(
                frame,
                &t("columns-menu-title"),
                Some(&t("columns-menu-hint")),
                &labels,
                cursor,
                None,
            ),
            None => PopupAreas::default(),
        },
    };
}

/// The state of the daemon events, for the right of the footer.
fn link_text(link: Link) -> String {
    match link {
        Link::Connecting => t("link-connecting"),
        // Nothing to say while all is well: only a problem is shown.
        Link::Live => String::new(),
        Link::Reconnecting(wait) => t_args("link-reconnecting", &[("secs", (wait.as_secs() as i64).into())]),
    }
}

/// Smallest and largest share of the body that the panel can take, and the step of the keys.
pub const RATIO_MIN: u16 = 20;
pub const RATIO_MAX: u16 = 80;
pub const RATIO_STEP: u16 = 10;
pub const RATIO_DEFAULT: u16 = 50;

/// Divides the body into the table and, when visible, the detail panel under it (`ratio` is the percentage of
/// the height that the panel takes). Too small an area leaves everything to the table.
pub fn split(area: Rect, ratio: u16, visible: bool) -> (Rect, Option<Rect>) {
    let ratio = ratio.clamp(RATIO_MIN, RATIO_MAX);
    let detail_height = (u32::from(area.height) * u32::from(ratio) / 100) as u16;
    if !visible || detail_height == 0 || detail_height >= area.height {
        return (area, None);
    }
    let table_height = area.height - detail_height;
    (
        Rect::new(area.x, area.y, area.width, table_height),
        Some(Rect::new(area.x, area.y + table_height, area.width, detail_height)),
    )
}

/// The smallest ratio that gives the panel `rows` rows of a body `body_height` rows tall, kept within the limits.
pub fn ratio_for_rows(body_height: u16, rows: u16) -> u16 {
    if body_height == 0 {
        return RATIO_DEFAULT;
    }
    let ratio = (u32::from(rows.min(body_height)) * 100).div_ceil(u32::from(body_height));
    (ratio as u16).clamp(RATIO_MIN, RATIO_MAX)
}

/// The ratio that puts the border between the table and the panel on screen row `row` (dragging): it follows the
/// mouse row by row and stays within the limits.
pub fn ratio_at(body: Rect, row: u16) -> u16 {
    ratio_for_rows(body.height, body.bottom().saturating_sub(row))
}

/// Ratio after moving the border by `rows` rows (positive makes the panel bigger). Without a known body (not
/// drawn yet) it falls back to steps of `RATIO_STEP` percent.
pub fn ratio_resized(body_height: u16, ratio: u16, rows: i16) -> u16 {
    if body_height == 0 {
        let ratio = i32::from(ratio) + i32::from(rows) * i32::from(RATIO_STEP);
        return ratio.clamp(i32::from(RATIO_MIN), i32::from(RATIO_MAX)) as u16;
    }
    let current = (u32::from(body_height) * u32::from(ratio.clamp(RATIO_MIN, RATIO_MAX)) / 100) as i32;
    let target = (current + i32::from(rows)).clamp(0, i32::from(body_height)) as u16;
    ratio_for_rows(body_height, target)
}

#[cfg(test)]
mod tests;
