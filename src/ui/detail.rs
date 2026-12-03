//! The detail panel under the table: its subviews, the text, the logs with the search, and the statistics.

use super::*;

/// The live statistics: a sparkline of the CPU and one of the memory, then the totals of network and disk.
pub(super) fn draw_stats(frame: &mut Frame, area: Rect, history: &History) {
    let Some(last) = history.last() else {
        frame.render_widget(Line::styled(t("stats-waiting"), Theme::fg(theme::get().dim)), area);
        return;
    };
    let [cpu_area, memory_area, network_area, disk_area] =
        Layout::vertical([Constraint::Min(2), Constraint::Min(2), Constraint::Min(2), Constraint::Min(2)]).areas(area);
    let cpu = last.cpu.map_or_else(|| "-".to_owned(), |c| format!("{c:.1}"));
    let cpu_series = history.cpu_series();
    // At least 100 % (1000 tenths), so an idle container with noise does not look busy.
    let cpu_max = cpu_series.iter().copied().max().unwrap_or(0).max(1000);
    let cpu_title = t_args("stats-cpu", &[("pct", cpu.into())]);
    let spark = |title: String, data: Vec<u64>, max: u64, color| {
        Sparkline::default()
            .block(Block::new().borders(Borders::TOP).border_type(theme::get().border_type).title(title))
            .data(data)
            .max(max)
            .style(Style::new().fg(color))
    };
    frame.render_widget(spark(cpu_title, cpu_series, cpu_max, theme::get().chart_cpu), cpu_area);
    let used = human_size(last.memory);
    let memory_title = match last.memory_limit {
        Some(limit) => t_args("stats-memory-limit", &[("used", used.into()), ("limit", human_size(limit).into())]),
        None => t_args("stats-memory", &[("used", used.into())]),
    };
    let memory_series = history.memory_series();
    let memory_max = last.memory_limit.or_else(|| memory_series.iter().copied().max()).unwrap_or(1).max(1);
    frame.render_widget(spark(memory_title, memory_series, memory_max, theme::get().chart_memory), memory_area);
    let per_sec = |bytes: u64| t_args("stats-per-second", &[("size", human_size(bytes).into())]);
    let th = theme::get();
    let (rx, tx) = (history.rx_series(), history.tx_series());
    let network_title = t_args(
        "stats-network",
        &[
            ("rx", per_sec(rx.last().copied().unwrap_or(0)).into()),
            ("tx", per_sec(tx.last().copied().unwrap_or(0)).into()),
        ],
    );
    paired(frame, network_area, network_title, (rx, th.chart_memory), (tx, th.chart_cpu));
    let (read, write) = (history.read_series(), history.write_series());
    let disk_title = t_args(
        "stats-disk",
        &[
            ("read", per_sec(read.last().copied().unwrap_or(0)).into()),
            ("write", per_sec(write.last().copied().unwrap_or(0)).into()),
        ],
    );
    paired(frame, disk_area, disk_title, (read, th.chart_memory), (write, th.chart_cpu));
}

/// Two rates side by side under one title, drawn on the same scale so they can be compared.
fn paired(
    frame: &mut Frame,
    area: Rect,
    title: String,
    (a, a_color): (Vec<u64>, ratatui::style::Color),
    (b, b_color): (Vec<u64>, ratatui::style::Color),
) {
    let block = Block::new().borders(Borders::TOP).border_type(theme::get().border_type).title(title);
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let max = scale_max(&[&a, &b]);
    let [left, right] = Layout::horizontal([Constraint::Percentage(50), Constraint::Percentage(50)]).areas(inner);
    frame.render_widget(Sparkline::default().data(a).max(max).style(Style::new().fg(a_color)), left);
    frame.render_widget(Sparkline::default().data(b).max(max).style(Style::new().fg(b_color)), right);
}

/// A log line as spans: its ANSI styles over `base`, with the byte ranges `marks` (of the raw text) highlighted.
pub(super) fn log_spans(text: &str, marks: &[(usize, usize, bool)], base: Style, color: bool) -> Vec<Span<'static>> {
    if marks.is_empty() && color {
        return ansi::parse_ansi(text).into_iter().map(|s| Span::styled(s.text, base.patch(s.style))).collect();
    }
    let mut spans: Vec<Span<'static>> = Vec::new();
    for c in ansi::styled_chars(text, color) {
        let style = match marks.iter().find(|&&(start, end, _)| (start..end).contains(&c.raw)) {
            Some(&(_, _, current)) => mark_style(current),
            None => base.patch(c.style),
        };
        match spans.last_mut() {
            Some(last) if last.style == style => last.content.to_mut().push(c.ch),
            _ => spans.push(Span::styled(c.ch.to_string(), style)),
        }
    }
    spans
}

pub(super) fn mark_style(is_current: bool) -> Style {
    let style = theme::get().matched();
    if is_current { style.add_modifier(Modifier::REVERSED | Modifier::BOLD) } else { style }
}

/// The spans without their first `columns` characters, keeping the style of the rest: how the text scrolls sideways.
pub(super) fn skip_columns(spans: Vec<Span<'static>>, columns: usize) -> Vec<Span<'static>> {
    let mut left = columns;
    let mut out = Vec::new();
    for span in spans {
        let count = span.content.chars().count();
        if left >= count {
            left -= count;
            continue;
        }
        let rest: String = span.content.chars().skip(left).collect();
        left = 0;
        out.push(Span::styled(rest, span.style));
    }
    out
}

/// A plain line without its first `columns` characters.
pub(super) fn skip_text(text: &str, columns: usize) -> String {
    text.chars().skip(columns).collect()
}

/// Nothing of the panel is clickable while it is hidden.
pub(super) fn clear_detail_hits(app: &mut App) {
    app.hits.detail = Rect::default();
    app.hits.divider = Rect::default();
    app.hits.subviews.clear();
    clear_search_hits(app);
    app.detail_height = 0;
    app.hits.detail_bar = Bar::default();
    clear_table_hits(app);
}

fn clear_table_hits(app: &mut App) {
    (app.hits.detail_columns, app.hits.detail_rows, app.hits.detail_first) = Default::default();
}

fn clear_search_hits(app: &mut App) {
    (app.hits.search_bar, app.hits.search_prev, app.hits.search_next) = Default::default();
    app.hits.search_case = Rect::default();
}

/// Texts on a border, joined by `separator` with a space at both ends; the `selected` one is reversed. The mouse
/// zones are computed with the same separator width (see `strip_rects`).
fn separated(texts: Vec<String>, selected: Option<usize>, separator: &'static str) -> Line<'static> {
    let mut spans = vec![Span::raw(" ")];
    for (i, text) in texts.into_iter().enumerate() {
        if i > 0 {
            spans.push(Span::raw(separator));
        }
        let style = if Some(i) == selected { theme::get().selected() } else { Style::new() };
        spans.push(Span::styled(text, style));
    }
    spans.push(Span::raw(" "));
    Line::from(spans)
}

/// The filter of the table when it is being typed or applied; `None` when there is nothing to show.
fn filter_line(app: &App) -> Option<String> {
    let filter = app.filter();
    if app.editing_filter {
        Some(t_args("filter-editing", &[("text", filter.text.as_str().into())]))
    } else if !filter.text.is_empty() {
        Some(t_args("filter-active", &[("text", filter.text.as_str().into())]))
    } else {
        None
    }
}

/// Title of the `index`-th subview tab, with the key that selects it (`[6] Inspect`).
pub(super) fn subview_label(index: usize, sub: Subview) -> String {
    // Keys 6-9 pick the first four; the fifth is 0.
    format!("[{}] {}", (6 + index) % 10, t(sub.title_key()))
}

/// The panel below the table: the subviews of the selected element in the title, and the content scrolled.
pub(super) fn draw_detail(app: &mut App, frame: &mut Frame, area: Rect) {
    let labels: Vec<String> = app.subviews().iter().enumerate().map(|(i, sub)| subview_label(i, *sub)).collect();
    let current = app.subviews().iter().position(|sub| *sub == app.subview());
    let sub_widths: Vec<usize> = labels.iter().map(|label| label.chars().count()).collect();
    let th = theme::get();
    let base = if app.focus { th.block_active() } else { th.block() };
    let mut block = base.title(separated(labels, current, " | "));
    let title_row = Rect::new(area.x + 1, area.y, area.width.saturating_sub(2), 1);
    let rects = strip_rects(area.x + 2, area.y, &sub_widths, 3, title_row);
    app.hits.subviews = rects.into_iter().zip(app.subviews().iter().copied()).collect();
    app.hits.detail = area;
    app.hits.divider = Rect::new(area.x, area.y, area.width, 1);
    if app.detail.scroll.follow {
        block = block.title(Line::from(format!(" {} ", t("detail-following"))).alignment(Alignment::Right));
    }

    // The search sits on the bottom border: the text, the position among the matches, and the two buttons.
    let matches = app.search_matches();
    let current = app.search_current(matches.len());
    clear_search_hits(app);
    if let Some(search) = &app.search {
        let texts = [
            format!("/{}{}", search.query, if search.editing { "_" } else { "" }),
            t_args(
                "search-count",
                &[("current", ((current + 1) as i64).into()), ("total", (matches.len() as i64).into())],
            ),
            t("search-prev"),
            t("search-next"),
            // The case switch: capitals count (`Aa`) or not (`aa`). Clickable, like the buttons.
            (if search.case_sensitive { "Aa" } else { "aa" }).to_owned(),
        ];
        let widths: Vec<usize> = texts.iter().map(|text| text.chars().count()).collect();
        let bottom_row = Rect::new(area.x + 1, area.bottom().saturating_sub(1), area.width.saturating_sub(2), 1);
        let rects = strip_rects(area.x + 2, bottom_row.y, &widths, 3, bottom_row);
        (app.hits.search_bar, app.hits.search_prev, app.hits.search_next) = (rects[0], rects[2], rects[3]);
        app.hits.search_case = rects[4];
        block = block.title_bottom(separated(Vec::from(texts), None, " | "));
    } else if let Some(filter) = filter_line(app) {
        // The table above is being filtered: the panel shows which elements it belongs to.
        block = block.title_bottom(Line::styled(format!(" {filter} "), Theme::fg(th.warn)));
    }

    let inner = block.inner(area);
    // A table keeps its header on the first row: the data scrolls below it.
    let shows_table = matches!(&app.detail.content, Content::Table(t) if !t.titles.is_empty());
    app.detail_height = (inner.height - u16::from(shows_table && inner.height > 0)) as usize;
    app.detail_width = inner.width as usize;
    clear_table_hits(app);
    let (total, height) = (app.detail_total(), app.detail_height);
    let start = app.detail.scroll.position(total, height);
    let across = app.detail.scroll.column(app.detail_widest());
    let plain = |lines: Vec<String>| lines.into_iter().map(|l| Line::from(skip_text(&l, across))).collect::<Vec<_>>();
    let lines: Vec<Line> = match &app.detail.content {
        Content::Empty if app.detail.key.is_none() => {
            vec![Line::styled(t("detail-empty"), Theme::fg(theme::get().dim))]
        }
        Content::Empty => plain(app.local_lines().into_iter().skip(start).take(height).collect()),
        Content::Loading => vec![Line::styled(t("detail-loading"), Theme::fg(theme::get().dim))],
        Content::Text(text) if text.is_empty() => {
            vec![Line::styled(t("detail-none"), Theme::fg(theme::get().dim))]
        }
        Content::Text(text) => plain(text.iter().skip(start).take(height).cloned().collect()),
        Content::Logs(_) if total == 0 => {
            vec![Line::styled(t("detail-no-logs"), Theme::fg(theme::get().dim))]
        }
        Content::Logs(buffer) => buffer
            .window(start, height)
            .into_iter()
            .enumerate()
            .map(|(i, l)| {
                let base = match (l.stderr, app.config.color) {
                    (false, _) => Style::new(),
                    (true, true) => Theme::fg(theme::get().error),
                    (true, false) => Style::new().add_modifier(Modifier::BOLD),
                };
                let marks: Vec<(usize, usize, bool)> = matches
                    .iter()
                    .enumerate()
                    .filter(|(_, m)| m.line == start + i)
                    .map(|(n, m)| (m.start, m.end, n == current))
                    .collect();
                Line::from(skip_columns(log_spans(&l.text, &marks, base, app.config.color), across))
            })
            .collect(),
        Content::Table(table) if table.titles.is_empty() => {
            vec![Line::styled(t("detail-none"), Theme::fg(theme::get().dim))]
        }
        Content::Table(_) | Content::Stats(_) => Vec::new(),
        Content::Error(message) => vec![Line::styled(
            t_args("error-line", &[("message", message.as_str().into())]),
            Theme::fg(theme::get().error),
        )],
    };
    app.hits.detail_bar = Bar::default();
    if let Content::Stats(history) = &app.detail.content {
        frame.render_widget(block, area);
        draw_stats(frame, inner, history);
        return;
    }
    if shows_table {
        frame.render_widget(block, area);
        draw_data_table(app, frame, inner, start);
        let rows = Rect::new(inner.x, inner.y + 1, inner.width, inner.height.saturating_sub(1));
        app.hits.detail_bar = draw_scrollbar(frame, right_border(area, rows.y, rows.height), total, height, start);
        return;
    }
    frame.render_widget(Paragraph::new(lines).block(block), area);
    app.hits.detail_bar = draw_scrollbar(frame, right_border(area, inner.y, inner.height), total, height, start);
}

/// The table of the panel: a header (with the arrow of the sorted column), the rows from `start`, and the selected one
/// highlighted. Every column is as wide as its widest cell; the last one (the command) takes what is left.
fn draw_data_table(app: &mut App, frame: &mut Frame, inner: Rect, start: usize) {
    let Content::Table(table) = &app.detail.content else { return };
    let height = app.detail_height;
    let mut titles = table.titles.clone();
    if let Some(sort) = table.sort
        && let Some(title) = titles.get_mut(sort.column)
    {
        title.push(' ');
        title.push_str(if sort.descending { SORT_DESCENDING } else { SORT_ASCENDING });
    }
    let widths: Vec<usize> = (0..titles.len())
        .map(|i| {
            let cells = table.rows().map(|r| r.get(i).map_or(0, |c| c.chars().count()));
            cells.chain([titles[i].chars().count()]).max().unwrap_or(0)
        })
        .collect();
    let last = titles.len() - 1;
    let constraints: Vec<Constraint> = widths
        .iter()
        .enumerate()
        .map(|(i, w)| if i == last { Constraint::Fill(1) } else { Constraint::Length(*w as u16) })
        .collect();
    let rows: Vec<Row> = table.rows().skip(start).take(height).map(|r| Row::new(r.iter().cloned())).collect();
    let selected = (!rows.is_empty()).then(|| table.selected.saturating_sub(start).min(rows.len() - 1));
    // The table reserves room for the highlight symbol only while a row is selected.
    let symbol_width = if selected.is_some() { 2 } else { 0 };
    let header_row = Rect::new(inner.x + symbol_width, inner.y, inner.width.saturating_sub(symbol_width), 1);
    let columns = Layout::horizontal(constraints.clone()).flex(Flex::Start).spacing(1).split(header_row).to_vec();
    let widget = Table::new(rows, constraints)
        .header(Row::new(titles).style(Style::new().add_modifier(Modifier::BOLD).fg(theme::get().header)))
        .row_highlight_style(theme::get().selected())
        .highlight_symbol("> ");
    let mut state = ratatui::widgets::TableState::default().with_selected(selected);
    frame.render_stateful_widget(widget, inner, &mut state);
    app.hits.detail_columns = columns;
    app.hits.detail_rows = Rect::new(inner.x, inner.y + 1, inner.width, inner.height.saturating_sub(1));
    app.hits.detail_first = start;
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    use super::*;
    use crate::stats::Sample;

    fn screen(history: &History) -> Vec<String> {
        let mut terminal = Terminal::new(TestBackend::new(60, 16)).unwrap();
        terminal.draw(|f| draw_stats(f, f.area(), history)).unwrap();
        let buffer = terminal.backend().buffer().clone();
        (0..16).map(|y| (0..60).map(|x| buffer[(x, y)].symbol().to_owned()).collect::<String>()).collect()
    }

    #[test]
    fn network_and_disk_show_rates_and_idle_shows_zero() {
        let t0 = Instant::now();
        let mut history = History::default();
        // 2 s apart: rx grows 4000 B (2 kB/s), nothing is written.
        history.push_at(Sample { rx: 1_000, ..Default::default() }, t0);
        history.push_at(Sample { rx: 5_000, ..Default::default() }, t0 + Duration::from_secs(2));
        let text = screen(&history).join("\n");
        assert!(text.contains("2kB/s"), "{text}");
        assert!(text.contains("0B/s"), "{text}");
        // The busy sample draws a full block; the idle disk draws none.
        assert!(text.contains('█'), "{text}");
    }
}
