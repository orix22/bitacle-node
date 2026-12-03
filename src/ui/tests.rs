use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Color;

use std::time::Instant;

use super::*;
use crate::i18n::Translator;
use crate::model::fixtures::snapshot;

fn group_of(n: usize) -> (BulkGroup, Vec<Target>) {
    let members: Vec<Target> =
        (0..n).map(|i| Target { kind: Kind::Containers, id: format!("id{i}"), name: format!("c{i}") }).collect();
    (BulkGroup { scope: BulkScope::Project, name: "shop".into(), members: members.clone() }, members)
}

#[test]
fn a_group_confirmation_lists_up_to_ten_names_and_counts_the_rest() {
    let lines_for = |n| {
        let (group, targets) = group_of(n);
        bulk_confirm_lines(&group, Action::Stop, &targets)
    };
    assert_eq!(lines_for(0).len(), 2);
    assert_eq!(lines_for(0)[1], "");
    let one = lines_for(1);
    assert_eq!((one[1].as_str(), one.len()), ("c0", 2));
    let ten = lines_for(10);
    assert_eq!(ten.len(), 2);
    assert!(ten[1].starts_with("c0, c1") && ten[1].ends_with("c9"));
    let thirty = lines_for(30);
    assert_eq!(thirty.len(), 3);
    assert!(thirty[1].ends_with("c9") && !thirty[1].contains("c10"));
    // The tests run in whatever language the environment has, so the language is not asserted here.
    assert_eq!(thirty[2], t_args("bulk-more", &[("n", 20_i64.into())]));
}

#[test]
fn the_group_texts_exist_in_both_languages() {
    let (en, ca) = (Translator::new("en"), Translator::new("ca"));
    let n = |v: i64| [("n", FluentValue::from(v))];
    assert_eq!(en.get("bulk-menu-title"), "Group actions");
    assert!(en.get("bulk-menu-intro").contains("all of its containers"));
    assert_eq!(en.get_args("bulk-more", &n(20)), "... and 20 more");
    assert_eq!(ca.get("bulk-menu-title"), "Accions sobre un grup");
    assert!(ca.get("bulk-menu-intro").starts_with("Triaràs un grup"));
    assert_eq!(ca.get_args("bulk-more", &n(20)), "... i 20 més");
    let confirm =
        |tr: &Translator, k: i64| tr.get_args("bulk-confirm-stop", &[("n", k.into()), ("group", "shop".into())]);
    assert_eq!(confirm(&en, 1), "Stop 1 container of shop?");
    assert_eq!(confirm(&en, 30), "Stop 30 containers of shop?");
    assert_eq!(confirm(&ca, 1), "Aturar 1 contenidor de shop?");
    assert_eq!(confirm(&ca, 30), "Aturar 30 contenidors de shop?");
}

/// The text of the screen under a rectangle.
fn text_at(buffer: &Buffer, rect: Rect) -> String {
    (rect.x..rect.right()).map(|x| buffer[(x, rect.y)].symbol()).collect()
}

fn screen_text(buffer: &Buffer) -> String {
    (0..buffer.area.height)
        .map(|y| text_at(buffer, Rect::new(0, y, buffer.area.width, 1)))
        .collect::<Vec<_>>()
        .join("\n")
}

fn drawn(app: &mut App) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| draw(app, frame)).unwrap();
    terminal.backend().buffer().clone()
}

#[test]
fn the_title_names_a_remote_host_and_the_path_stays_clickable() {
    let mut app = App::default();
    app.on_snapshot(Ok(snapshot()));
    let local = screen_text(&drawn(&mut app));
    assert!(local.contains("Containers (3)") && !local.contains("ssh://"), "{local}");
    app.remote_host = Some("ssh://me:secret@box:2222/x".into());
    let buffer = drawn(&mut app);
    let remote = screen_text(&buffer);
    assert!(remote.contains("ssh://box:2222 > Containers (3)"), "{remote}");
    // Neither the user name nor the password reach the screen.
    assert!(!remote.contains("secret") && !remote.contains("me:"), "{remote}");
    // The clickable path sits exactly on the text of the path.
    let (rect, _) = &app.hits.path[0];
    let row: String = (rect.x..rect.right()).map(|x| buffer[(x, rect.y)].symbol()).collect();
    assert_eq!(row.trim(), "Containers (3)");
}

#[test]
fn the_help_of_a_remote_daemon_warns_about_custom_commands() {
    let mut app = App::default();
    app.on_snapshot(Ok(snapshot()));
    app.remote_host = Some("tcp://10.0.0.5:2375".into());
    app.on_key(ratatui::crossterm::event::KeyCode::Char('?'), ratatui::crossterm::event::KeyModifiers::NONE);
    assert!(app.help.is_some());
    let mut terminal = Terminal::new(TestBackend::new(120, 80)).unwrap();
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    // The warning is the last thing in the scrollable help.
    app.help.as_mut().unwrap().bottom();
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    let text = screen_text(terminal.backend().buffer());
    assert!(text.contains(&crate::i18n::t("help-remote-custom")), "{text}");
    app.remote_host = None;
    app.help.as_mut().unwrap().bottom();
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    assert!(!screen_text(terminal.backend().buffer()).contains(&crate::i18n::t("help-remote-custom")));
}

#[test]
fn the_clickable_zones_sit_on_the_text_they_stand_for() {
    let mut app = App::default();
    app.on_snapshot(Ok(snapshot()));
    app.on_key(ratatui::crossterm::event::KeyCode::Down, ratatui::crossterm::event::KeyModifiers::NONE); // web
    app.on_key(ratatui::crossterm::event::KeyCode::Char('v'), ratatui::crossterm::event::KeyModifiers::NONE);
    let buffer = drawn(&mut app);
    for (i, (rect, kind)) in app.hits.tabs.iter().enumerate() {
        // The tabs are numbered with the key that jumps to them.
        assert_eq!(text_at(&buffer, *rect).trim(), format!("[{}] {}", i + 1, kind.title()));
    }
    let segments = app.path_segments();
    assert_eq!(app.hits.path.len(), segments.len());
    for ((rect, len), (text, expected)) in app.hits.path.iter().zip(&segments) {
        assert_eq!(text_at(&buffer, *rect), *text);
        assert_eq!(len, expected);
    }
    for (i, (rect, sub)) in app.hits.subviews.iter().enumerate() {
        assert_eq!(text_at(&buffer, *rect), subview_label(i, *sub));
    }
    // The first row inside the table is the header; the data starts under it.
    let first_row = Rect::new(app.hits.table.x + 2, app.hits.table.y + 1, 4, 1);
    assert!(!text_at(&buffer, first_row).trim().is_empty(), "{:?}", app.hits.table);
}

#[test]
fn split_divides_by_ratio_and_survives_tiny_areas() {
    let (table, detail) = split(Rect::new(0, 1, 80, 20), 50, true);
    assert_eq!((table.height, detail.unwrap().height, detail.unwrap().y), (10, 10, 11));
    // Out of range ratios are clamped.
    assert_eq!(split(Rect::new(0, 0, 80, 100), 5, true).1.unwrap().height, 20);
    assert_eq!(split(Rect::new(0, 0, 80, 100), 99, true).1.unwrap().height, 80);
    assert_eq!(split(Rect::new(0, 0, 80, 20), 50, false), (Rect::new(0, 0, 80, 20), None));
    for height in 0..4 {
        let area = Rect::new(0, 0, 0, height);
        let (table, detail) = split(area, 50, true);
        assert_eq!(table.height + detail.map_or(0, |d| d.height), height);
    }
    assert_eq!(split(Rect::new(0, 0, 10, 1), 80, true).1, None);
}

#[test]
fn dragging_a_row_gives_a_snapped_ratio_within_limits() {
    let body = Rect::new(0, 1, 80, 20); // rows 1..21
    assert_eq!(ratio_at(body, 11), 50);
    assert_eq!(ratio_at(body, 1), RATIO_MAX);
    assert_eq!(ratio_at(body, 21), RATIO_MIN);
    assert_eq!(ratio_at(body, 200), RATIO_MIN);
    assert_eq!(ratio_at(body, 0), RATIO_MAX);
    assert_eq!(ratio_at(body, 13), 40);
    assert_eq!(ratio_at(Rect::default(), 3), RATIO_DEFAULT);
}

#[test]
fn the_hidden_panel_has_no_zones() {
    let mut app = App::default();
    app.on_snapshot(Ok(snapshot()));
    drawn(&mut app);
    assert_eq!(app.hits.divider.y, app.hits.detail.y);
    assert_eq!(app.hits.table_edge.y + 1, app.hits.detail.y); // the border above the panel drags too
    app.on_key(ratatui::crossterm::event::KeyCode::Char('\\'), ratatui::crossterm::event::KeyModifiers::NONE);
    drawn(&mut app);
    assert_eq!(app.hits.detail, Rect::default());
    assert!(app.hits.subviews.is_empty());
}

#[test]
fn log_spans_cut_the_text_on_the_ranges() {
    let base = Style::new();
    let spans = log_spans("a error b", &[(2, 7, false)], base, true);
    let texts: Vec<&str> = spans.iter().map(|s| s.content.as_ref()).collect();
    assert_eq!(texts, ["a ", "error", " b"]);
    assert!(log_spans("", &[], base, true).is_empty());
    let current = log_spans("ab", &[(0, 1, true), (1, 2, false)], base, true);
    assert_eq!(current.len(), 2);
    assert!(current[0].style.add_modifier.contains(Modifier::REVERSED));
    assert!(!current[1].style.add_modifier.contains(Modifier::REVERSED));
}

#[test]
fn log_spans_use_ansi_colors_and_the_marks_use_raw_offsets() {
    let line = "\x1b[31mred\x1b[0m ok";
    let spans = log_spans(line, &[], Style::new(), true);
    assert_eq!((spans[0].content.as_ref(), spans[0].style), ("red", Style::new().fg(Color::Red)));
    // The mark is on the raw bytes of " ok" (after the escape sequences).
    let start = line.find(" ok").unwrap();
    let marked = log_spans(line, &[(start, line.len(), false)], Style::new(), true);
    let texts: Vec<&str> = marked.iter().map(|s| s.content.as_ref()).collect();
    assert_eq!(texts, ["red", " ok"]);
    assert_eq!(marked[1].style, mark_style(false));
}

#[test]
fn without_color_no_log_span_has_a_color() {
    let line = "\x1b[1;31mred\x1b[0m \x1b[44mblue\x1b[0m \x1b[2Jx";
    let spans = log_spans(line, &[], Style::new(), false);
    assert_eq!(spans.iter().map(|s| s.content.as_ref()).collect::<String>(), "red blue x");
    assert!(spans.iter().all(|s| s.style == Style::new()));
}

fn logs_app(color: bool) -> App {
    use ratatui::crossterm::event::{KeyCode, KeyModifiers};
    let mut app = App::default();
    app.config.color = color;
    app.on_snapshot(Ok(snapshot()));
    app.on_key(KeyCode::Char('d'), KeyModifiers::NONE);
    app.take_detail_request();
    app.on_detail(
        &app.detail.key.clone().unwrap(),
        crate::app::DetailEvent::Log { stderr: false, bytes: b"\x1b[31mroig\x1b[0m net\n".to_vec() },
    );
    app
}

#[test]
fn a_container_log_is_drawn_red_and_clean_without_color() {
    let mut app = logs_app(true);
    let buffer = drawn(&mut app);
    let cell = buffer.content.iter().position(|c| c.symbol() == "r").and_then(|_| {
        let row = (0..buffer.area.height).find(|&y| text_at(&buffer, Rect::new(0, y, 100, 1)).contains("roig net"))?;
        let x = text_at(&buffer, Rect::new(0, row, 100, 1)).find("roig")? as u16;
        Some(buffer[(x, row)].clone())
    });
    assert_eq!(cell.unwrap().fg, Color::Red);
    assert!((0..30).all(|y| !text_at(&buffer, Rect::new(0, y, 100, 1)).contains('\x1b')));

    let mut app = logs_app(false);
    let buffer = drawn(&mut app);
    assert!(buffer.content.iter().all(|c| c.fg == Color::Reset && c.bg == Color::Reset), "color left on screen");
    assert!((0..30).any(|y| text_at(&buffer, Rect::new(0, y, 100, 1)).contains("roig net")));
}

fn press(app: &mut App, c: char) {
    use ratatui::crossterm::event::{KeyCode, KeyModifiers};
    app.on_key(KeyCode::Char(c), KeyModifiers::NONE);
}

fn mods_of(buffer: &Buffer, needle: &str) -> ratatui::style::Modifier {
    let screen: Vec<String> =
        (0..buffer.area.height).map(|y| text_at(buffer, Rect::new(0, y, buffer.area.width, 1))).collect();
    let (y, line) = screen.iter().enumerate().find(|(_, l)| l.contains(needle)).expect(needle);
    let x = line.find(needle).map(|byte| line[..byte].chars().count()).unwrap() as u16;
    buffer[(x, y as u16)].modifier
}

#[test]
fn in_never_mode_no_cell_of_any_view_has_a_color() {
    let mut app = logs_app(false);
    app.config.color_mode = crate::ansi::ColorMode::Never;
    app.error = Some("boom".into());
    let all_plain = |buffer: &Buffer, what: &str| {
        assert!(buffer.content.iter().all(|c| c.fg == Color::Reset && c.bg == Color::Reset), "color in {what}");
    };
    all_plain(&drawn(&mut app), "containers + logs");
    for key in ['i', 's', 'v', 'n', 'c'] {
        press(&mut app, key);
        all_plain(&drawn(&mut app), "a table");
    }
    press(&mut app, 'x');
    all_plain(&drawn(&mut app), "the actions menu");
    press(&mut app, '?');
    all_plain(&drawn(&mut app), "the help");
}

#[test]
fn without_color_selection_stopped_and_error_are_told_apart_by_modifiers_or_text() {
    use ratatui::style::Modifier;
    let mut app = App::default();
    app.config.color = false;
    app.on_snapshot(Ok(snapshot()));
    let buffer = drawn(&mut app);
    let screen = screen_text(&buffer);
    // Running and exited have different ASCII symbols, and the stopped one is dim.
    assert!(screen.contains("> 1 h") && screen.contains("x 1 h"), "{screen}");
    let stopped = mods_of(&buffer, "x 1 h");
    assert!(stopped.contains(Modifier::DIM) || stopped.contains(Modifier::REVERSED), "{stopped:?}");
    // The selected row is reversed.
    assert!(buffer.content.iter().any(|c| c.modifier.contains(Modifier::REVERSED)));
    // The header is bold and underlined, the buttons are underlined.
    assert!(mods_of(&buffer, "NAME").contains(Modifier::BOLD | Modifier::UNDERLINED));
    // An error says `error:` and is bold.
    app.error = Some("boom".into());
    let buffer = drawn(&mut app);
    assert!(screen_text(&buffer).contains("error: boom"));
    assert!(mods_of(&buffer, "error: boom").contains(Modifier::BOLD));
    // An idle table shows no filter hint; one that is being typed shows it, on both panels.
    app.error = None;
    assert!(!screen_text(&drawn(&mut app)).contains("filter:"));
    press(&mut app, '/');
    press(&mut app, 'w');
    let screen = screen_text(&drawn(&mut app));
    assert_eq!(screen.matches("filter: w_").count(), 2, "{screen}");
}

#[test]
fn the_search_zones_sit_on_the_text_they_stand_for() {
    use ratatui::crossterm::event::{KeyCode, KeyModifiers};
    let mut app = App::default();
    app.on_snapshot(Ok(snapshot()));
    app.on_key(KeyCode::Char('d'), KeyModifiers::NONE); // logs
    app.take_detail_request();
    app.on_detail(
        &app.detail.key.clone().unwrap(),
        crate::app::DetailEvent::Log { stderr: false, bytes: b"one\nan error here\nerror again\n".to_vec() },
    );
    app.on_key(KeyCode::Char('f'), KeyModifiers::NONE);
    for c in "/error".chars() {
        app.on_key(KeyCode::Char(c), KeyModifiers::NONE);
    }
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    let buffer = drawn(&mut app);
    assert_eq!(text_at(&buffer, app.hits.search_bar), "/error");
    assert_eq!(text_at(&buffer, app.hits.search_prev), t("search-prev"));
    assert_eq!(text_at(&buffer, app.hits.search_next), t("search-next"));
    let bottom = Rect::new(0, app.hits.detail.bottom() - 1, 100, 1);
    assert!(text_at(&buffer, bottom).contains("1/2"), "{}", text_at(&buffer, bottom));
}

#[test]
fn the_header_zones_sit_on_the_titles_and_the_sorted_one_has_an_arrow() {
    use ratatui::crossterm::event::{KeyCode, KeyModifiers};
    let mut app = App::default();
    app.on_snapshot(Ok(snapshot()));
    let buffer = drawn(&mut app);
    let titles = Kind::Containers.columns();
    assert_eq!(app.hits.columns.len(), titles.len());
    for (rect, title) in app.hits.columns.iter().zip(&titles) {
        assert!(text_at(&buffer, *rect).starts_with(title.as_str()), "{rect:?} {title}");
    }
    app.on_key(KeyCode::Char('3'), KeyModifiers::ALT); // IMAGE ascending
    let buffer = drawn(&mut app);
    let image = text_at(&buffer, app.hits.columns[2]);
    assert!(image.starts_with(&format!("{} {}", titles[2], SORT_ASCENDING)), "{image}");
    assert!(!text_at(&buffer, app.hits.columns[1]).contains(SORT_ASCENDING));
}

#[test]
fn the_status_column_shows_ascii_symbols_or_docker_text() {
    let screen = |style: StatusStyle| {
        let mut app = App::default();
        app.config.ui.status = style;
        app.on_snapshot(Ok(snapshot()));
        let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
        terminal.draw(|frame| draw(&mut app, frame)).unwrap();
        screen_text(terminal.backend().buffer())
    };
    let icons = screen(StatusStyle::Icon);
    assert!(icons.contains("> 1 h") && icons.contains("x 1 h"), "{icons}");
    assert!(!icons.contains("Exited"), "{icons}");
    let text = screen(StatusStyle::Text);
    assert!(text.contains("Exited (0) 1 hour") && !text.contains("x 1 h"), "{text}");
}

#[test]
fn the_stat_columns_show_the_last_sample_and_hide_on_a_narrow_table() {
    let mut app = App::default();
    app.on_snapshot(Ok(snapshot()));
    let id = app.snapshot.containers.iter().find(|c| c.running).expect("a running container").id.clone();
    app.on_table_sample(
        &id,
        crate::stats::Sample {
            cpu: Some(12.5),
            memory: 5_000_000,
            memory_limit: Some(2_000_000_000),
            ..Default::default()
        },
    );
    let draw_at = |app: &mut App, width| {
        let mut terminal = Terminal::new(TestBackend::new(width, 30)).unwrap();
        terminal.draw(|frame| draw(app, frame)).unwrap();
        terminal.backend().buffer().clone()
    };
    let narrow = draw_at(&mut app, 100);
    assert!(!app.stat_columns);
    assert_eq!(app.hits.columns.len(), Kind::Containers.columns().len());
    assert!(!screen_text(&narrow).contains("12.5%"));
    // The columns do not wait for a selected element (nor for the detail panel to show the stats subview).
    app.stack.last_mut().expect("one view").table.select(None);
    assert!(app.selected_id().is_none());
    let wide = draw_at(&mut app, 130);
    assert!(app.stat_columns);
    assert_eq!(app.hits.columns.len(), Kind::Containers.columns().len() + 4);
    let screen = screen_text(&wide);
    assert!(screen.contains("12.5%") && screen.contains("5MB / 2GB"), "{screen}");
    assert!(screen.contains(&column_text("col-cpu")) && screen.contains(&t("col-memory")));
    // Turning the table monitoring off hides the columns instead of leaving four ellipses forever.
    app.config.stats.table = false;
    let off = draw_at(&mut app, 130);
    assert!(!app.stat_columns);
    assert!(!screen_text(&off).contains(&column_text("col-cpu")));
}

#[test]
fn the_help_window_shows_the_real_keys_and_survives_tiny_areas() {
    let mut app = App::default();
    app.on_snapshot(Ok(snapshot()));
    app.on_key(ratatui::crossterm::event::KeyCode::Char('h'), ratatui::crossterm::event::KeyModifiers::NONE);
    let buffer = drawn(&mut app);
    let screen: String =
        (0..buffer.area.height).map(|y| text_at(&buffer, Rect::new(0, y, buffer.area.width, 1))).collect();
    assert!(screen.contains(&t("help-title")) && screen.contains(&t("help-close")));
    assert!(screen.contains("Tab"));
    assert_eq!(app.popup.yes.width as usize, format!("[ {} ]", t("help-close")).chars().count());
    for (w, h) in [(1, 1), (5, 3), (20, 2), (40, 6), (100, 4)] {
        let mut terminal = Terminal::new(TestBackend::new(w, h)).unwrap();
        terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    }
    // In a short window the content scrolls and the close button stays on the last row.
    let mut terminal = Terminal::new(TestBackend::new(100, 12)).unwrap();
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    let help = app.help.as_ref().unwrap();
    assert!(help.total > help.height && help.height > 0);
    assert_eq!(app.popup.yes.y, app.popup.outer.bottom() - 2);
}

#[test]
fn the_scrollbar_state_is_only_there_when_there_is_more_than_fits() {
    let state = |position| ScrollbarState::new(11).viewport_content_length(10).position(position);
    // 20 lines in 10 rows: 11 positions; at the start, in the middle and at the end.
    assert_eq!(scrollbar_state(20, 10, 0), Some(state(0)));
    assert_eq!(scrollbar_state(20, 10, 5), Some(state(5)));
    assert_eq!(scrollbar_state(20, 10, 10), Some(state(10)));
    assert_eq!(scrollbar_state(20, 10, 99), Some(state(10))); // past the end sticks to it
    assert_eq!(scrollbar_state(10, 10, 0), None); // everything is visible
    assert_eq!(scrollbar_state(3, 10, 0), None);
    assert_eq!(scrollbar_state(0, 10, 0), None);
    assert_eq!(scrollbar_state(5, 0, 0), None);
}

#[test]
fn the_help_window_has_a_bar_that_the_wheel_and_the_mouse_move() {
    use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let mut app = App::default();
    app.mouse_capture = true;
    app.on_snapshot(Ok(snapshot()));
    app.on_key(KeyCode::Char('h'), KeyModifiers::NONE);
    let mut terminal = Terminal::new(TestBackend::new(100, 12)).unwrap();
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    let bar = app.popup.bar;
    assert!(bar.total > bar.visible && bar.area.height > 1, "{bar:?}");
    // The bar is on the border: the Close button and the text are untouched.
    assert!(!bar.area.intersects(app.popup.yes));
    let buffer = terminal.backend().buffer().clone();
    assert_eq!(buffer[(bar.area.x, bar.area.y)].symbol(), "║"); // the thumb starts at the top
    assert_eq!(buffer[(bar.area.x, bar.area.bottom() - 1)].symbol(), "│");
    let mut mouse = |app: &mut App, kind, row| {
        app.on_mouse(MouseEvent { kind, column: bar.area.x, row, modifiers: KeyModifiers::NONE }, Instant::now());
        terminal.draw(|frame| draw(app, frame)).unwrap();
    };
    mouse(&mut app, MouseEventKind::ScrollDown, bar.area.y);
    assert_eq!(app.help.as_ref().unwrap().scroll, 3);
    // A click at the bottom of the track goes to the end; a drag back up to the start.
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), bar.area.bottom() - 1);
    let help = app.help.as_ref().expect("a click on the bar does not close the help");
    assert_eq!(help.scroll, help.total - help.height);
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), bar.area.y);
    assert_eq!(app.help.as_ref().unwrap().scroll, 0);
    mouse(&mut app, MouseEventKind::Up(MouseButton::Left), bar.area.y);
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), bar.area.bottom() - 1);
    assert_eq!(app.help.as_ref().unwrap().scroll, 0); // released: the drag does nothing
    // A tall window needs no bar.
    let mut tall = Terminal::new(TestBackend::new(100, 120)).unwrap();
    tall.draw(|frame| draw(&mut app, frame)).unwrap();
    assert_eq!(app.popup.bar, Bar::default());
}

#[test]
fn the_table_and_the_panel_bars_follow_their_position_and_the_mouse() {
    use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let mut app = App::default();
    app.mouse_capture = true;
    app.on_snapshot(Ok(snapshot()));
    // A low window: fewer rows than containers.
    let mut terminal = Terminal::new(TestBackend::new(100, 7)).unwrap();
    app.on_key(ratatui::crossterm::event::KeyCode::Char('\\'), KeyModifiers::NONE); // hide the panel
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    let bar = app.hits.table_bar;
    assert!(bar.total > bar.visible, "{bar:?} {}", app.items().len());
    assert_eq!(bar.area.x, app.hits.table.right()); // on the border, beside the data rows
    assert_eq!(bar.area.y, app.hits.table.y + 1);
    let at = |column, row, kind| MouseEvent { kind, column, row, modifiers: KeyModifiers::NONE };
    app.on_mouse(at(bar.area.x, bar.area.bottom() - 1, MouseEventKind::Down(MouseButton::Left)), Instant::now());
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    assert_eq!(app.view().table.offset(), bar.total - bar.visible);
    app.on_mouse(at(bar.area.x, bar.area.y, MouseEventKind::Drag(MouseButton::Left)), Instant::now());
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    assert_eq!(app.view().table.offset(), 0);
    // Everything fits in a tall window: no bar.
    let mut tall = Terminal::new(TestBackend::new(100, 60)).unwrap();
    tall.draw(|frame| draw(&mut app, frame)).unwrap();
    assert_eq!(app.hits.table_bar, Bar::default());
}

#[test]
fn the_detail_bar_scrolls_long_text_and_is_plain_without_color() {
    use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let mut app = logs_app(false);
    let lines: String = (0..200).map(|i| format!("line {i}\n")).collect();
    app.on_detail(
        &app.detail.key.clone().unwrap(),
        crate::app::DetailEvent::Log { stderr: false, bytes: lines.into() },
    );
    app.mouse_capture = true;
    let mut terminal = Terminal::new(TestBackend::new(100, 30)).unwrap();
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    let bar = app.hits.detail_bar;
    assert!(bar.total > bar.visible, "{bar:?}");
    let buffer = terminal.backend().buffer().clone();
    // Following the end: the thumb is at the bottom, drawn with symbols only.
    assert_eq!(buffer[(bar.area.x, bar.area.bottom() - 1)].symbol(), "║");
    assert!(buffer.content.iter().all(|c| c.fg == Color::Reset && c.bg == Color::Reset));
    let event = |row| MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: bar.area.x,
        row,
        modifiers: KeyModifiers::NONE,
    };
    app.on_mouse(event(bar.area.y), Instant::now());
    terminal.draw(|frame| draw(&mut app, frame)).unwrap();
    assert_eq!(app.detail.scroll.position(bar.total, bar.visible), 0);
    assert!(!app.detail.scroll.follow);
    assert_eq!(terminal.backend().buffer()[(bar.area.x, bar.area.y)].symbol(), "║");
}

#[test]
fn the_subview_tabs_show_their_key_in_brackets() {
    use crate::detail::Subview;
    assert_eq!(subview_label(0, Subview::Inspect), format!("[6] {}", crate::i18n::t(Subview::Inspect.title_key())));
    assert_eq!(subview_label(1, Subview::Logs), format!("[7] {}", crate::i18n::t(Subview::Logs.title_key())));
}

#[test]
fn hidden_columns_leave_the_header_and_the_rows_and_a_fixed_width_is_drawn() {
    use ratatui::crossterm::event::{KeyCode, KeyModifiers};
    let mut app = App::default();
    app.on_snapshot(Ok(snapshot()));
    let (image, ports) = (t("col-image"), t("col-ports"));
    let before = screen_text(&drawn(&mut app));
    assert!(before.contains(&image) && before.contains(&ports), "{before}");
    // The menu hides the image (column 2) and the ports (column 4); the others keep their place and their sorting.
    app.on_key(KeyCode::Char('H'), KeyModifiers::NONE);
    for (down, toggle) in [(2, true), (2, true)] {
        for _ in 0..down {
            app.on_key(KeyCode::Down, KeyModifiers::NONE);
        }
        if toggle {
            app.on_key(KeyCode::Enter, KeyModifiers::NONE);
        }
    }
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    let after = drawn(&mut app);
    let text = screen_text(&after);
    assert!(!text.contains(&image) && !text.contains(&ports) && text.contains(&t("col-name")), "{text}");
    assert_eq!(app.hits.column_ids.first(), Some(&0));
    assert!(!app.hits.column_ids.contains(&2) && !app.hits.column_ids.contains(&4));
    // A width the user fixed is the width the header cell is drawn with.
    let width = app.hits.column_rect(1).map(|r| r.width).unwrap();
    app.on_key(KeyCode::Char('H'), KeyModifiers::NONE);
    app.on_key(KeyCode::Down, KeyModifiers::NONE);
    app.on_key(KeyCode::Right, KeyModifiers::NONE);
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    drawn(&mut app);
    assert_eq!(app.hits.column_rect(1).map(|r| r.width), Some(width + crate::columns::STEP));
}

#[test]
fn the_processes_are_drawn_as_a_table_and_the_header_and_rows_are_clickable() {
    use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let mut app = App::default();
    app.on_snapshot(Ok(snapshot()));
    while app.subview() != Subview::Processes {
        press(&mut app, 'd');
    }
    app.take_detail_request();
    let key = app.detail.key.clone().unwrap();
    let row = |pid: &str, cmd: &str| vec![pid.to_owned(), cmd.to_owned()];
    app.on_detail(
        &key,
        crate::app::DetailEvent::Table {
            titles: vec!["PID".into(), "COMMAND".into()],
            rows: vec![row("10", "nginx"), row("9", "sh -c x")],
        },
    );
    let screen = screen_text(&drawn(&mut app));
    assert!(screen.contains("PID") && screen.contains("COMMAND") && screen.contains("sh -c x"), "{screen}");
    assert_eq!(app.hits.detail_columns.len(), 2);
    let click = |app: &mut App, x: u16, y: u16| {
        let event = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: x,
            row: y,
            modifiers: KeyModifiers::NONE,
        };
        app.on_mouse(event, Instant::now());
    };
    // A click on the PID header sorts; the title then carries the arrow.
    let header = app.hits.detail_columns[0];
    click(&mut app, header.x, header.y);
    let screen = screen_text(&drawn(&mut app));
    assert!(screen.contains(&format!("PID {SORT_ASCENDING}")), "{screen}");
    let first: Vec<String> = app.data_table().unwrap().rows().map(|r| r[0].clone()).collect();
    assert_eq!(first, ["9", "10"]);
    // A click on a row selects it.
    let rows = app.hits.detail_rows;
    click(&mut app, rows.x + 3, rows.y + 1);
    assert_eq!(app.data_table().unwrap().selected, 1);
}

#[test]
fn text_scrolls_sideways_keeping_the_styles() {
    use ratatui::style::{Color, Style};
    let red = Style::new().fg(Color::Red);
    let spans = vec![Span::raw("abc"), Span::styled("def", red), Span::raw("ghi")];
    let shown = |n| skip_columns(spans.clone(), n).iter().map(|s| (s.content.to_string(), s.style)).collect::<Vec<_>>();
    assert_eq!(shown(0).len(), 3);
    assert_eq!(shown(2), [("c".into(), Style::new()), ("def".into(), red), ("ghi".into(), Style::new())]);
    assert_eq!(shown(4), [("ef".into(), red), ("ghi".into(), Style::new())]);
    assert_eq!(shown(9), []);
    assert_eq!(shown(50), []);
    assert_eq!(skip_text("héllo", 2), "llo");
    assert_eq!(skip_text("hi", 9), "");
}

#[test]
fn the_footer_and_the_help_window_never_cut_an_entry() {
    let keys = crate::keys::Keys::default();
    let ctx = crate::help::FooterContext { selection: true, panel: true, ..Default::default() };
    let full = crate::help::footer_text(&keys, &ctx);
    let narrow = crate::help::footer_text_fit(&keys, &ctx, 60);
    assert!(narrow.chars().count() <= 60 && full.starts_with(&narrow), "{narrow}");
    assert!(narrow.contains(" | "), "more than one entry fits in 60 columns: {narrow}");
    assert_eq!(crate::help::footer_text_fit(&keys, &ctx, 10_000), full);
    // Even with no room, the help key is shown.
    assert!(!crate::help::footer_text_fit(&keys, &ctx, 3).is_empty());

    let rows = super::popup::wrap_words("one two three four", 9);
    assert_eq!(rows, ["one two", "three", "four"]);
    assert_eq!(super::popup::wrap_words("abcdefghij", 4), ["abcd", "efgh", "ij"]);
}

#[test]
fn a_menu_taller_than_the_screen_scrolls_to_keep_the_cursor_visible() {
    use super::popup::menu_first_row;
    assert_eq!(menu_first_row(0, 30, 10), 0);
    assert_eq!(menu_first_row(9, 30, 10), 0);
    assert_eq!(menu_first_row(10, 30, 10), 1);
    assert_eq!(menu_first_row(29, 30, 10), 20);
    assert_eq!(menu_first_row(3, 5, 10), 0);
    // The general menu on a small screen: every entry the cursor reaches is drawn inside the box, and clickable.
    let mut app = App::default();
    app.on_snapshot(Ok(snapshot()));
    app.on_key(ratatui::crossterm::event::KeyCode::Char('m'), ratatui::crossterm::event::KeyModifiers::NONE);
    let backend = ratatui::backend::TestBackend::new(80, 16);
    let mut terminal = ratatui::Terminal::new(backend).unwrap();
    let total = match &app.modal {
        Some(crate::actions::Modal::Main { entries, .. }) => entries.len(),
        _ => panic!("no general menu"),
    };
    assert!(total > 12, "the test needs a menu taller than the screen: {total}");
    for _ in 0..total {
        terminal.draw(|frame| draw(&mut app, frame)).unwrap();
        let Some(crate::actions::Modal::Main { cursor, .. }) = &app.modal else { panic!() };
        let row = app.popup.entries[*cursor];
        assert!(row.height == 1 && app.popup.outer.contains(row.as_position()), "entry {cursor} not shown");
        assert!(row.y < app.popup.outer.bottom() - 1, "entry {cursor} on the border");
        app.on_key(ratatui::crossterm::event::KeyCode::Down, ratatui::crossterm::event::KeyModifiers::NONE);
    }
}

#[test]
fn the_footer_entries_are_clickable_and_open_the_menu_and_the_help() {
    use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
    let mut app = App::default();
    app.on_snapshot(Ok(snapshot()));
    let buffer = drawn(&mut app);
    let zone = |app: &App, action| app.hits.footer.iter().find(|(_, a)| *a == action).map(|(r, _)| *r).unwrap();
    let menu = zone(&app, crate::keys::Action::Menu);
    assert_eq!(text_at(&buffer, menu), format!("m {}", t("key-menu")));
    let click = |app: &mut App, rect: Rect| {
        let event = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: rect.x + 1,
            row: rect.y,
            modifiers: KeyModifiers::NONE,
        };
        app.on_mouse(event, Instant::now());
    };
    click(&mut app, menu);
    assert!(matches!(app.modal, Some(crate::actions::Modal::Main { .. })), "{:?}", app.modal);
    app.modal = None;
    drawn(&mut app);
    let help = zone(&app, crate::keys::Action::Help);
    click(&mut app, help);
    assert!(app.help.is_some());
}
