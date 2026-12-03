//! The popups: the actions menu, confirmations, right clicks, bulk actions, web, custom commands, prune, tools and settings.

use super::*;

#[test]
fn x_opens_the_menu_only_where_there_are_actions() {
    let mut app = app();
    press(&mut app, "x");
    assert_eq!(modal_kind(&app), Some("menu"));
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(modal_kind(&app), None);
    assert_eq!(app.stack.len(), 1); // Esc closed the popup, it did not go back
    press(&mut app, "2");
    press(&mut app, "x"); // services have no actions of their own, but they can be copied
    assert_eq!(modal_kind(&app), Some("menu"));
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    let mut empty = App::default();
    press(&mut empty, "x");
    assert_eq!(modal_kind(&empty), None);
}

#[test]
fn the_popup_takes_every_key_and_nothing_runs_without_y() {
    let mut app = app();
    press(&mut app, "x");
    press(&mut app, "qvi1"); // ignored by the menu: no quit, no jump, no tab
    assert!(!app.quit);
    assert_eq!(app.view().kind, Kind::Containers);
    choose_entry(&mut app, &MenuEntry::Action(crate::actions::Action::Shell)); // shell in web
    assert_eq!(modal_kind(&app), Some("confirm"));
    assert!(app.take_action().is_none());
    press(&mut app, "n"); // `n` cancels
    assert_eq!(modal_kind(&app), None);
    assert!(app.take_action().is_none());
    press(&mut app, "x");
    choose_entry(&mut app, &MenuEntry::Action(crate::actions::Action::Shell));
    for ignored in [KeyCode::Char('y'), KeyCode::Char('Y'), KeyCode::Char(' ')] {
        app.on_key(ignored, KeyModifiers::NONE); // no longer an answer
        assert_eq!(modal_kind(&app), Some("confirm"));
    }
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(modal_kind(&app), None);
    assert!(app.take_action().is_none());
    press(&mut app, "x");
    choose_entry(&mut app, &MenuEntry::Action(crate::actions::Action::Restart));
    confirm(&mut app);
    let done = app.take_action().expect("confirmed");
    assert_eq!((done.action, done.target.id.as_str()), (actions::Action::Restart, "c1"));
    assert_eq!(modal_kind(&app), None);
    assert!(app.take_action().is_none()); // taken once
}

#[test]
fn a_destructive_confirmation_starts_on_no_so_a_stray_enter_is_safe() {
    let mut app = app();
    app.modal = Some(Modal::PruneConfirm { kind: Kind::Images, targets: vec![], bytes: None });
    assert!(app.modal.as_ref().is_some_and(Modal::destructive));
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert!(app.modal.is_none() && app.take_prune().is_none());
    // Tab moves to «Yes» and a second Tab back; focus is forgotten when the popup closes.
    app.modal = Some(Modal::Confirm {
        target: actions::Target { kind: Kind::Containers, id: "c1".into(), name: "web".into() },
        action: actions::Action::Remove,
        impact: actions::Impact::default(),
    });
    app.on_key(KeyCode::Tab, KeyModifiers::NONE);
    assert_eq!(app.confirm_focus, Some(true));
    app.on_key(KeyCode::Tab, KeyModifiers::NONE);
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert!(app.modal.is_none() && app.take_action().is_none());
    assert_eq!(app.confirm_focus, None);
}

#[test]
fn ctrl_c_quits_even_with_a_popup() {
    let mut app = app();
    press(&mut app, "x");
    app.on_key(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(app.quit);
}

#[test]
fn an_action_error_lasts_until_the_next_key() {
    let mut app = app();
    app.action_error = Some("in use".into());
    press(&mut app, "j");
    assert_eq!(app.action_error, None);
}

#[test]
fn clicks_are_converted_to_popup_targets() {
    let a = areas();
    assert_eq!(popup_click(&a, 12, 7), PopupClick::Entry(1));
    assert_eq!(popup_click(&a, 12, 11), PopupClick::Yes);
    assert_eq!(popup_click(&a, 30, 11), PopupClick::No);
    assert_eq!(popup_click(&a, 12, 9), PopupClick::Nothing);
    assert_eq!(popup_click(&a, 0, 0), PopupClick::Outside);
    assert_eq!(popup_click(&a, 40, 5), PopupClick::Outside); // the edge is outside
}

#[test]
fn b_leads_to_a_confirmation_listing_the_names_and_only_y_runs_it() {
    let mut app = app();
    press(&mut app, "b");
    assert_eq!(modal_kind(&app), Some("bulk"));
    enter(&mut app); // first group: cache has no service, so only the visible containers
    enter(&mut app); // first action: stop
    let Some(Modal::BulkConfirm { targets, .. }) = &app.modal else { panic!("confirmation expected") };
    assert_eq!(targets.len(), 2); // cache and web run, worker is stopped
    press(&mut app, "n"); // `n` (or Esc) cancels
    assert!(app.modal.is_none() && app.take_bulk().is_none());
    press(&mut app, "b");
    enter(&mut app);
    enter(&mut app);
    press(&mut app, "x"); // any other key does nothing
    assert!(app.modal.is_some() && app.take_bulk().is_none());
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert!(app.modal.is_none() && app.take_bulk().is_none());
    press(&mut app, "b");
    enter(&mut app);
    enter(&mut app);
    confirm(&mut app);
    let done = app.take_bulk().expect("confirmed");
    assert_eq!(done.targets.len(), 2);
    assert!(app.modal.is_none() && app.take_bulk().is_none());
}

#[test]
fn the_visible_group_is_exactly_what_the_filtered_table_shows() {
    let mut app = app();
    type_filter(&mut app, "web");
    enter(&mut app); // leave the filter field, keeping the filter
    let shown = app.items();
    assert_eq!(shown.len(), 1);
    press(&mut app, "b");
    let Some(Modal::BulkMenu { groups, .. }) = &app.modal else { panic!("menu expected") };
    let visible = groups.iter().find(|g| g.scope == actions::BulkScope::Visible).expect("visible group");
    let ids: Vec<String> = visible.members.iter().map(|m| m.id.clone()).collect();
    assert_eq!(ids, shown);
}

#[test]
fn b_says_why_when_there_is_nothing_to_act_on_and_any_key_closes_it() {
    let mut app = app();
    press(&mut app, "4"); // volumes
    press(&mut app, "b");
    assert_eq!(modal_kind(&app), Some("note"));
    confirm(&mut app);
    assert!(app.modal.is_none() && app.take_bulk().is_none());
}

#[test]
fn the_mouse_drives_the_bulk_menus_and_their_confirmation() {
    let mut app = app();
    app.popup = areas();
    press(&mut app, "j"); // web, of project shop
    press(&mut app, "b");
    click(&mut app, 12, 7); // second group: the project
    assert!(matches!(&app.modal, Some(Modal::BulkActions { group, .. }) if group.members.len() == 2));
    click(&mut app, 12, 6); // first action: stop
    assert_eq!(modal_kind(&app), Some("confirm"));
    click(&mut app, 30, 11); // cancel
    assert!(app.modal.is_none() && app.take_bulk().is_none());
    press(&mut app, "b");
    click(&mut app, 12, 6);
    click(&mut app, 12, 6);
    click(&mut app, 12, 11); // confirm
    assert_eq!(app.take_bulk().expect("confirmed").targets.len(), 1);
    press(&mut app, "b");
    click(&mut app, 0, 0); // outside cancels the menu
    assert!(app.modal.is_none());
}

#[test]
fn w_opens_the_only_published_port_and_warns_when_there_is_none() {
    let mut app = web_app(&[("0.0.0.0", 80, 8080), ("::", 80, 8080)]);
    press(&mut app, "w");
    assert_eq!(app.take_open().as_deref(), Some("http://localhost:8080"));
    assert!(app.modal.is_none());
    let mut app = web_app(&[]);
    press(&mut app, "w");
    assert!(app.take_open().is_none() && app.action_error.is_some());
    press(&mut app, "j"); // the warning lasts until the next key
    assert!(app.action_error.is_none());
}

#[test]
fn w_uses_the_remote_host_and_only_works_on_containers() {
    let mut app = web_app(&[("0.0.0.0", 443, 8443)]);
    app.web_host = Some("srv".into());
    press(&mut app, "w");
    assert_eq!(app.take_open().as_deref(), Some("https://srv:8443"));
    press(&mut app, "i"); // images
    press(&mut app, "w");
    assert!(app.take_open().is_none() && app.action_error.is_none());
}

#[test]
fn several_ports_open_a_menu_and_the_keyboard_picks_one() {
    let mut app = web_app(&[("0.0.0.0", 80, 8080), ("0.0.0.0", 90, 9090)]);
    press(&mut app, "w");
    assert_eq!(modal_kind(&app), Some("web"));
    assert!(app.take_open().is_none());
    press(&mut app, "j");
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert_eq!(app.take_open().as_deref(), Some("http://localhost:9090"));
    assert!(app.modal.is_none());
    press(&mut app, "w");
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert!(app.modal.is_none() && app.take_open().is_none());
}

#[test]
fn the_mouse_drives_the_web_menu_and_the_actions_menu_entry() {
    let mut app = web_app(&[("0.0.0.0", 80, 8080), ("0.0.0.0", 90, 9090)]);
    app.popup = areas();
    press(&mut app, "w");
    click(&mut app, 12, 7); // second URL
    assert_eq!(app.take_open().as_deref(), Some("http://localhost:9090"));
    press(&mut app, "w");
    click(&mut app, 0, 0); // outside: cancels
    assert!(app.modal.is_none() && app.take_open().is_none());
    // The same through the actions menu, where «open in browser» is the first entry.
    press(&mut app, "x");
    let row = entry_row(&mut app, &MenuEntry::Action(crate::actions::Action::Web));
    click(&mut app, 12, row);
    assert_eq!(modal_kind(&app), Some("web"));
    app.popup = areas();
    click(&mut app, 12, 6);
    assert_eq!(app.take_open().as_deref(), Some("http://localhost:8080"));
}

#[test]
fn a_custom_command_runs_in_the_panel_only_after_the_confirmation() {
    let mut app = custom_app(false);
    choose_custom(&mut app);
    let Some(Modal::CustomConfirm { command, .. }) = &app.modal else { panic!("confirmation expected") };
    assert_eq!(command[0], "echo");
    assert!(app.take_custom().is_none());
    press(&mut app, "n");
    assert!(app.modal.is_none() && app.take_custom().is_none());
    choose_custom(&mut app);
    confirm(&mut app);
    assert_eq!(modal_kind(&app), Some("output"));
    assert_eq!(app.take_custom().map(|c| c.command[0].clone()).as_deref(), Some("echo"));
    assert!(app.take_session().is_none());
    app.on_compose(ComposeEvent::Done(Ok(3)));
    assert!(app.action_error.as_deref().is_some_and(|e| e.contains('3')));
    assert!(app.notice.is_none());
}

#[test]
fn an_attach_custom_command_leaves_the_tui_after_the_confirmation() {
    let mut app = custom_app(true);
    choose_custom(&mut app);
    assert!(app.take_session().is_none());
    confirm(&mut app);
    assert!(app.modal.is_none() && app.take_custom().is_none());
    assert!(app.take_session().is_some());
    app.on_session_done(Ok(0));
    assert_eq!(app.notice, Some(t("custom-done")));
}

#[test]
fn a_custom_command_is_chosen_and_confirmed_with_the_mouse() {
    let mut app = custom_app(false);
    press(&mut app, "x");
    let Some(Modal::Menu { entries, .. }) = &app.modal else { panic!("menu expected") };
    // One row per entry, as the menu draws them; the custom one is the last.
    let custom_at = entries.iter().position(|e| matches!(e, MenuEntry::Custom(_))).unwrap();
    app.popup = PopupAreas {
        entries: (0..entries.len() as u16).map(|i| Rect::new(11, 6 + i, 28, 1)).collect(),
        outer: Rect::new(10, 5, 30, 40),
        ..areas()
    };
    let (actions_len, entry) = (custom_at, app.popup.entries[custom_at]);
    click(&mut app, entry.x + 1, entry.y);
    let Some(Modal::CustomConfirm { .. }) = &app.modal else { panic!("confirmation expected") };
    app.popup = areas(); // what the next draw would give for the confirmation
    let no = app.popup.no;
    click(&mut app, no.x, no.y);
    assert!(app.modal.is_none() && app.take_custom().is_none());
    press(&mut app, "x");
    app.popup = PopupAreas {
        entries: (0..=actions_len as u16).map(|i| Rect::new(11, 6 + i, 28, 1)).collect(),
        outer: Rect::new(10, 5, 30, 40),
        ..areas()
    };
    click(&mut app, entry.x + 1, entry.y);
    app.popup = areas();
    let yes = app.popup.yes;
    click(&mut app, yes.x, yes.y);
    assert_eq!(modal_kind(&app), Some("output"));
    assert!(app.take_custom().is_some());
}

#[test]
fn the_actions_menu_offers_the_web_only_with_published_ports() {
    let mut app = web_app(&[("0.0.0.0", 80, 8080)]);
    press(&mut app, "x");
    choose_entry(&mut app, &MenuEntry::Action(crate::actions::Action::Web));
    assert_eq!(app.take_open().as_deref(), Some("http://localhost:8080"));
    let mut app = web_app(&[]);
    press(&mut app, "x");
    let Some(Modal::Menu { entries, .. }) = &app.modal else { panic!("menu expected") };
    assert!(!entries.contains(&MenuEntry::Action(crate::actions::Action::Web)));
}

#[test]
fn a_right_click_on_a_row_selects_it_and_opens_the_same_menu_as_x_in_every_tab() {
    for kind in [Kind::Images, Kind::Services, Kind::Containers, Kind::Volumes, Kind::Networks] {
        let mut app = app();
        app.switch_tab(kind);
        app.hits.table = Rect::new(0, 2, 100, 10); // the header is the first row
        let last = app.items().len() - 1;
        right_click(&mut app, 20, 3 + last as u16);
        assert_eq!(app.view().table.selected(), Some(last));
        assert_eq!(app.menu_anchor, Some((20, 3 + last as u16)));
        let by_mouse = menu_entries(&app);
        app.on_key(KeyCode::Esc, KeyModifiers::NONE);
        press(&mut app, "x");
        assert_eq!(menu_entries(&app), by_mouse, "{kind:?}");
        assert_eq!(app.menu_anchor, None); // the keyboard centers it
    }
}

#[test]
fn a_container_menu_has_its_actions_and_the_extras() {
    let mut app = app();
    app.switch_tab(Kind::Containers);
    app.hits.table = Rect::new(0, 2, 100, 10);
    right_click(&mut app, 5, 3);
    let entries = menu_entries(&app);
    assert!(entries.contains(&MenuEntry::Action(crate::actions::Action::Remove)));
    assert!(entries.contains(&MenuEntry::Action(crate::actions::Action::SaveLogs)));
    assert!(entries.contains(&MenuEntry::Copy(CopyField::Id)));
    assert!(entries.iter().any(|e| matches!(e, MenuEntry::Jump(_))));
    assert!(entries.iter().any(|e| matches!(e, MenuEntry::FilterBy(..))));
}

#[test]
fn a_right_click_outside_the_rows_does_nothing() {
    let mut app = app();
    app.hits.table = Rect::new(0, 2, 100, 10);
    right_click(&mut app, 5, 2); // the header
    right_click(&mut app, 5, 0); // outside every zone
    right_click(&mut app, 5, 3 + 50); // below the last row
    assert_eq!(modal_kind(&app), None);
    assert_eq!(app.menu_anchor, None);
}

#[test]
fn a_right_click_does_not_replace_an_open_menu_confirmation_or_help() {
    let mut app = app();
    app.hits.table = Rect::new(0, 2, 100, 10);
    app.popup = areas();
    press(&mut app, "x");
    let before = app.modal.clone();
    right_click(&mut app, 0, 3); // outside the menu: the right button does not close it either
    assert_eq!(app.modal, before);
    right_click(&mut app, 12, 7); // inside the menu: it closes, nothing is chosen
    assert_eq!(modal_kind(&app), None);
    assert!(app.take_action().is_none());
    app.modal = None;
    app.help = Some(HelpState::default());
    right_click(&mut app, 5, 3);
    assert!(app.modal.is_none());
}

#[test]
fn a_click_on_an_entry_runs_it_and_clicks_outside_or_esc_close_the_menu() {
    let mut app = app();
    app.switch_tab(Kind::Containers);
    app.hits.table = Rect::new(0, 2, 100, 10);
    right_click(&mut app, 5, 3);
    let entries = menu_entries(&app);
    let at = entries.iter().position(|e| *e == MenuEntry::Copy(CopyField::Id)).unwrap();
    app.popup = PopupAreas {
        entries: (0..entries.len() as u16).map(|i| Rect::new(6, 4 + i, 28, 1)).collect(),
        outer: Rect::new(5, 3, 30, entries.len() as u16 + 2),
        ..PopupAreas::default()
    };
    click(&mut app, 7, 4 + at as u16);
    assert_eq!(modal_kind(&app), None);
    let id = app.selected_id().unwrap();
    assert_eq!(app.take_copy(), Some(crate::menu::osc52(&id)));
    // A destructive entry still asks.
    right_click(&mut app, 5, 3);
    let at = entries.iter().position(|e| *e == MenuEntry::Action(crate::actions::Action::Remove)).unwrap();
    click(&mut app, 7, 4 + at as u16);
    assert_eq!(modal_kind(&app), Some("confirm"));
    assert!(app.take_action().is_none());
    app.modal = None;
    right_click(&mut app, 5, 3);
    click(&mut app, 90, 20); // outside
    assert_eq!(modal_kind(&app), None);
    right_click(&mut app, 5, 3);
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(modal_kind(&app), None);
    // The right button inside the menu closes it.
    right_click(&mut app, 5, 3);
    right_click(&mut app, 7, 5);
    assert_eq!(modal_kind(&app), None);
}

#[test]
fn filtering_by_this_image_fills_the_filter() {
    let mut app = app();
    app.switch_tab(Kind::Containers);
    let entries = {
        press(&mut app, "x");
        menu_entries(&app)
    };
    let at = entries.iter().position(|e| matches!(e, MenuEntry::FilterBy(..))).unwrap();
    for _ in 0..at {
        press(&mut app, "j");
    }
    enter(&mut app);
    let filter = &app.filters[&Kind::Containers];
    assert_eq!(filter.field, FilterField::Image);
    assert!(!filter.text.is_empty());
}

#[test]
fn the_mouse_drives_the_menu_and_the_confirmation() {
    let mut app = app();
    app.popup = areas();
    click(&mut app, 12, 7); // no popup: nothing
    assert_eq!(modal_kind(&app), None);
    press(&mut app, "x");
    click(&mut app, 12, 9); // inside, on nothing
    assert_eq!(modal_kind(&app), Some("menu"));
    click(&mut app, 0, 0); // outside cancels
    assert_eq!(modal_kind(&app), None);
    press(&mut app, "x");
    let row = entry_row(&mut app, &MenuEntry::Action(crate::actions::Action::Restart));
    click(&mut app, 12, row);
    app.popup = areas();
    assert_eq!(modal_kind(&app), Some("confirm"));
    click(&mut app, 30, 11); // cancel button
    assert_eq!(modal_kind(&app), None);
    assert!(app.take_action().is_none());
    press(&mut app, "x");
    let row = entry_row(&mut app, &MenuEntry::Action(crate::actions::Action::Restart));
    click(&mut app, 12, row);
    app.popup = areas();
    click(&mut app, 12, 11); // confirm button
    assert!(app.take_action().is_some());
}

#[test]
fn shift_d_prunes_only_after_choosing_a_kind_and_pressing_y() {
    let mut app = app();
    press(&mut app, "D");
    assert!(matches!(app.modal, Some(Modal::CleanMenu { cursor: 0 })));
    press(&mut app, "q1"); // swallowed by the popup
    assert!(!app.quit);
    // Nothing is exited in the fixtures: «nothing to clean», and any key closes it.
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert!(matches!(app.modal, Some(Modal::PruneEmpty { .. })));
    press(&mut app, "x");
    assert!(app.modal.is_none() && app.take_prune().is_none());
    // Volumes: the unused one, and `n` (or anything but `y`) cancels.
    press(&mut app, "Djj");
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    assert!(matches!(&app.modal, Some(Modal::PruneConfirm { targets, .. }) if targets.len() == 1));
    press(&mut app, "n");
    assert!(app.modal.is_none() && app.take_prune().is_none());
    press(&mut app, "Djj");
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
    confirm(&mut app);
    let done = app.take_prune().expect("confirmed");
    assert_eq!(done.targets[0].id, "unused");
    assert!(app.modal.is_none() && app.take_prune().is_none());
}

#[test]
fn shift_d_runs_a_tool_only_after_the_confirmation_and_the_reinforced_one_asks_twice() {
    use crate::tools::CleanTool;
    let mut app = app();
    press(&mut app, "Djjjj");
    assert!(matches!(app.modal, Some(Modal::CleanMenu { cursor: 4 })));
    // The first tool, on a remote daemon: the confirmation names the host and nothing runs until yes.
    app.remote_host = Some("ssh://box".into());
    enter(&mut app);
    assert!(
        matches!(&app.modal, Some(Modal::ToolConfirm { tool: CleanTool::BuilderPrune, host: Some(h), .. }) if h == "ssh://box")
    );
    press(&mut app, "n");
    assert!(app.modal.is_none() && app.take_tool().is_none());
    press(&mut app, "Djjjj");
    enter(&mut app);
    confirm(&mut app);
    assert_eq!(app.take_tool().map(|c| c.tool), Some(CleanTool::BuilderPrune));
    // `system prune -a` (the last entry): the first yes only arms it, the second runs it.
    press(&mut app, "Djjjjjjjj");
    enter(&mut app);
    confirm(&mut app);
    assert!(matches!(app.modal, Some(Modal::ToolConfirm { armed: true, .. })) && app.take_tool().is_none());
    // The focus stays on «Yes» after the first answer: Enter gives the second.
    enter(&mut app);
    assert_eq!(app.take_tool().map(|c| c.tool), Some(CleanTool::SystemPruneAll));
    assert!(app.modal.is_none());
}

#[test]
fn the_tools_menu_is_reachable_and_chosen_with_the_mouse() {
    use crate::tools::CleanTool;
    let mut app = app();
    app.modal = Some(actions::open_clean());
    app.popup = PopupAreas {
        outer: Rect::new(10, 10, 40, 11),
        entries: (0..9).map(|i| Rect::new(11, 11 + i, 38, 1)).collect(),
        ..Default::default()
    };
    click(&mut app, 12, 17); // the seventh entry (third tool): the cache older than 24 hours
    assert!(matches!(app.modal, Some(Modal::ToolConfirm { tool: CleanTool::BuilderPruneOld, .. })));
    click(&mut app, 0, 0); // outside: cancels
    assert!(app.modal.is_none() && app.take_tool().is_none());
    // From the menu of an element too.
    press(&mut app, "x");
    let Some(Modal::Menu { entries, .. }) = &app.modal else { panic!("no menu") };
    assert!(entries.contains(&crate::menu::MenuEntry::Tools));
}

#[test]
fn a_tool_report_says_what_was_freed_and_what_failed() {
    let mut app = app();
    app.on_tool_done(&crate::tools::ToolReport { freed: 2048, failed: vec!["images: busy".into()] });
    assert!(app.notice.as_deref().unwrap().contains('2'));
    assert!(app.action_error.as_deref().unwrap().contains("images: busy"));
}

#[test]
fn o_opens_the_settings_menu_and_the_keyboard_and_the_mouse_choose_a_file() {
    use crate::editor::SettingsFile;
    let mut app = app();
    press(&mut app, "o");
    assert!(matches!(app.modal, Some(Modal::SettingsMenu { cursor: 0 })));
    press(&mut app, "j");
    enter(&mut app);
    assert!(app.modal.is_none());
    assert_eq!(app.take_settings().map(|e| e.file), Some(SettingsFile::Config));
    press(&mut app, "o");
    app.popup = PopupAreas {
        outer: Rect::new(10, 10, 30, 4),
        entries: (0..2).map(|i| Rect::new(11, 11 + i, 28, 1)).collect(),
        ..Default::default()
    };
    click(&mut app, 12, 11); // the first entry: the servers
    assert_eq!(app.take_settings().map(|e| e.file), Some(SettingsFile::Hosts));
    press(&mut app, "o");
    click(&mut app, 0, 0); // outside: closes
    assert!(app.modal.is_none() && app.take_settings().is_none());
}

#[test]
fn an_invalid_settings_file_offers_to_edit_again_or_to_discard() {
    use crate::editor::{SettingsEdit, SettingsFile};
    let mut app = app();
    let mut edit = SettingsEdit::new(SettingsFile::Config);
    edit.draft = Some("mouse = =".into());
    app.on_settings_done(edit.clone(), SettingsResult::Invalid(vec!["line 1".into()]));
    assert!(matches!(&app.modal, Some(Modal::SettingsInvalid { cursor: 0, .. })));
    enter(&mut app); // edit again: the same edit, with its draft
    assert_eq!(app.take_settings(), Some(edit.clone()));
    app.on_settings_done(edit, SettingsResult::Invalid(vec!["line 1".into()]));
    press(&mut app, "j");
    enter(&mut app); // discard: nothing to edit, nothing applied
    assert!(app.modal.is_none() && app.take_settings().is_none());
    app.on_settings_done(SettingsEdit::new(SettingsFile::Hosts), SettingsResult::NoEditor);
    assert!(matches!(app.modal, Some(Modal::ComposeNote(Unavailable::NoEditor))));
}

#[test]
fn a_saved_configuration_is_applied_without_restarting() {
    let mut app = app();
    let mut config = Config { mouse: false, ..Config::default() };
    config.stats.interval = Duration::from_secs(30);
    config.keys = crate::config::parse("[keys]\nquit = \"Q\"\n").unwrap().config.keys;
    app.apply_config(config, &["bogus".to_owned()]);
    assert!(!app.mouse_capture);
    assert!(matches!(app.take_terminal_command(), Some(TerminalCommand::DisableMouse)));
    assert_eq!(app.config.stats.interval, Duration::from_secs(30));
    assert!(app.notice.as_deref().unwrap().contains("bogus"));
    press(&mut app, "q");
    assert!(!app.quit, "the old key no longer quits");
    press(&mut app, "Q");
    assert!(app.quit);
    // A different language needs a restart, and it says so.
    let mut app = App::default();
    let config = Config { language: Some("ca".into()), ..Config::default() };
    app.apply_config(config, &[]);
    assert_eq!(app.notice, Some(t("settings-config-restart")));
    app.on_hosts_applied(2, true);
    assert!(app.notice.as_deref().unwrap().contains(&t("settings-hosts-restart")));
}

#[test]
fn the_mouse_drives_the_prune_menu_and_its_confirmation() {
    let mut app = app();
    app.on_key(KeyCode::Char('D'), KeyModifiers::NONE);
    app.popup = PopupAreas {
        outer: Rect::new(10, 10, 20, 6),
        entries: (0..4).map(|i| Rect::new(11, 11 + i, 18, 1)).collect(),
        yes: Rect::new(11, 15, 10, 1),
        no: Rect::new(22, 15, 6, 1),
        ..Default::default()
    };
    click(&mut app, 12, 13); // third entry: volumes
    assert!(matches!(app.modal, Some(Modal::PruneConfirm { kind: Kind::Volumes, .. })));
    click(&mut app, 23, 15); // «no»
    assert!(app.modal.is_none() && app.take_prune().is_none());
    app.on_key(KeyCode::Char('D'), KeyModifiers::NONE);
    click(&mut app, 12, 13);
    click(&mut app, 12, 15); // «yes»
    assert!(app.take_prune().is_some());
    app.on_key(KeyCode::Char('D'), KeyModifiers::NONE);
    click(&mut app, 12, 11); // containers: empty
    assert!(matches!(app.modal, Some(Modal::PruneEmpty { .. })));
    click(&mut app, 0, 0);
    assert!(app.modal.is_none());
}

#[test]
fn an_alert_closes_with_its_button_and_ignores_other_clicks_inside() {
    let mut app = app();
    app.modal = Some(Modal::Alert("nothing here".into()));
    app.popup = areas();
    let (yes, entry) = (app.popup.yes, app.popup.entries[0]);
    click(&mut app, entry.x, entry.y);
    assert!(app.modal.is_some());
    click(&mut app, yes.x, yes.y);
    assert!(app.modal.is_none());
}

#[test]
fn the_settings_menu_offers_the_language_and_choosing_it_saves_it_for_the_next_start() {
    let mut app = app();
    press(&mut app, "o");
    press(&mut app, "j");
    press(&mut app, "j");
    enter(&mut app); // the third entry: Language
    assert!(matches!(app.modal, Some(Modal::LanguageMenu { .. })));
    press(&mut app, "j");
    enter(&mut app);
    assert!(app.modal.is_none());
    let chosen = crate::i18n::supported_languages()[1];
    assert_eq!(app.config.language.as_deref(), Some(chosen));
    assert_eq!(app.state().language.as_deref(), Some(chosen));
    assert!(app.notice.is_some());
}

#[test]
fn the_theme_menu_previews_under_the_cursor_and_accept_or_cancel_decide() {
    use crate::theme::{Preset, Theme, get};
    let mut app = app();
    press(&mut app, "Y");
    assert!(matches!(app.modal, Some(Modal::ThemeMenu { cursor: 0, .. })));
    press(&mut app, "j");
    // The cursor on the light theme shows it at once, without choosing it.
    assert_eq!(get(), Preset::Light.theme());
    assert_eq!(app.config.theme.preset, Preset::Dark);
    // Esc cancels: the theme of the configuration is back.
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert_eq!(get(), Theme::default());
    assert_eq!(app.config.theme.preset, Preset::Dark);
    // Walking down to «Accept» previews every theme on the way and keeps the last one shown; accepting saves it.
    press(&mut app, "Y");
    press(&mut app, "j");
    for _ in 0..Preset::all().len() - 1 {
        press(&mut app, "j");
    }
    enter(&mut app);
    assert!(app.modal.is_none());
    assert_eq!(app.config.theme.preset, Preset::Mono);
    assert_eq!(app.state().theme.as_deref(), Some("mono"));
    crate::theme::set(Theme::default());
}

#[test]
fn o_capital_lists_the_servers_and_choosing_one_asks_the_loop_to_switch() {
    use crate::hosts::HostEntry;
    let mut app = app();
    app.hosts = vec![HostEntry {
        name: "prod".into(),
        url: "ssh://deploy@prod.example:2222".into(),
        description: None,
        tls_verify: false,
        cert_path: None,
    }];
    press(&mut app, "O");
    // This machine first (the one in use), then the entries of the file.
    let Some(Modal::HostMenu { servers, cursor: 0 }) = &app.modal else { panic!("no host menu: {:?}", app.modal) };
    assert_eq!(servers.len(), 2);
    press(&mut app, "j");
    enter(&mut app);
    assert!(app.modal.is_none());
    let effects = app.take_effects();
    let [Effect::SwitchHost(choice)] = effects.as_slice() else { panic!("{effects:?}") };
    assert_eq!(choice.name.as_deref(), Some("prod"));
    app.switch_host(choice);
    assert_eq!(app.host_name.as_deref(), Some("prod"));
    assert_eq!(app.remote_host.as_deref(), Some("ssh://deploy@prod.example:2222"));
    assert!(app.snapshot.containers.is_empty());
}

fn main_entries(app: &App) -> Vec<MenuEntry> {
    let Some(Modal::Main { entries, .. }) = &app.modal else { panic!("no general menu: {:?}", app.modal) };
    entries.clone()
}

fn has_key(entries: &[MenuEntry], action: crate::keys::Action) -> bool {
    entries.iter().any(|e| matches!(e, MenuEntry::Global(a, _) if *a == action))
}

#[test]
fn m_lists_the_actions_of_the_element_and_of_the_program_that_make_sense() {
    use crate::keys::Action as Key;
    let mut app = app();
    press(&mut app, "m");
    let entries = main_entries(&app);
    // The element's own entries come first, then the program's, each with its key.
    assert!(entries.iter().any(|e| matches!(e, MenuEntry::Copy(_))));
    let first_global = entries.iter().position(|e| matches!(e, MenuEntry::Global(..))).unwrap();
    assert!(entries[..first_global].iter().all(|e| !matches!(e, MenuEntry::Global(..))));
    assert!(has_key(&entries, Key::Filter) && has_key(&entries, Key::Hosts) && has_key(&entries, Key::Quit));
    // The mouse switch moved to `M`, and the menu says so.
    assert!(entries.iter().any(|e| matches!(e, MenuEntry::Global(Key::Mouse, label) if label.starts_with("M "))));
    // Hiding stopped elements only makes sense on containers and services.
    assert!(has_key(&entries, Key::HideStopped));
    // The cleaning tools are listed once: the element already has them.
    assert!(!has_key(&entries, Key::Prune));
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert!(app.modal.is_none());
    press(&mut app, "4");
    press(&mut app, "m");
    assert!(!has_key(&main_entries(&app), Key::HideStopped));
}

#[test]
fn choosing_an_entry_of_the_general_menu_does_what_its_key_does() {
    use crate::keys::Action as Key;
    let mut app = app();
    press(&mut app, "m");
    let at = main_entries(&app).iter().position(|e| matches!(e, MenuEntry::Global(Key::Hosts, _))).unwrap();
    for _ in 0..at {
        press(&mut app, "j");
    }
    enter(&mut app);
    assert!(matches!(app.modal, Some(Modal::HostMenu { .. })), "{:?}", app.modal);
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    // Without a selected element only the program's entries are there, and an entry runs the key too.
    app.snapshot = crate::model::Snapshot::default();
    press(&mut app, "m");
    let entries = main_entries(&app);
    assert!(entries.iter().all(|e| matches!(e, MenuEntry::Global(..))));
    let at = entries.iter().position(|e| matches!(e, MenuEntry::Global(Key::Quit, _))).unwrap();
    for _ in 0..at {
        press(&mut app, "j");
    }
    enter(&mut app);
    assert!(app.quit);
}

#[test]
fn the_menu_of_an_element_starts_with_going_to_related_ones_and_ends_its_actions_with_removing() {
    let mut app = app();
    press(&mut app, "x");
    let entries = menu_entries(&app);
    let first_action = entries.iter().position(|e| matches!(e, MenuEntry::Action(_))).unwrap();
    assert!(entries[..first_action].iter().all(|e| matches!(e, MenuEntry::Jump(_))), "{entries:?}");
    assert!(!matches!(entries[0], MenuEntry::Action(crate::actions::Action::Remove)));
    let remove = entries.iter().position(|e| *e == MenuEntry::Action(crate::actions::Action::Remove)).unwrap();
    let others = entries.iter().rposition(|e| matches!(e, MenuEntry::Action(a) if !a.destructive())).unwrap();
    assert!(remove > others);
}

#[test]
fn the_servers_menu_marks_the_daemon_in_use_by_its_url() {
    use crate::hosts::HostEntry;
    let mut app = app();
    app.hosts = vec![HostEntry {
        name: "prod".into(),
        url: "ssh://deploy@prod.example".into(),
        description: None,
        tls_verify: false,
        cert_path: None,
    }];
    let marked = |app: &App| match &app.modal {
        Some(Modal::HostMenu { servers, .. }) => servers.iter().position(|(label, _)| label.starts_with('*')),
        _ => panic!("no servers menu"),
    };
    press(&mut app, "O");
    assert_eq!(marked(&app), Some(0)); // this machine
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    // Started with DOCKER_HOST (a URL that is not in the file): neither this machine nor prod is the one in use.
    app.host_url = Some("tcp://elsewhere:2375".into());
    press(&mut app, "O");
    assert_eq!(marked(&app), None);
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    app.host_url = Some("ssh://deploy@prod.example".into());
    press(&mut app, "O");
    assert_eq!(marked(&app), Some(1));
    // Choosing this machine asks for its own socket (no URL), whatever DOCKER_HOST says.
    press(&mut app, "k");
    enter(&mut app);
    let effects = app.take_effects();
    let [Effect::SwitchHost(choice)] = effects.as_slice() else { panic!("{effects:?}") };
    assert_eq!((choice.url.as_deref(), choice.from_env), (None, false));
    app.switch_host(choice);
    assert_eq!(app.host_url, None);
}
