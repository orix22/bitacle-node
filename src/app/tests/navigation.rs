//! Moving around: tabs, Enter and the jumps, the title path, the rows, the cursor across snapshots.

use super::*;

#[test]
fn starts_on_containers_with_the_first_selected() {
    let app = app();
    assert_eq!(app.view().kind, Kind::Containers);
    assert_eq!(selected(&app), Some("c1".into())); // cache, web, worker
}

#[test]
fn enter_chain_image_container_volume_container() {
    let mut app = app();
    press(&mut app, "1"); // untagged sorts first: ccc, nginx:1, redis:7
    assert_eq!(app.items(), ids(&["ccc", "aaa", "bbb"]));
    app.on_key(KeyCode::Down, KeyModifiers::NONE);
    assert_eq!(selected(&app), Some("aaa".into()));
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(app.view().kind, Kind::Containers);
    assert_eq!(app.items(), ids(&["w1", "k1"]));
    app.on_key(KeyCode::Down, KeyModifiers::NONE); // worker
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(app.view().kind, Kind::Volumes);
    assert_eq!(app.items(), ids(&["data", "logs"]));
    assert_eq!(app.path(), "Images (nginx:1) > Containers (worker) > Volumes (2)");
    app.on_key(KeyCode::Down, KeyModifiers::NONE);
    app.on_key(KeyCode::Enter, KeyModifiers::NONE); // logs -> containers
    assert_eq!(app.items(), ids(&["k1"]));
    app.on_key(KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(selected(&app), Some("logs".into()));
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(selected(&app), Some("k1".into())); // the cursor was on worker
    app.on_key(KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(selected(&app), Some("aaa".into()));
    app.on_key(KeyCode::Backspace, KeyModifiers::NONE); // already at the root: stays
    assert_eq!(app.stack.len(), 1);
}

#[test]
fn live_subviews_of_a_stopped_container_ask_nothing_and_say_why() {
    let mut app = app();
    let id = app.selected_id().unwrap();
    let set = |app: &mut App, running: bool, paused: bool| {
        let c = app.snapshot.containers.iter_mut().find(|c| c.id == id).unwrap();
        (c.running, c.paused) = (running, paused);
    };
    set(&mut app, false, false);
    press(&mut app, "ddd"); // processes
    assert_eq!(app.subview(), Subview::Processes);
    assert_eq!(app.take_detail_request(), Some(DetailRequest::Cancel));
    assert!(matches!(&app.detail.content, Content::Text(l) if l == &vec![t("error-stopped")]));
    assert_eq!(app.take_detail_request(), None);
    // Stats says it in its own words; the logs of a stopped container are still read.
    press(&mut app, "d");
    press(&mut app, "dd");
    assert_eq!(app.subview(), Subview::Stats);
    assert_eq!(app.take_detail_request(), Some(DetailRequest::Cancel));
    assert!(matches!(&app.detail.content, Content::Text(l) if l == &vec![t("error-stopped-stats")]));
    // It starts again: the panel asks Docker as soon as the container runs.
    set(&mut app, true, false);
    assert!(matches!(app.take_detail_request(), Some(DetailRequest::Start(_))));
    set(&mut app, true, true);
    assert_eq!(app.take_detail_request(), Some(DetailRequest::Cancel));
    assert!(matches!(&app.detail.content, Content::Text(l) if l == &vec![t("error-paused")]));
}

#[test]
fn stats_subview_collects_samples_only_for_its_own_key() {
    let mut app = app();
    press(&mut app, "ddd"); // inspect -> logs -> stats -> processes
    assert_eq!(app.subview(), Subview::Processes);
    press(&mut app, "d");
    press(&mut app, "dd"); // inspect -> logs -> stats
    assert_eq!(app.subview(), Subview::Stats);
    let Some(DetailRequest::Start(key)) = app.take_detail_request() else { panic!("stats must be asked") };
    assert_eq!(key.sub, Subview::Stats);
    assert!(matches!(app.detail.content, Content::Stats(_)));
    app.on_detail(&key, DetailEvent::Sample(Sample { memory: 7, ..Default::default() }));
    let other = DetailKey { id: "other".into(), ..key.clone() };
    app.on_detail(&other, DetailEvent::Sample(Sample { memory: 9, ..Default::default() }));
    let Content::Stats(history) = &app.detail.content else { panic!("stats expected") };
    assert_eq!(history.memory_series(), [7]);
    // Leaving the subview cancels the stream (the task is aborted by the main loop).
    press(&mut app, "ddd");
    assert!(matches!(app.take_detail_request(), Some(DetailRequest::Start(_))));
    assert!(!matches!(app.detail.content, Content::Stats(_)));
}

#[test]
fn letters_jump_to_a_related_kind() {
    let mut app = app();
    app.on_key(KeyCode::Down, KeyModifiers::NONE); // web
    press(&mut app, "v");
    assert_eq!(app.view().kind, Kind::Volumes);
    assert_eq!(app.items(), ids(&["data"]));
    press(&mut app, "i");
    assert_eq!(app.items(), ids(&["aaa"]));
    press(&mut app, "s"); // image -> services
    assert_eq!(app.items(), ids(&["shop/web", "shop/worker"]));
    press(&mut app, "s"); // same kind: ignored
    assert_eq!(app.stack.len(), 4);
    press(&mut app, "c");
    assert_eq!(app.items(), ids(&["w1"]));
}

#[test]
fn a_jump_without_related_elements_warns_and_a_jump_shows_in_the_path() {
    let mut app = app();
    assert_eq!(selected(&app), Some("c1".into())); // cache: not part of any service
    press(&mut app, "s");
    assert_eq!(app.stack.len(), 1);
    assert_eq!(app.view().kind, Kind::Containers);
    let Some(Modal::Alert(text)) = app.modal.clone() else { panic!("a warning dialog") };
    assert!(text.contains("cache"), "{text}");
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert!(app.modal.is_none());
    app.on_key(KeyCode::Down, KeyModifiers::NONE); // web
    press(&mut app, "i");
    assert!(app.notice.is_none());
    assert!(app.path().starts_with("Containers (web) > Images"), "{}", app.path());
    assert_eq!(app.path_segments()[0].1, 1); // clicking the scoped name goes back
}

#[test]
fn tabs_clear_the_path() {
    let mut app = app();
    app.on_key(KeyCode::Down, KeyModifiers::NONE); // web: cache has no volumes to jump to
    press(&mut app, "v");
    assert_eq!(app.stack.len(), 2);
    press(&mut app, "2");
    assert_eq!(app.stack.len(), 1);
    assert_eq!(app.view().kind, Kind::Services);
    press(&mut app, "3");
    assert_eq!(app.view().kind, Kind::Containers);
    press(&mut app, "5");
    assert_eq!(app.view().kind, Kind::Networks);
}

#[test]
fn enter_on_element_without_related_warns_and_stays() {
    let mut app = app();
    press(&mut app, "1");
    let mut snap = snapshot();
    snap.containers.clear();
    app.on_snapshot(Ok(snap));
    let depth = app.stack.len();
    enter(&mut app);
    assert_eq!(app.stack.len(), depth);
    assert_eq!(app.modal, Some(Modal::Alert(t("enter-no-containers"))));
    assert!(app.notice.is_none());
    // A stray key leaves the warning; Enter closes it.
    app.on_key(KeyCode::Char('x'), KeyModifiers::NONE);
    assert!(app.modal.is_some());
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert!(app.modal.is_none());
}

#[test]
fn enter_on_container_without_volumes_warns() {
    let mut app = app();
    let mut snap = snapshot();
    for c in &mut snap.containers {
        c.volumes.clear();
    }
    app.on_snapshot(Ok(snap));
    let depth = app.stack.len();
    assert_eq!(app.view().kind, Kind::Containers);
    enter(&mut app);
    assert_eq!(app.stack.len(), depth);
    assert_eq!(app.modal, Some(Modal::Alert(t("enter-no-volumes"))));
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert!(app.modal.is_none());
}

#[test]
fn enter_without_data_does_nothing() {
    let mut app = App::default();
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    press(&mut app, "viscg");
    assert_eq!(app.stack.len(), 1);
    assert_eq!(selected(&app), None);
}

#[test]
fn quit_keys() {
    let mut app = app();
    app.on_key(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(app.quit);
    let mut app = self::app();
    press(&mut app, "q");
    assert!(app.quit);
}

#[test]
fn every_view_of_the_path_keeps_its_cursor_on_the_same_id() {
    let mut app = app();
    press(&mut app, "1");
    press(&mut app, "G"); // bbb redis:7
    press(&mut app, "c"); // containers of redis: cache
    assert_eq!(selected(&app), Some("c1".into()));
    // A new snapshot where a container and an image appear before the selected ones.
    let mut next = snapshot();
    next.images.insert(0, crate::model::Image { id: "000".into(), ..Default::default() });
    let mut extra = next.containers[0].clone();
    extra.id = "a0".into();
    extra.name = "aaa-first".into();
    extra.image_id = "bbb".into();
    next.containers.insert(0, extra);
    app.on_snapshot(Ok(next));
    assert_eq!(app.items(), ids(&["a0", "c1"]));
    assert_eq!(selected(&app), Some("c1".into()));
    app.on_key(KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(selected(&app), Some("bbb".into()));
}

#[test]
fn select_last_before_a_render_still_means_the_last_element() {
    let mut table = TableState::default();
    table.select(Some(0));
    table.select_last(); // usize::MAX until rendered
    reselect(&mut table, &ids(&["a", "b"]), &ids(&["a", "b", "z"]));
    assert_eq!(table.selected(), Some(1));
}

#[test]
fn selection_keeps_its_position_when_the_element_is_gone() {
    let mut table = TableState::default();
    table.select(Some(1));
    reselect(&mut table, &ids(&["a", "b", "c"]), &ids(&["a", "c"]));
    assert_eq!(table.selected(), Some(1));
    reselect(&mut table, &ids(&["a", "c"]), &ids(&["a"]));
    assert_eq!(table.selected(), Some(0));
    reselect(&mut table, &ids(&["a"]), &[]);
    assert_eq!(table.selected(), None);
}

#[test]
fn an_error_is_shown_and_the_last_data_is_kept() {
    let mut app = app();
    app.on_snapshot(Err(anyhow!("boom")));
    assert_eq!(app.error.as_deref(), Some("boom"));
    assert_eq!(app.items().len(), 3);
    assert_eq!(selected(&app), Some("c1".into()));
    app.on_snapshot(Ok(snapshot()));
    assert_eq!(app.error, None);
}

#[test]
fn a_click_on_a_tab_opens_it_and_clears_the_path() {
    let mut app = app();
    with_zones(&mut app);
    press(&mut app, "v");
    app.on_key(KeyCode::Enter, KeyModifiers::NONE); // closes the «no related volumes» warning
    for (column, kind) in [(3, Kind::Images), (10, Kind::Services), (21, Kind::Containers), (40, Kind::Volumes)] {
        click_at(&mut app, column, 0, Instant::now());
        assert_eq!((app.view().kind, app.stack.len()), (kind, 1));
    }
    click_at(&mut app, 19, 0, Instant::now()); // the divider: nothing
    assert_eq!(app.view().kind, Kind::Volumes);
    click_at(&mut app, 45, 0, Instant::now());
    assert_eq!((app.view().kind, app.stack.len()), (Kind::Networks, 1));
    assert_eq!(app.items(), ids(&["n2", "n3", "n1"]));
}

#[test]
fn networks_are_navigated_like_the_other_tabs() {
    let mut app = app();
    press(&mut app, "5");
    assert_eq!(app.subviews(), [Subview::Inspect, Subview::Containers]);
    press(&mut app, "jj"); // shopnet
    assert_eq!(selected(&app), Some("n1".into()));
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!((app.view().kind, app.items()), (Kind::Containers, ids(&["w1", "k1"])));
    assert_eq!(app.path(), "Networks (shopnet) > Containers (2)");
    press(&mut app, "n"); // container -> its networks
    assert_eq!(app.items(), ids(&["n1"]));
    app.on_key(KeyCode::Backspace, KeyModifiers::NONE);
    app.on_key(KeyCode::Backspace, KeyModifiers::NONE);
    assert_eq!(app.stack.len(), 1);
    // The menu of a predefined network cannot remove it; the one of a created network offers removing it.
    press(&mut app, "g");
    press(&mut app, "x");
    let Some(Modal::Menu { entries, .. }) = &app.modal else { panic!("menu expected") };
    assert!(!entries.iter().any(|e| matches!(e, MenuEntry::Action(_)))); // bridge
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    press(&mut app, "jj");
    press(&mut app, "x");
    assert_eq!(modal_kind(&app), Some("menu"));
    choose_entry(&mut app, &MenuEntry::Action(crate::actions::Action::Remove));
    let Some(Modal::Confirm { impact, .. }) = &app.modal else { panic!("confirmation expected") };
    assert_eq!(impact.containers, ["web", "worker"]);
}

#[test]
fn the_containers_of_a_network_are_listed_in_its_subview() {
    let mut app = app();
    press(&mut app, "5");
    press(&mut app, "jj");
    press(&mut app, "d");
    assert_eq!(app.subview(), Subview::Containers);
    assert_eq!(app.take_detail_request(), Some(DetailRequest::Cancel)); // nothing to ask Docker
    assert_eq!(app.local_lines().len(), 2);
    // The fixture says «Up 1 hour»: the subview must not repeat Docker's English text.
    assert!(app.local_lines().iter().all(|l| !l.contains("Up ") && !l.contains("hour")), "{:?}", app.local_lines());
}

#[test]
fn a_click_selects_the_row_under_it() {
    let mut app = app();
    with_zones(&mut app);
    click_at(&mut app, 5, 5, Instant::now()); // third row (rows start on screen row 3)
    assert_eq!(selected(&app), Some("k1".into()));
    click_at(&mut app, 5, 3, Instant::now()); // first row
    assert_eq!(selected(&app), Some("c1".into()));
    click_at(&mut app, 5, 2, Instant::now()); // header: nothing
    assert_eq!(selected(&app), Some("c1".into()));
    click_at(&mut app, 5, 9, Instant::now()); // below the last element
    assert_eq!(selected(&app), Some("c1".into()));
    click_at(&mut app, 0, 5, Instant::now()); // on the border
    click_at(&mut app, 50, 20, Instant::now()); // in the panel, on no subview
    assert_eq!(selected(&app), Some("c1".into()));
}

#[test]
fn a_scrolled_table_maps_rows_with_its_offset() {
    let mut app = app();
    with_zones(&mut app);
    *app.view_mut().table.offset_mut() = 1;
    click_at(&mut app, 5, 3, Instant::now()); // first visible row is the second element
    assert_eq!(selected(&app), Some("w1".into()));
    click_at(&mut app, 5, 4, Instant::now());
    assert_eq!(selected(&app), Some("k1".into()));
    click_at(&mut app, 5, 5, Instant::now()); // past the end
    assert_eq!(selected(&app), Some("k1".into()));
}

#[test]
fn a_double_click_does_what_enter_does() {
    let mut app = app();
    with_zones(&mut app);
    let t0 = Instant::now();
    let ms = Duration::from_millis;
    click_at(&mut app, 5, 4, t0);
    click_at(&mut app, 5, 4, t0 + ms(300));
    assert_eq!((app.view().kind, app.stack.len()), (Kind::Volumes, 2)); // container -> volumes
    app.back();
    // Too slow, or on another row: only selects.
    click_at(&mut app, 5, 4, t0 + ms(1000));
    click_at(&mut app, 5, 4, t0 + ms(1401));
    assert_eq!(app.stack.len(), 1);
    click_at(&mut app, 5, 3, t0 + ms(1500));
    assert_eq!((app.stack.len(), selected(&app)), (1, Some("c1".into())));
    // A key between the two clicks breaks the pair.
    click_at(&mut app, 5, 3, t0 + ms(2000));
    press(&mut app, "j");
    click_at(&mut app, 5, 3, t0 + ms(2100));
    assert_eq!(app.stack.len(), 1);
    // Two clicks on the header are not a double click on anything.
    click_at(&mut app, 5, 2, t0 + ms(2800));
    click_at(&mut app, 5, 2, t0 + ms(2850));
    assert_eq!(app.stack.len(), 1);
}

#[test]
fn the_wheel_moves_the_selection_and_stops_at_the_limits() {
    let mut app = app();
    with_zones(&mut app);
    wheel(&mut app, true, 5, 5); // already on the first
    assert_eq!(selected(&app), Some("c1".into()));
    wheel(&mut app, false, 5, 5);
    wheel(&mut app, false, 5, 5);
    wheel(&mut app, false, 5, 5); // the last one is 3rd
    assert_eq!(selected(&app), Some("k1".into()));
    wheel(&mut app, true, 5, 5);
    assert_eq!(selected(&app), Some("w1".into()));
    wheel(&mut app, false, 5, 0); // over the tabs: nothing
    assert_eq!(selected(&app), Some("w1".into()));
    let mut empty = App::default();
    with_zones(&mut empty);
    wheel(&mut empty, false, 5, 5);
    assert_eq!(selected(&empty), None);
}

#[test]
fn a_click_on_a_path_piece_goes_back_to_it() {
    let mut app = app();
    with_zones(&mut app);
    press(&mut app, "1");
    app.on_key(KeyCode::Down, KeyModifiers::NONE);
    app.on_key(KeyCode::Enter, KeyModifiers::NONE); // Images > nginx:1 > Containers
    app.on_key(KeyCode::Down, KeyModifiers::NONE);
    app.on_key(KeyCode::Enter, KeyModifiers::NONE); // ... > worker > Volumes
    assert_eq!(app.stack.len(), 3);
    click_at(&mut app, 26, 1, Instant::now()); // the last piece is the view already shown
    assert_eq!(app.stack.len(), 2); // (the zones say "go to 2": it is the kind of view 2 in this layout)
    click_at(&mut app, 4, 1, Instant::now()); // the tab
    assert_eq!((app.stack.len(), app.view().kind), (1, Kind::Images));
    assert_eq!(selected(&app), Some("aaa".into())); // where it was
    click_at(&mut app, 4, 1, Instant::now()); // already there
    assert_eq!(app.stack.len(), 1);
}

#[test]
fn the_own_container_is_hidden_unless_show_self_is_on() {
    let mut app = App { self_id: Some("w1".into()), ..App::default() };
    app.on_snapshot(Ok(snapshot()));
    assert!(!app.snapshot.containers.iter().any(|c| c.id == "w1"));
    assert!(app.snapshot.containers.iter().any(|c| c.id == "c1"));
    app.config.show_self = true;
    app.on_snapshot(Ok(snapshot()));
    assert!(app.snapshot.containers.iter().any(|c| c.id == "w1"));
    // Outside a container nothing is hidden.
    let mut outside = App::default();
    outside.on_snapshot(Ok(snapshot()));
    assert_eq!(outside.snapshot.containers.len(), snapshot().containers.len());
}

#[test]
fn ctrl_and_a_movement_key_move_ten_rows_in_a_table() {
    let mut app = app();
    assert_eq!(selected(&app), Some("c1".into()));
    app.on_key(KeyCode::Down, KeyModifiers::CONTROL);
    // Only three rows: the cursor stops at the last one.
    assert_eq!(selected(&app), app.items().last().cloned());
    app.on_key(KeyCode::Char('k'), KeyModifiers::CONTROL);
    assert_eq!(selected(&app), Some("c1".into()));
}

#[test]
fn ctrl_and_a_movement_key_scroll_ten_lines_in_the_logs() {
    let mut app = app_with_logs(&many_lines());
    let top = app.detail.scroll.position(40, 4);
    app.on_key(KeyCode::Up, KeyModifiers::CONTROL);
    let after_up = app.detail.scroll.position(40, 4);
    assert_eq!(top - after_up, 10);
    app.on_key(KeyCode::Char('j'), KeyModifiers::CONTROL);
    assert_eq!(app.detail.scroll.position(40, 4), top);
}

#[test]
fn the_redraw_key_clears_the_screen() {
    let mut app = app();
    app.redraw = false;
    app.on_key(KeyCode::Char('l'), KeyModifiers::CONTROL);
    assert!(app.clear_screen && app.redraw);
}

#[test]
fn tab_and_shift_tab_change_the_active_panel_not_the_top_tab() {
    let mut app = app();
    let kind = app.view().kind;
    assert!(!app.focus);
    app.on_key(KeyCode::Tab, KeyModifiers::NONE);
    assert!(app.focus);
    app.on_key(KeyCode::BackTab, KeyModifiers::NONE);
    assert!(!app.focus);
    press(&mut app, "f");
    assert!(app.focus);
    assert_eq!(app.view().kind, kind);
}

#[test]
fn angle_brackets_step_through_the_tabs_and_wrap_around() {
    let mut app = app();
    press(&mut app, "1");
    assert_eq!(app.view().kind, Kind::Images);
    press(&mut app, "[");
    assert_eq!(app.view().kind, Kind::Networks);
    press(&mut app, "]");
    assert_eq!(app.view().kind, Kind::Images);
    press(&mut app, "]]");
    assert_eq!(app.view().kind, Kind::Containers);
}

#[test]
fn comma_and_period_step_through_the_subviews() {
    let mut app = app();
    press(&mut app, "3");
    let first = app.subview();
    press(&mut app, ".");
    assert_ne!(app.subview(), first);
    press(&mut app, ",");
    assert_eq!(app.subview(), first);
}

#[test]
fn characters_typed_with_altgr_go_into_the_filter() {
    let mut app = app();
    press(&mut app, "/");
    app.on_key(KeyCode::Char('['), KeyModifiers::CONTROL | KeyModifiers::ALT);
    app.on_key(KeyCode::Char('@'), KeyModifiers::CONTROL | KeyModifiers::ALT);
    assert_eq!(app.filter().text, "[@");
}

#[test]
fn n_jumps_to_the_networks_from_the_table_even_with_a_log_search() {
    let mut app = app();
    app.search = Some(crate::app::LogSearch::default());
    app.focus = false;
    press(&mut app, "n");
    assert_eq!(app.view().kind, Kind::Networks);
}
