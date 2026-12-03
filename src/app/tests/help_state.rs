//! The help window and the saved state.

use super::*;

#[test]
fn h_and_question_mark_open_the_help_and_esc_h_question_close_it() {
    for open in ["h", "?"] {
        for close in [KeyCode::Esc, KeyCode::Enter, KeyCode::Char('h'), KeyCode::Char('?')] {
            let mut app = app();
            press(&mut app, open);
            assert!(app.help.is_some());
            app.on_key(close, KeyModifiers::NONE);
            assert!(app.help.is_none());
        }
    }
}

#[test]
fn option_states_follow_the_toggles() {
    let mut app = app();
    let on = |app: &App, a: Action| app.option_states().iter().find(|(x, _)| *x == a).unwrap().1;
    let before = on(&app, Action::Timestamps);
    app.run_action(Action::Timestamps);
    assert_eq!(on(&app, Action::Timestamps), !before);
    app.run_action(Action::HidePanel);
    assert_eq!(on(&app, Action::HidePanel), !app.detail_visible);
}

#[test]
fn the_help_takes_the_keys_and_ctrl_c_still_quits() {
    let mut app = app();
    app.on_snapshot(Ok(snapshot()));
    press(&mut app, "h");
    press(&mut app, "x2q");
    assert!(app.modal.is_none() && !app.quit && app.help.is_some());
    assert_eq!(app.view().kind, Kind::Containers);
    app.on_key(KeyCode::Char('c'), KeyModifiers::CONTROL);
    assert!(app.quit);
}

#[test]
fn the_keys_scroll_the_help_within_its_limits() {
    let mut app = app();
    open_help(&mut app, 10, 30);
    press(&mut app, "jj");
    assert_eq!(app.help.as_ref().unwrap().scroll, 2);
    app.on_key(KeyCode::PageDown, KeyModifiers::NONE);
    assert_eq!(app.help.as_ref().unwrap().scroll, 11);
    press(&mut app, "G");
    assert_eq!(app.help.as_ref().unwrap().scroll, 20);
    press(&mut app, "j");
    assert_eq!(app.help.as_ref().unwrap().scroll, 20);
    press(&mut app, "g");
    assert_eq!(app.help.as_ref().unwrap().scroll, 0);
    press(&mut app, "k");
    assert_eq!(app.help.as_ref().unwrap().scroll, 0);
}

#[test]
fn what_the_user_changes_is_in_the_state_and_comes_back_from_it() {
    let mut app = App::default();
    let start = app.state();
    assert_eq!(
        (start.color, start.mouse, start.hide_stopped),
        (Some(crate::ansi::ColorMode::Always), Some(true), Some(false))
    );
    app.run_action(Action::Timestamps);
    app.run_action(Action::HidePanel);
    app.resize_detail(2);
    app.press_column(Some(1));
    let state = app.state();
    assert_eq!(state.timestamps, Some(true));
    assert_eq!((state.panel_visible, state.panel_ratio), (Some(true), Some(RATIO_DEFAULT + 20)));
    assert_eq!(state.sorts["containers"], Some((1, false)));
    // A new session with that state shows the same panel and order.
    let mut config = Config::default();
    state.apply(&mut config);
    let mut again = App::with_config(config);
    again.apply_state(&state);
    assert_eq!(again.state(), state);
    assert_eq!(again.sort(), app.sort());
    // A column that does not exist is dropped, not a panic.
    let mut bad = crate::state::State::default();
    bad.sorts.insert("images".into(), Some((99, true)));
    bad.sorts.insert("pods".into(), Some((0, true)));
    again.apply_state(&bad);
}

#[test]
fn the_mouse_scrolls_and_closes_the_help() {
    let mut app = app();
    open_help(&mut app, 10, 30);
    let now = Instant::now();
    mouse(&mut app, MouseEventKind::ScrollDown, 20, 8, now);
    assert_eq!(app.help.as_ref().unwrap().scroll, 3);
    mouse(&mut app, MouseEventKind::ScrollUp, 20, 8, now);
    assert_eq!(app.help.as_ref().unwrap().scroll, 0);
    // A click inside, on nothing, keeps it open.
    click(&mut app, 20, 8);
    assert!(app.help.is_some());
    // Close button.
    click(&mut app, 12, 15);
    assert!(app.help.is_none());
    // Outside.
    open_help(&mut app, 10, 30);
    click(&mut app, 0, 0);
    assert!(app.help.is_none());
}
