//! The detail panel: subviews, size, logs, saving them, the search and the focus.

use super::*;

#[test]
fn s_saves_the_logs_of_the_panel_and_shows_the_result() {
    let mut app = logs_app();
    press(&mut app, "S");
    let (name, content) = app.take_save_logs().expect("a request to save");
    assert_eq!((name.is_empty(), content.as_str()), (false, "one\ntwo\n"));
    assert!(app.take_save_logs().is_none());
    app.on_logs_saved(Ok("/data/web.log".into()));
    assert_eq!(app.notice, Some(t_args("save-logs-done", &[("path", "/data/web.log".into())])));
    app.on_logs_saved(Err("denied".into()));
    assert_eq!(app.action_error, Some(t_args("save-logs-failed", &[("message", "denied".into())])));
}

#[test]
fn save_key_works_without_the_focus_and_the_notice_outlives_keys() {
    let mut app = logs_app();
    press(&mut app, "f"); // leave the focus
    assert!(!app.focus && app.logs_visible());
    press(&mut app, "S");
    assert!(app.take_save_logs().is_some());
    app.on_logs_saved(Ok("/data/web.log".into()));
    press(&mut app, "j");
    assert!(app.notice.as_deref().is_some_and(|n| n.contains("/data/web.log")));
    // After the delay the next key clears it.
    app.notice_until = Some(Instant::now().checked_sub(Duration::from_secs(1)).unwrap());
    press(&mut app, "j");
    assert!(app.notice.is_none());
    // Other tabs of the panel do not save.
    let mut app = tests::app();
    app.switch_tab(Kind::Containers);
    press(&mut app, "S");
    assert!(app.take_save_logs().is_none());
}

#[test]
fn saving_needs_the_logs_on_screen_and_the_menu_entry_does_the_same() {
    // Without the focus on the logs `s` still jumps to services.
    let mut app = logs_app();
    press(&mut app, "s");
    assert!(app.take_save_logs().is_none());
    // The menu entry, chosen with a click, saves too.
    let mut app = logs_app();
    press(&mut app, "x");
    let Some(Modal::Menu { entries, .. }) = &app.modal else { panic!("menu expected") };
    let last = entries.iter().position(|e| *e == MenuEntry::Action(crate::actions::Action::SaveLogs)).unwrap();
    app.popup = PopupAreas {
        entries: (0..entries.len() as u16).map(|i| Rect::new(11, 6 + i, 28, 1)).collect(),
        outer: Rect::new(10, 5, 30, 12),
        ..areas()
    };
    let row = app.popup.entries[last];
    click(&mut app, row.x + 1, row.y);
    assert!(app.modal.is_none() && app.take_save_logs().is_some());
    // Not on the logs: an error, nothing to write.
    let mut app = tests::app();
    app.switch_tab(Kind::Containers);
    app.save_logs();
    assert!(app.take_save_logs().is_none() && app.action_error == Some(t("save-logs-none")));
}

#[test]
fn the_subview_is_chosen_per_kind_and_changes_the_request() {
    let mut app = app();
    assert_eq!(app.take_detail_request(), Some(DetailRequest::Start(key_of_wanted(&app, Subview::Inspect))));
    assert_eq!(app.take_detail_request(), None); // nothing changed
    press(&mut app, "d");
    assert_eq!(app.subview(), Subview::Logs);
    assert!(matches!(app.take_detail_request(), Some(DetailRequest::Start(k)) if k.sub == Subview::Logs));
    app.on_key(KeyCode::Down, KeyModifiers::NONE); // another container: the logs restart
    assert!(matches!(app.take_detail_request(), Some(DetailRequest::Start(k)) if k.id == "w1"));
    press(&mut app, "2"); // services have their own choice, computed from the snapshot
    assert_eq!(app.subview(), Subview::Containers);
    assert_eq!(app.take_detail_request(), Some(DetailRequest::Cancel));
    assert_eq!(app.local_lines().len(), 1);
    press(&mut app, "d");
    assert_eq!(app.take_detail_request(), Some(DetailRequest::Cancel));
    assert_eq!(app.local_lines(), [t("config-none")]); // the fixture has no labels
    press(&mut app, "3"); // back to containers: the choice was kept
    assert_eq!(app.subview(), Subview::Logs);
}

#[test]
fn keys_resize_within_limits_and_hide_the_panel() {
    let mut app = app();
    assert_eq!(app.detail_ratio, RATIO_DEFAULT);
    press(&mut app, "=");
    assert_eq!(app.detail_ratio, RATIO_DEFAULT + 10);
    press(&mut app, "+");
    press(&mut app, "+");
    press(&mut app, "+");
    assert_eq!(app.detail_ratio, RATIO_MAX);
    for _ in 0..10 {
        press(&mut app, "-");
    }
    assert_eq!(app.detail_ratio, RATIO_MIN);
    press(&mut app, "\\");
    assert!(!app.detail_visible);
    press(&mut app, "=");
    assert!(app.detail_visible, "resizing shows the panel again");
}

#[test]
fn keys_resize_one_row_at_a_time_and_the_drag_follows_the_mouse() {
    let mut app = app();
    app.hits.body = Rect::new(0, 1, 80, 20); // the panel has 10 rows
    press(&mut app, "=");
    assert_eq!(app.detail_ratio, 55); // 11 rows
    press(&mut app, "-");
    press(&mut app, "-");
    assert_eq!(app.detail_ratio, 45); // 9 rows
    for _ in 0..30 {
        press(&mut app, "-");
    }
    assert_eq!(app.detail_ratio, RATIO_MIN);
    for _ in 0..30 {
        press(&mut app, "+");
    }
    assert_eq!(app.detail_ratio, RATIO_MAX);
    // The border goes to the row of the mouse, not to a multiple of 10 %.
    app.hits.divider = Rect::new(0, 11, 80, 1);
    click(&mut app, 3, 11);
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 3, 12, Instant::now());
    assert_eq!(app.detail_ratio, 45); // 9 rows
}

#[test]
fn a_hidden_panel_asks_nothing_and_resumes_when_shown() {
    let mut app = app();
    assert!(matches!(app.take_detail_request(), Some(DetailRequest::Start(_))));
    press(&mut app, "\\");
    assert_eq!(app.wanted_detail(), None);
    assert_eq!(app.take_detail_request(), Some(DetailRequest::Cancel));
    assert_eq!(app.take_detail_request(), None);
    press(&mut app, "\\");
    assert!(matches!(app.take_detail_request(), Some(DetailRequest::Start(_))));
}

#[test]
fn the_size_survives_changing_tab() {
    let mut app = app();
    press(&mut app, "=");
    press(&mut app, "\\");
    press(&mut app, "1");
    assert_eq!((app.detail_ratio, app.detail_visible), (RATIO_DEFAULT + 10, false));
}

#[test]
fn the_bottom_border_of_the_table_drags_the_proportion_too() {
    let mut app = app();
    app.hits.body = Rect::new(0, 1, 80, 20);
    app.hits.divider = Rect::new(0, 11, 80, 1);
    app.hits.table_edge = Rect::new(0, 10, 80, 1);
    click(&mut app, 3, 10);
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 3, 5, Instant::now());
    assert_eq!(app.detail_ratio, RATIO_MAX);
    mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 3, 5, Instant::now());
    // A click on the last data row (just above the border) does not start a drag.
    app.hits.table = Rect::new(1, 2, 78, 8);
    click(&mut app, 3, 9);
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 3, 20, Instant::now());
    assert_eq!(app.detail_ratio, RATIO_MAX);
}

#[test]
fn the_mouse_drags_the_border() {
    let mut app = app();
    app.hits.body = Rect::new(0, 1, 80, 20);
    app.hits.divider = Rect::new(0, 11, 80, 1);
    // Drag the border up to row 5: the panel takes 80 %.
    click(&mut app, 3, 11);
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 3, 5, Instant::now());
    assert_eq!(app.detail_ratio, RATIO_MAX);
    mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 3, 5, Instant::now());
    // Without a press on the border a drag does nothing.
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 3, 20, Instant::now());
    assert_eq!(app.detail_ratio, RATIO_MAX);
    // The footer is only text: a click on it does nothing.
    click(&mut app, 40, 29);
    assert!(app.detail_visible);
}

#[test]
fn a_remapped_key_changes_the_behavior() {
    let source = "[keys]\nquit = \"ctrl+x\"\nactions = \"F2\"\nhelp = \"F1\"\n";
    let mut app = App::with_config(crate::config::parse(source).unwrap().config);
    app.on_snapshot(Ok(snapshot()));
    // The old keys do nothing (`x` is not even the menu any more); Ctrl+C still quits.
    app.on_key(KeyCode::Char('q'), KeyModifiers::NONE);
    app.on_key(KeyCode::Char('x'), KeyModifiers::NONE);
    assert!(!app.quit && app.modal.is_none());
    app.on_key(KeyCode::F(2), KeyModifiers::NONE);
    assert!(app.modal.is_some());
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    app.on_key(KeyCode::F(1), KeyModifiers::NONE);
    assert!(app.help.is_some());
    app.on_key(KeyCode::F(1), KeyModifiers::NONE); // the same key closes it
    assert!(app.help.is_none());
    app.on_key(KeyCode::Char('x'), KeyModifiers::CONTROL);
    assert!(app.quit);
    let mut app = App::with_config(Config::default());
    app.on_key(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(app.quit);
}

#[test]
fn the_configuration_sets_the_initial_state() {
    use crate::config::{Config, LogsConfig, StatsConfig};
    let config = Config {
        hide_stopped: true,
        logs: LogsConfig { timestamps: true, tail: 10, ..Config::default().logs },
        stats: StatsConfig { history: 5, ..StatsConfig::default() },
        ..Config::default()
    };
    let app = App::with_config(config);
    assert!(app.timestamps && app.filter().hide_stopped);
    assert_eq!(app.config.stats.history, 5);
    let plain = App::with_config(Config::default());
    assert!(!plain.timestamps && !plain.filter().hide_stopped);
}

#[test]
fn timestamps_restart_only_the_logs() {
    let mut app = app();
    app.take_detail_request();
    press(&mut app, "t");
    assert_eq!(app.take_detail_request(), None); // inspect does not use them
    press(&mut app, "d");
    assert!(matches!(app.take_detail_request(), Some(DetailRequest::Start(k)) if k.timestamps));
    press(&mut app, "t");
    assert!(matches!(app.take_detail_request(), Some(DetailRequest::Start(k)) if !k.timestamps));
}

#[test]
fn late_answers_for_another_element_are_dropped() {
    let mut app = app();
    app.take_detail_request();
    let old = key_of(&app);
    app.on_key(KeyCode::Down, KeyModifiers::NONE);
    app.take_detail_request();
    app.on_detail(&old, DetailEvent::Text(vec!["old".into()]));
    assert!(matches!(app.detail.content, Content::Loading));
    let new = key_of(&app);
    app.on_detail(&new, DetailEvent::Text(vec!["new".into()]));
    assert_eq!(app.detail_total(), 1);
}

#[test]
fn logs_accumulate_and_follow_until_scrolled_up() {
    let mut app = app();
    press(&mut app, "d");
    app.take_detail_request();
    let key = key_of(&app);
    let bytes = (0..30).map(|i| format!("line {i}\n")).collect::<String>().into_bytes();
    app.on_detail(&key, DetailEvent::Log { stderr: false, bytes });
    app.detail_height = 10;
    assert_eq!(app.detail_total(), 30);
    assert!(app.detail.scroll.follow);
    app.on_key(KeyCode::PageUp, KeyModifiers::NONE);
    assert!(!app.detail.scroll.follow);
    assert_eq!(app.detail.scroll.position(30, 10), 11);
    app.on_key(KeyCode::PageDown, KeyModifiers::NONE);
    app.on_key(KeyCode::PageDown, KeyModifiers::NONE);
    assert!(app.detail.scroll.follow);
}

#[test]
fn focus_sends_the_movement_keys_to_the_panel() {
    let mut app = app();
    press(&mut app, "d");
    app.take_detail_request();
    let key = key_of(&app);
    app.on_detail(&key, DetailEvent::Log { stderr: false, bytes: "a\n".repeat(30).into_bytes() });
    app.detail_height = 10;
    press(&mut app, "f");
    press(&mut app, "k");
    assert_eq!(selected(&app), Some("c1".into())); // the table did not move
    assert!(!app.detail.scroll.follow);
    press(&mut app, "g");
    assert_eq!(app.detail.scroll.position(30, 10), 0);
    press(&mut app, "G");
    assert!(app.detail.scroll.follow);
    app.on_key(KeyCode::Esc, KeyModifiers::NONE); // leaves the focus first
    assert!(!app.focus);
    assert_eq!(app.stack.len(), 1);
    press(&mut app, "j");
    assert_eq!(selected(&app), Some("w1".into()));
}

#[test]
fn slash_searches_the_logs_only_with_the_focus_on_them() {
    let mut app = app_with_logs(&many_lines());
    press(&mut app, "f"); // focus off: `/` is the table filter
    press(&mut app, "/");
    assert!(app.editing_filter && app.search.is_none());
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    press(&mut app, "f/");
    assert!(!app.editing_filter && app.search.as_ref().is_some_and(|s| s.editing));
}

#[test]
fn typing_finds_matches_and_centers_the_first_one() {
    let mut app = app_with_logs(&many_lines());
    assert!(app.detail.scroll.follow);
    press(&mut app, "/ERROR");
    assert!(!app.detail.scroll.follow);
    assert_eq!(app.search_matches().len(), 4);
    assert_eq!(app.detail.scroll.position(40, 4), 3); // line 5 in the middle of 4 rows
    press(&mut app, "x"); // no match any more: the view stays where it was
    assert!(app.search_matches().is_empty());
    assert_eq!(app.detail.scroll.position(40, 4), 3);
    app.on_key(KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(app.search_matches().len(), 4);
    enter(&mut app);
    assert!(!app.search.as_ref().unwrap().editing);
}

#[test]
fn n_and_shift_n_walk_the_matches_in_a_circle() {
    let mut app = app_with_logs(&many_lines());
    press(&mut app, "/error");
    enter(&mut app);
    let position = |app: &App| app.detail.scroll.position(40, 4);
    assert_eq!(position(&app), 3);
    press(&mut app, "n");
    assert_eq!((app.search_current(4), position(&app)), (1, 13));
    press(&mut app, "nnn"); // wraps to the first
    assert_eq!((app.search_current(4), position(&app)), (0, 3));
    press(&mut app, "N"); // and back to the last
    assert_eq!((app.search_current(4), position(&app)), (3, 33));
    assert!(!app.detail.scroll.follow);
}

#[test]
fn search_keys_do_nothing_without_matches_and_esc_removes_it() {
    let mut app = app_with_logs("a\nb\n");
    press(&mut app, "/zzz");
    enter(&mut app);
    press(&mut app, "nN");
    assert!(app.search_matches().is_empty());
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert!(app.search.is_none());
    assert!(app.focus); // the first Esc only removes the search
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert!(!app.focus);
    // Esc while typing removes it too.
    press(&mut app, "f/ab");
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert!(app.search.is_none());
}

#[test]
fn an_active_search_keeps_the_view_from_following_the_end() {
    let mut app = app_with_logs(&many_lines());
    press(&mut app, "/error");
    enter(&mut app);
    app.on_key(KeyCode::End, KeyModifiers::NONE);
    assert!(!app.detail.scroll.follow);
    let key = app.detail.key.clone().unwrap();
    app.on_detail(&key, DetailEvent::Log { stderr: false, bytes: b"new\nlines\n".to_vec() });
    assert_eq!(app.detail.scroll.position(42, 4), 36); // did not move
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    press(&mut app, "n"); // 'n' is the networks jump again
    assert_eq!(app.view().kind, Kind::Networks);
}

#[test]
fn the_search_goes_away_with_the_panel() {
    let mut app = app_with_logs(&many_lines());
    press(&mut app, "/error");
    press(&mut app, "\n");
    enter(&mut app);
    press(&mut app, "d");
    app.take_detail_request();
    assert!(app.search.is_none());
}

#[test]
fn clicks_on_the_search_bar_and_buttons_work() {
    let mut app = app_with_logs(&many_lines());
    app.hits.search_bar = Rect::new(2, 27, 8, 1);
    app.hits.search_prev = Rect::new(14, 27, 10, 1);
    app.hits.search_next = Rect::new(27, 27, 8, 1);
    click_at(&mut app, 3, 27, Instant::now()); // no search yet: nothing
    assert!(app.search.is_none());
    press(&mut app, "/error");
    enter(&mut app);
    click_at(&mut app, 30, 27, Instant::now());
    assert_eq!(app.search_current(4), 1);
    click_at(&mut app, 15, 27, Instant::now());
    click_at(&mut app, 15, 27, Instant::now() + Duration::from_secs(1));
    assert_eq!(app.search_current(4), 3);
    click_at(&mut app, 3, 27, Instant::now());
    assert!(app.search.as_ref().unwrap().editing);
    wheel(&mut app, true, 5, 20); // the wheel keeps moving the logs
    assert!(!app.detail.scroll.follow);
}

#[test]
fn brackets_cycle_the_subviews_both_ways_in_every_kind() {
    let mut app = app();
    // Containers: four subviews.
    let mut seen = vec![app.subview()];
    for _ in 0..4 {
        press(&mut app, ".");
        seen.push(app.subview());
    }
    assert_eq!(seen, [Subview::Inspect, Subview::Logs, Subview::Stats, Subview::Processes, Subview::Inspect]);
    press(&mut app, ",");
    assert_eq!(app.subview(), Subview::Processes);
    press(&mut app, ",");
    assert_eq!(app.subview(), Subview::Stats);
    // The other kinds: images, volumes, services, networks (keys 1-5 are the tabs).
    // Services have five (the last one wraps to the first), so `{` from the first lands on the last.
    for (tab, first, second, last) in [
        ('1', Subview::Inspect, Subview::History, Subview::History),
        ('4', Subview::Inspect, Subview::Usage, Subview::Usage),
        ('2', Subview::Containers, Subview::Config, Subview::ProjectLogs),
        ('5', Subview::Inspect, Subview::Containers, Subview::Containers),
    ] {
        press(&mut app, &tab.to_string());
        assert_eq!(app.subview(), first, "tab {tab}");
        press(&mut app, ".");
        assert_eq!(app.subview(), second, "tab {tab}");
        press(&mut app, ",");
        assert_eq!(app.subview(), first, "tab {tab}");
        press(&mut app, ",");
        assert_eq!(app.subview(), last, "tab {tab} wraps backwards");
    }
    // `d` still cycles forwards.
    press(&mut app, "d");
    assert_eq!(app.subview(), Subview::Inspect);
}

#[test]
fn digits_6_to_9_pick_the_subviews_of_the_panel() {
    let mut app = app();
    press(&mut app, "8");
    assert_eq!(app.subview(), Subview::Stats);
    press(&mut app, "9");
    assert_eq!(app.subview(), Subview::Processes);
    press(&mut app, "6");
    assert_eq!(app.subview(), Subview::Inspect);
    for (tab, second) in
        [('1', Subview::History), ('4', Subview::Usage), ('2', Subview::Config), ('5', Subview::Containers)]
    {
        press(&mut app, &tab.to_string());
        press(&mut app, "7");
        assert_eq!(app.subview(), second, "tab {tab}");
        if tab != '2' {
            press(&mut app, "9"); // there is no third subview: nothing happens
            assert_eq!(app.subview(), second, "tab {tab}");
        }
    }
    // Services: logs, processes, then the project logs on the fifth key, 0.
    press(&mut app, "2");
    for (key, sub) in [("8", Subview::Logs), ("9", Subview::Processes), ("0", Subview::ProjectLogs)] {
        press(&mut app, key);
        assert_eq!(app.subview(), sub, "key {key}");
    }
    press(&mut app, "6");
    assert_eq!(app.subview(), Subview::Containers);
}

#[test]
fn the_subview_keys_can_be_remapped_and_work_with_the_logs_focused() {
    let mut app = app();
    app.config.keys = crate::keys::Keys::with_overrides([("next_view", "ctrl+n"), ("prev_view", "p")]).unwrap();
    press(&mut app, "."); // no longer bound
    assert_eq!(app.subview(), Subview::Inspect);
    app.on_key(KeyCode::Char('n'), KeyModifiers::CONTROL);
    assert_eq!(app.subview(), Subview::Logs);
    press(&mut app, "f"); // focus on the panel
    press(&mut app, "p");
    assert_eq!(app.subview(), Subview::Inspect);
    app.on_key(KeyCode::Char('n'), KeyModifiers::CONTROL);
    assert_eq!(app.subview(), Subview::Logs);
}

#[test]
fn the_wheel_on_the_panel_title_changes_the_subview() {
    let mut app = app();
    with_zones(&mut app);
    app.hits.divider = Rect::new(0, 14, 100, 1);
    wheel(&mut app, false, 50, 14);
    assert_eq!(app.subview(), Subview::Logs);
    wheel(&mut app, true, 50, 14);
    assert_eq!(app.subview(), Subview::Inspect);
    wheel(&mut app, true, 50, 14);
    assert_eq!(app.subview(), Subview::Processes);
}

#[test]
fn the_footer_names_the_neighbour_subviews() {
    let mut app = app();
    press(&mut app, ".");
    assert_eq!(app.neighbour_subviews(), Some((t("sub-inspect"), t("sub-stats"))));
    let footer = crate::help::footer_text(&app.config.keys, &app.footer_context());
    assert!(
        footer.contains(&format!(
            ",/. {}",
            t_args(
                "key-subview-to",
                &[("prev", t("sub-inspect").as_str().into()), ("next", t("sub-stats").as_str().into())]
            )
        )),
        "{footer}"
    );
}

#[test]
fn a_click_on_a_subview_changes_it() {
    let mut app = app();
    with_zones(&mut app);
    click_at(&mut app, 13, 14, Instant::now());
    assert_eq!(app.subview(), Subview::Logs);
    click_at(&mut app, 3, 14, Instant::now());
    assert_eq!(app.subview(), Subview::Inspect);
    press(&mut app, "1"); // images have no logs: the zone is stale and ignored
    click_at(&mut app, 13, 14, Instant::now());
    assert_eq!(app.subview(), Subview::Inspect);
}

#[test]
fn the_wheel_scrolls_the_panel_and_toggles_following() {
    let mut app = app();
    with_zones(&mut app);
    press(&mut app, "d");
    app.take_detail_request();
    let key = key_of(&app);
    app.on_detail(&key, DetailEvent::Log { stderr: false, bytes: "a\n".repeat(30).into_bytes() });
    app.detail_height = 10;
    assert!(app.detail.scroll.follow);
    wheel(&mut app, true, 5, 20);
    assert!(!app.detail.scroll.follow);
    assert_eq!(app.detail.scroll.position(30, 10), 17);
    assert_eq!(selected(&app), Some("c1".into())); // the table did not move
    wheel(&mut app, true, 5, 20);
    wheel(&mut app, false, 5, 20);
    assert!(!app.detail.scroll.follow); // 14 -> 17, not yet at the bottom (20)
    wheel(&mut app, false, 5, 20); // reaches the bottom
    assert!(app.detail.scroll.follow);
    for _ in 0..40 {
        wheel(&mut app, true, 5, 20); // the top is a limit
    }
    assert_eq!(app.detail.scroll.position(30, 10), 0);
    // Inspect never follows.
    press(&mut app, "d");
    press(&mut app, "d");
    press(&mut app, "d");
    wheel(&mut app, false, 5, 20);
    assert!(!app.detail.scroll.follow);
}

/// An app on the processes of the selected container, with three processes in the table and the focus on the panel.
fn processes_app() -> App {
    let mut app = app();
    app.switch_tab(Kind::Containers);
    while app.subview() != Subview::Processes {
        press(&mut app, "d");
    }
    let key = app.wanted_detail().unwrap();
    app.take_detail_request();
    let row = |pid: &str, cmd: &str| vec![pid.to_owned(), cmd.to_owned()];
    app.on_detail(
        &key,
        DetailEvent::Table {
            titles: vec!["PID".into(), "COMMAND".into()],
            rows: vec![row("10", "nginx"), row("9", "sh"), row("100", "app")],
        },
    );
    app.focus = true;
    app
}

fn pids(app: &App) -> Vec<String> {
    app.data_table().unwrap().rows().map(|r| r[0].clone()).collect()
}

#[test]
fn the_processes_are_a_table_that_keys_move_and_sort() {
    let mut app = processes_app();
    assert!(matches!(app.detail.content, Content::Table(_)));
    assert_eq!(app.detail_total(), 3);
    app.detail_height = 10;
    press(&mut app, "j");
    assert_eq!(app.data_table().unwrap().selected, 1);
    press(&mut app, "G");
    assert_eq!(app.data_table().unwrap().selected, 2);
    press(&mut app, "g");
    assert_eq!(app.data_table().unwrap().selected, 0);
    // Alt+1 sorts by the first column of the table of the panel, not the one above.
    app.on_key(KeyCode::Char('1'), KeyModifiers::ALT);
    assert_eq!(pids(&app), ["9", "10", "100"]);
    assert_eq!(app.sort(), None);
    app.on_key(KeyCode::Char('1'), KeyModifiers::ALT);
    assert_eq!(pids(&app), ["100", "10", "9"]);
    app.on_key(KeyCode::Char('0'), KeyModifiers::ALT);
    assert_eq!(pids(&app), ["10", "9", "100"]);
}

#[test]
fn a_refresh_of_the_processes_keeps_the_order_and_the_selected_one() {
    let mut app = processes_app();
    app.detail_height = 10;
    app.on_key(KeyCode::Char('1'), KeyModifiers::ALT);
    app.select_detail_row(0); // pid 9
    let key = app.detail.key.clone().unwrap();
    let row = |pid: &str| vec![pid.to_owned(), "x".into()];
    app.on_detail(
        &key,
        DetailEvent::Table { titles: vec!["PID".into(), "COMMAND".into()], rows: vec![row("50"), row("9"), row("7")] },
    );
    assert_eq!(pids(&app), ["7", "9", "50"]);
    assert_eq!(app.data_table().unwrap().selected_row().unwrap()[0], "9");
}

#[test]
fn the_selected_row_is_kept_in_view_when_the_panel_is_short() {
    let mut app = processes_app();
    app.detail_height = 2;
    press(&mut app, "G");
    assert_eq!(app.detail.scroll.position(app.detail_total(), 2), 1);
    press(&mut app, "g");
    assert_eq!(app.detail.scroll.position(app.detail_total(), 2), 0);
}

#[test]
fn a_service_reads_its_containers_and_a_project_reads_all_of_its_services() {
    let mut app = app();
    press(&mut app, "2");
    assert_eq!(app.selected_id().as_deref(), Some("shop/web"));
    let pairs = |app: &App| app.wanted_detail().unwrap().containers;
    // The containers tab needs nothing from Docker.
    assert!(pairs(&app).is_empty());
    press(&mut app, "8");
    assert_eq!(pairs(&app), [("w1".to_owned(), "web".to_owned())]);
    // Processes only come from running containers; the project logs from every service of the project.
    press(&mut app, "9");
    assert_eq!(pairs(&app), [("w1".to_owned(), "web".to_owned())]);
    press(&mut app, "0");
    assert_eq!(pairs(&app), [("w1".to_owned(), "web".to_owned()), ("k1".to_owned(), "worker".to_owned())]);
    // Logs are followed (and the panel starts as a log buffer) and the lines of every container are merged by time.
    let Some(DetailRequest::Start(key)) = app.take_detail_request() else { panic!("a task must start") };
    assert!(app.detail.scroll.follow);
    let chunk = |source: &str, text: &str| DetailEvent::SourceLog {
        source: source.to_owned(),
        stderr: false,
        bytes: text.as_bytes().to_vec(),
    };
    assert!(app.on_detail(&key, chunk("worker", "2026-12-02T10:00:02Z b\n")));
    assert!(app.on_detail(&key, chunk("web", "2026-12-02T10:00:01Z a\n")));
    assert_eq!(app.detail_total(), 2);
    let Content::Logs(buffer) = &app.detail.content else { panic!("logs expected") };
    let shown: Vec<String> = buffer.window(0, 10).into_iter().map(|l| l.text).collect();
    assert_eq!(shown, ["web | a", "worker | b"]); // the time is hidden: the timestamps option is off
    // The search works over the merged lines.
    assert!(app.logs_shown());
}

fn logs_with_stderr() -> App {
    let mut app = app_with_logs("out 1\nout 2\n");
    let key = app.detail.key.clone().unwrap();
    app.on_detail(&key, DetailEvent::Log { stderr: true, bytes: b"err 1\n".to_vec() });
    app.on_detail(&key, DetailEvent::Log { stderr: false, bytes: b"out 3\n".to_vec() });
    app
}

#[test]
fn the_stderr_key_hides_and_shows_the_stderr_lines() {
    let mut app = logs_with_stderr();
    assert_eq!(app.detail_total(), 4);
    press(&mut app, "T");
    assert!(!app.config.logs.stderr);
    assert_eq!(app.detail_total(), 3);
    let Content::Logs(buffer) = &app.detail.content else { panic!("logs expected") };
    assert!(buffer.window(0, 10).iter().all(|l| !l.stderr));
    // The hidden lines are kept: they come back, and a search skips them while they are hidden.
    press(&mut app, "/err");
    assert!(app.search_matches().is_empty());
    enter(&mut app);
    press(&mut app, "T");
    assert_eq!((app.detail_total(), app.search_matches().len()), (4, 1));
}

#[test]
fn a_new_log_buffer_follows_the_stderr_option() {
    let mut config = crate::config::Config::default();
    config.logs.stderr = false;
    let mut app = App::with_config(config);
    app.on_snapshot(Ok(crate::model::fixtures::snapshot()));
    press(&mut app, "d");
    app.take_detail_request();
    let key = app.detail.key.clone().unwrap();
    app.on_detail(&key, DetailEvent::Log { stderr: true, bytes: b"err\n".to_vec() });
    app.on_detail(&key, DetailEvent::Log { stderr: false, bytes: b"out\n".to_vec() });
    assert_eq!(app.detail_total(), 1);
}

#[test]
fn the_search_case_comes_from_the_option_and_toggles_with_the_key_and_the_mouse() {
    let mut app = app_with_logs("Error one\nerror two\n");
    press(&mut app, "/error");
    assert_eq!(app.search_matches().len(), 2);
    app.on_key(KeyCode::Char('c'), KeyModifiers::ALT); // while typing
    assert!(app.search.as_ref().unwrap().case_sensitive);
    assert_eq!(app.search_matches().len(), 1);
    enter(&mut app);
    app.on_key(KeyCode::Char('c'), KeyModifiers::ALT); // and after typing
    assert_eq!(app.search_matches().len(), 2);
    app.hits.search_case = Rect::new(60, 27, 2, 1);
    click_at(&mut app, 60, 27, Instant::now());
    assert_eq!(app.search_matches().len(), 1);
    // The option decides how a new search starts.
    let mut config = crate::config::Config::default();
    config.logs.search_case_sensitive = true;
    let mut app = App::with_config(config);
    app.on_snapshot(Ok(crate::model::fixtures::snapshot()));
    press(&mut app, "d");
    app.take_detail_request();
    press(&mut app, "f/");
    assert!(app.search.as_ref().unwrap().case_sensitive);
}

#[test]
fn the_side_arrows_and_shift_wheel_scroll_the_text_across() {
    let mut app = app_with_logs(&format!("{}\nshort\n", "x".repeat(50)));
    app.hits.detail = Rect::new(0, 14, 100, 14);
    assert_eq!(app.detail_widest(), 50);
    app.on_key(KeyCode::Right, KeyModifiers::NONE);
    assert_eq!(app.detail.scroll.column(50), 4);
    app.on_key(KeyCode::Left, KeyModifiers::NONE);
    app.on_key(KeyCode::Left, KeyModifiers::NONE);
    assert_eq!(app.detail.scroll.column(50), 0);
    let shift = |kind| MouseEvent { kind, column: 5, row: 16, modifiers: KeyModifiers::SHIFT };
    app.on_mouse(shift(MouseEventKind::ScrollDown), Instant::now());
    assert_eq!(app.detail.scroll.column(50), 8);
    app.on_mouse(shift(MouseEventKind::ScrollUp), Instant::now());
    assert_eq!(app.detail.scroll.column(50), 0);
    mouse(&mut app, MouseEventKind::ScrollRight, 5, 16, Instant::now());
    assert_eq!(app.detail.scroll.column(50), 8);
    // The vertical position did not change, and the view never goes past the widest line.
    for _ in 0..20 {
        app.on_key(KeyCode::Right, KeyModifiers::NONE);
    }
    assert_eq!(app.detail.scroll.column(50), 49);
    // Without the focus the arrows do nothing to the panel.
    press(&mut app, "f");
    let before = app.detail.scroll.column(50);
    app.on_key(KeyCode::Left, KeyModifiers::NONE);
    assert_eq!(app.detail.scroll.column(50), before);
}

#[test]
fn an_invalid_timestamp_format_warns_and_the_default_is_used() {
    let mut config = crate::config::Config::default();
    config.logs.timestamp_format = "%Q".to_owned();
    let app = App::with_config(config);
    assert!(app.notice.as_deref().is_some_and(|n| n.contains("%Q")), "{:?}", app.notice);
    assert!(App::with_config(crate::config::Config::default()).notice.is_none());
}

#[test]
fn logs_show_the_time_in_the_configured_zone() {
    let mut config = crate::config::Config::default();
    config.logs.timezone = Some("Europe/Madrid".to_owned());
    config.logs.timestamp_format = "%H:%M".to_owned();
    config.logs.timestamps = true;
    let mut app = App::with_config(config);
    app.on_snapshot(Ok(crate::model::fixtures::snapshot()));
    press(&mut app, "d");
    app.take_detail_request();
    let key = app.detail.key.clone().unwrap();
    app.on_detail(&key, DetailEvent::Log { stderr: false, bytes: b"2026-07-01T10:00:00Z hi\n".to_vec() });
    let Content::Logs(buffer) = &app.detail.content else { panic!("logs expected") };
    assert_eq!(buffer.window(0, 1)[0].text, "12:00 hi");
}

#[test]
fn the_text_that_fits_the_panel_width_does_not_move_across() {
    let mut app = app_with_logs(&format!("{}\nshort\n", "x".repeat(50)));
    app.detail_width = 60;
    for _ in 0..5 {
        app.on_key(KeyCode::Right, KeyModifiers::NONE);
    }
    assert_eq!(app.detail.scroll.column(50), 0);
    app.detail_width = 40;
    app.on_key(KeyCode::Right, KeyModifiers::NONE);
    assert!(app.detail.scroll.column(50) > 0);
}
