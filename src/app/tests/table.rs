//! The table: statistics columns, the filter, labels, the mouse capture and the order.

use super::*;

#[test]
fn a_table_sample_is_kept_only_for_running_containers_and_a_stop_removes_it() {
    let mut app = app();
    let running: Vec<_> = app.snapshot.containers.iter().filter(|c| c.running).cloned().collect();
    let (id, stopped) = (running[0].id.clone(), app.snapshot.containers.iter().find(|c| !c.running).cloned());
    app.on_table_sample(&id, sample(1.0, 10));
    app.on_table_sample("nobody", sample(1.0, 10));
    if let Some(stopped) = &stopped {
        app.on_table_sample(&stopped.id, sample(1.0, 10));
        assert!(!app.table_stats.contains_key(&stopped.id));
    }
    assert_eq!(app.table_stats.keys().collect::<Vec<_>>(), [&id]);
    // The next snapshot has the container stopped: its history goes away.
    let mut next = app.snapshot.clone();
    next.containers.iter_mut().filter(|c| c.id == id).for_each(|c| c.running = false);
    app.on_snapshot(Ok(next));
    assert!(app.table_stats.is_empty());
    app.on_table_sample(&id, sample(2.0, 20)); // a late sample does not bring it back
    assert!(app.table_stats.is_empty());
}

#[test]
fn stat_columns_sort_the_containers_and_the_cursor_stays() {
    let mut app = app();
    let by_name = app.items();
    let ids: Vec<String> = app.snapshot.containers.iter().map(|c| c.id.clone()).collect();
    for c in &mut app.snapshot.containers {
        c.running = true;
    }
    for (n, id) in ids.iter().enumerate() {
        app.on_table_sample(id, sample(n as f64, 100 - n as u64));
    }
    app.view_mut().table.select(Some(0));
    let selected_before = selected(&app);
    alt(&mut app, '6'); // CPU ascending: the order of the ids above
    let mut expected = ids.clone();
    expected.sort_by_key(|id| ids.iter().position(|i| i == id));
    assert_eq!(app.items(), expected);
    assert_eq!(app.sort(), Some(Sort { column: 5, descending: false }));
    assert_eq!(selected(&app), selected_before);
    alt(&mut app, '6'); // descending
    expected.reverse();
    assert_eq!(app.items(), expected);
    alt(&mut app, '7'); // MEMORY ascending: the opposite of the CPU
    assert_eq!(app.items(), expected);
    alt(&mut app, '0');
    assert_eq!(app.items(), by_name);
}

#[test]
fn subscriptions_are_wanted_for_every_container_of_the_table_until_the_tab_changes() {
    let mut app = app();
    for c in &mut app.snapshot.containers {
        c.running = true;
    }
    app.hits.table = Rect::new(0, 0, 120, 10);
    assert!(app.wanted_table_stats().is_empty()); // the columns are hidden: no queries
    app.stat_columns = true;
    assert_eq!(app.wanted_table_stats().len(), app.snapshot.containers.len());
    // The option turns the whole table monitoring off.
    app.config.stats.table = false;
    assert!(app.wanted_table_stats().is_empty());
    app.config.stats.table = true;
    // Another tab cancels every query of this one.
    app.switch_tab(Kind::Images);
    assert!(app.wanted_table_stats().is_empty());
}

#[test]
fn a_sample_with_the_same_cells_does_not_ask_for_a_redraw() {
    let mut app = app();
    let id = app.snapshot.containers.iter().find(|c| c.running).expect("a running container").id.clone();
    let first = sample(1.0, 10);
    assert!(app.on_table_sample(&id, first.clone())); // the first value changes the cells
    assert!(!app.on_table_sample(&id, first)); // the same text is already on screen
    assert!(app.on_table_sample(&id, sample(2.0, 10)));
}

#[test]
fn typing_a_filter_narrows_the_table_and_esc_restores_it() {
    let mut app = app();
    type_filter(&mut app, "W");
    assert_eq!(app.items(), ids(&["w1", "k1"])); // web, worker
    assert_eq!(selected(&app), Some("w1".into())); // c1 was selected and is gone: first row
    press(&mut app, "q"); // keys are text while editing: no quit, tab or jump
    assert!(!app.quit);
    assert_eq!(app.items(), Vec::<String>::new()); // "wq": nothing, and no panic
    assert_eq!(selected(&app), None);
    app.on_key(KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(app.items(), ids(&["w1", "k1"]));
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert!(!app.editing_filter);
    assert_eq!(app.items(), ids(&["w1", "k1"])); // Enter keeps it
    app.on_key(KeyCode::Esc, KeyModifiers::NONE); // clears the filter instead of going back
    assert_eq!(app.items().len(), 3);
    assert!(!app.filter().is_active());
    type_filter(&mut app, "x");
    app.on_key(KeyCode::Esc, KeyModifiers::NONE); // Esc while typing removes it too
    assert!(!app.editing_filter);
    assert_eq!(app.items().len(), 3);
}

#[test]
fn the_selection_survives_a_filter_that_keeps_it() {
    let mut app = app();
    press(&mut app, "G"); // worker
    assert_eq!(selected(&app), Some("k1".into()));
    type_filter(&mut app, "wor");
    assert_eq!(selected(&app), Some("k1".into()));
    assert_eq!(app.view().table.selected(), Some(0));
}

#[test]
fn the_filter_is_per_kind_and_works_inside_a_scope() {
    let mut app = app();
    type_filter(&mut app, "worker");
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    press(&mut app, "2");
    assert_eq!(app.items().len(), 2); // services are not filtered
    press(&mut app, "1");
    app.on_key(KeyCode::Down, KeyModifiers::NONE);
    app.on_key(KeyCode::Enter, KeyModifiers::NONE); // nginx:1 -> its containers, still filtered by kind
    assert_eq!(app.items(), ids(&["k1"]));
    press(&mut app, "3");
    assert_eq!(app.items(), ids(&["k1"])); // the filter was kept for the tab
}

#[test]
fn e_hides_the_stopped_containers_and_services() {
    let mut app = app();
    press(&mut app, "e");
    assert_eq!(app.items(), ids(&["c1", "w1"]));
    press(&mut app, "e");
    assert_eq!(app.items().len(), 3);
    press(&mut app, "2");
    press(&mut app, "e");
    assert_eq!(app.items(), ids(&["shop/web"]));
    press(&mut app, "1");
    press(&mut app, "e"); // images have no stopped ones: ignored
    assert_eq!(app.items().len(), 3);
    // The data changes while the filter is on: the new snapshot is filtered too.
    press(&mut app, "3");
    press(&mut app, "e");
    app.on_snapshot(Ok(snapshot()));
    assert_eq!(app.items(), ids(&["c1", "w1"]));
    press(&mut app, "e"); // off
    press(&mut app, "e"); // on again, then Esc removes it
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(app.items().len(), 3);
}

#[test]
fn a_label_is_set_changed_and_removed_by_key_and_menu() {
    let mut app = app();
    press(&mut app, "3"); // containers
    let id = app.selected_id().unwrap();
    let name = app.snapshot.label(Kind::Containers, &id);
    press(&mut app, "L");
    assert!(app.editing_alias.is_some());
    press(&mut app, "db");
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(app.alias_of(Kind::Containers, &id), Some("db"));
    assert_eq!(app.state().aliases.get(&format!("containers:{name}")).map(String::as_str), Some("db"));
    // The editor starts with the current label; Esc leaves it as it was.
    press(&mut app, "L");
    assert_eq!(app.editing_alias.as_ref().unwrap().text, "db");
    press(&mut app, "x");
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(app.alias_of(Kind::Containers, &id), Some("db"));
    // The menu entry opens the same editor; an empty text removes the label.
    app.open_menu();
    let Some(Modal::Menu { entries, .. }) = &app.modal else { panic!("no menu") };
    let at = entries.iter().position(|e| *e == MenuEntry::Alias).unwrap();
    for _ in 0..at {
        app.on_key(KeyCode::Down, KeyModifiers::NONE);
    }
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert!(app.modal.is_none() && app.editing_alias.is_some());
    for _ in 0..2 {
        app.on_key(KeyCode::Backspace, KeyModifiers::NONE);
    }
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(app.alias_of(Kind::Containers, &id), None);
    assert!(app.state().aliases.is_empty());
}

#[test]
fn a_label_survives_the_element_and_the_saved_state() {
    let mut app = app();
    app.aliases.insert("containers:gone".into(), "kept".into());
    app.on_snapshot(Ok(Snapshot::default()));
    assert_eq!(app.state().aliases.len(), 1);
    let mut other = App::default();
    other.apply_state(&crate::state::State::parse(&app.state().render()).unwrap());
    assert_eq!(other.aliases.get("containers:gone").map(String::as_str), Some("kept"));
}

#[test]
fn the_filter_zone_starts_editing_and_a_row_click_applies_it() {
    let mut app = app();
    with_zones(&mut app);
    click_at(&mut app, 5, 12, Instant::now());
    assert!(app.editing_filter);
    press(&mut app, "wor");
    assert_eq!(app.items(), ids(&["k1"]));
    click_at(&mut app, 5, 3, Instant::now()); // first (only) row
    assert!(!app.editing_filter);
    assert_eq!(selected(&app), Some("k1".into()));
    assert_eq!(app.items(), ids(&["k1"])); // still applied
    click_at(&mut app, 5, 12, Instant::now());
    assert!(app.editing_filter);
    click_at(&mut app, 30, 12, Instant::now()); // outside the zone: nothing
    assert!(app.editing_filter);
}

#[test]
fn tab_changes_the_filter_field_while_typing_and_the_filter_respects_it() {
    let mut app = app();
    press(&mut app, "/");
    press(&mut app, "worker");
    assert_eq!(app.items(), ids(&["k1"]));
    app.on_key(KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(app.filter().field, FilterField::Name);
    assert!(app.editing_filter);
    app.on_key(KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(app.filter().field, FilterField::Image); // "worker" is no image
    assert!(app.items().is_empty());
    for _ in 0..3 {
        app.on_key(KeyCode::Tab, KeyModifiers::NONE);
    }
    assert_eq!(app.filter().field, FilterField::All); // wrapped around
    assert_eq!(app.items(), ids(&["k1"]));
}

#[test]
fn a_click_on_the_field_name_changes_it() {
    let mut app = app();
    with_zones(&mut app);
    app.hits.filter_field = Rect::new(16, 12, 8, 1);
    click_at(&mut app, 18, 12, Instant::now());
    assert_eq!(app.filter().field, FilterField::Name);
    assert!(app.editing_filter);
    click_at(&mut app, 18, 12, Instant::now());
    assert_eq!(app.filter().field, FilterField::Image);
}

#[test]
fn ctrl_c_still_quits_while_typing() {
    let mut app = app();
    press(&mut app, "/");
    app.on_key(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(app.quit);
}

#[test]
fn m_toggles_the_mouse_capture_and_asks_the_terminal() {
    let mut app = app();
    assert!(app.mouse_capture && app.take_terminal_command().is_none());
    press(&mut app, "M");
    assert!(!app.mouse_capture);
    assert_eq!(app.take_terminal_command(), Some(TerminalCommand::DisableMouse));
    assert!(app.take_terminal_command().is_none());
    press(&mut app, "M");
    assert!(app.mouse_capture);
    assert_eq!(app.take_terminal_command(), Some(TerminalCommand::EnableMouse));
}

#[test]
fn clicks_and_the_wheel_do_nothing_while_the_capture_is_off() {
    let mut app = app();
    with_zones(&mut app);
    press(&mut app, "M");
    let before = selected(&app);
    let now = Instant::now();
    click_at(&mut app, 25, 4, now);
    wheel(&mut app, false, 25, 4);
    click_at(&mut app, 5, 0, now); // a tab
    assert_eq!(selected(&app), before);
    assert_eq!(app.view().kind, Kind::Containers);
    press(&mut app, "M");
    click_at(&mut app, 5, 0, now);
    assert_eq!(app.view().kind, Kind::Images);
}

#[test]
fn the_initial_capture_comes_from_the_configuration() {
    let off = App::with_config(Config { mouse: false, ..Config::default() });
    assert!(!off.mouse_capture);
    assert!(App::with_config(Config::default()).mouse_capture);
}

#[test]
fn the_mouse_does_nothing_but_the_popup_while_it_is_open() {
    let mut app = app();
    with_zones(&mut app);
    app.popup = areas();
    press(&mut app, "x");
    click_at(&mut app, 3, 0, Instant::now()); // outside the popup: closes it, does not change tab
    assert_eq!((modal_kind(&app), app.view().kind), (None, Kind::Containers));
}

#[test]
fn alt_digits_sort_the_table_and_the_cursor_stays_on_its_element() {
    let mut app = app();
    assert_eq!(app.items(), ids(&["c1", "w1", "k1"])); // by name
    app.view_mut().table.select(Some(2)); // k1
    alt(&mut app, '3'); // IMAGE ascending: w1 and k1 (img-aaa) before c1
    assert_eq!(app.items(), ids(&["w1", "k1", "c1"]));
    assert_eq!(selected(&app), Some("k1".into()));
    alt(&mut app, '3'); // descending
    assert_eq!(app.items(), ids(&["c1", "w1", "k1"]));
    assert_eq!(app.sort(), Some(Sort { column: 2, descending: true }));
    assert_eq!(selected(&app), Some("k1".into()));
    alt(&mut app, '3'); // a third press goes back to the default order
    assert_eq!((app.sort(), app.items()), (None, ids(&["c1", "w1", "k1"])));
    alt(&mut app, '2');
    alt(&mut app, '0'); // 0 removes it at once
    assert_eq!(app.sort(), None);
    app.switch_tab(Kind::Volumes);
    alt(&mut app, '9'); // a column the table does not have
    assert_eq!(app.sort(), None);
    app.switch_tab(Kind::Containers);
    app.view_mut().table.select(Some(2)); // k1: a tab starts on its first row
    assert_eq!(selected(&app), Some("k1".into()));
}

#[test]
fn plain_digits_are_still_the_tabs_and_the_sort_is_per_kind() {
    let mut app = app();
    alt(&mut app, '2');
    press(&mut app, "4");
    assert_eq!((app.view().kind, app.sort()), (Kind::Volumes, None));
    press(&mut app, "3");
    assert_eq!(app.sort(), Some(Sort { column: 1, descending: false }));
}

#[test]
fn the_order_applies_after_the_scope_and_the_filter() {
    let mut app = app();
    alt(&mut app, '2');
    alt(&mut app, '2'); // NAME descending
    assert_eq!(app.items(), ids(&["k1", "w1", "c1"]));
    type_filter(&mut app, "w"); // web and worker pass; the order is kept under the filter
    assert_eq!(app.items(), ids(&["k1", "w1"]));
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    // Following an image: its containers, ordered too.
    press(&mut app, "1");
    app.view_mut().table.select(Some(1)); // aaa (nginx:1), after the untagged ccc
    press(&mut app, "c");
    assert_eq!(app.items(), ids(&["k1", "w1"]));
}

#[test]
fn a_new_snapshot_keeps_the_cursor_on_the_same_element_under_a_sort() {
    let mut app = app();
    alt(&mut app, '2');
    alt(&mut app, '2');
    app.view_mut().table.select(Some(1)); // w1
    app.on_snapshot(Ok(snapshot()));
    assert_eq!(selected(&app), Some("w1".into()));
}

#[test]
fn a_click_on_a_header_sorts_like_the_key() {
    let mut app = app();
    with_zones(&mut app);
    app.view_mut().table.select(Some(0)); // c1
    click_at(&mut app, 20, 2, Instant::now()); // column 1: NAME
    assert_eq!(app.sort(), Some(Sort { column: 1, descending: false }));
    click_at(&mut app, 20, 2, Instant::now() + Duration::from_secs(5));
    assert_eq!(app.sort(), Some(Sort { column: 1, descending: true }));
    assert_eq!(app.items(), ids(&["k1", "w1", "c1"]));
    assert_eq!(selected(&app), Some("c1".into()));
    click_at(&mut app, 20, 2, Instant::now() + Duration::from_secs(10));
    assert_eq!(app.sort(), None);
    click_at(&mut app, 3, 2, Instant::now()); // column 0
    assert_eq!(app.sort(), Some(Sort { column: 0, descending: false }));
}

#[test]
fn a_click_on_the_spacing_the_border_or_outside_does_not_sort() {
    let mut app = app();
    with_zones(&mut app);
    for (column, row) in [(13, 2), (0, 2), (66, 2), (200, 2), (20, 1)] {
        click_at(&mut app, column, row, Instant::now());
        assert_eq!(app.sort(), None, "({column}, {row})");
    }
}

#[test]
fn volume_sizes_are_wanted_only_on_the_volume_table_with_the_column_shown() {
    let mut app = app();
    assert!(!app.wants_volume_sizes());
    app.switch_tab(Kind::Volumes);
    assert!(app.wants_volume_sizes());
    app.toggle_column(2); // SIZE hidden: no df
    assert!(!app.wants_volume_sizes());
}

#[test]
fn a_df_read_fills_the_sizes_and_a_reload_keeps_them() {
    let mut app = app();
    app.switch_tab(Kind::Volumes);
    assert_eq!(app.snapshot.row(Kind::Volumes, "data")[2], "...");
    let sizes =
        HashMap::from([("data".to_owned(), VolumeSize::Bytes(4_096)), ("logs".to_owned(), VolumeSize::Unavailable)]);
    assert!(app.on_volume_sizes(&sizes));
    assert!(!app.on_volume_sizes(&sizes)); // the same answer changes nothing: no redraw
    assert_eq!(app.snapshot.row(Kind::Volumes, "data")[2], "4.096kB");
    assert_eq!(app.snapshot.row(Kind::Volumes, "logs")[2], "-");
    assert_eq!(app.snapshot.row(Kind::Volumes, "unused")[2], "...");
    // The reload brings every volume as pending: the known sizes are carried over.
    let mut next = app.snapshot.clone();
    next.volumes.iter_mut().for_each(|v| v.size = VolumeSize::Pending);
    app.on_snapshot(Ok(next));
    assert_eq!(app.snapshot.row(Kind::Volumes, "data")[2], "4.096kB");
    assert_eq!(app.snapshot.row(Kind::Volumes, "unused")[2], "...");
}
