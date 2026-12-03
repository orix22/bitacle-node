use super::*;
use crate::columns::{MIN_WIDTH, STEP};

/// Pretends the last frame drew the header of the containers with two cells of 10 and 20 columns.
fn drawn(app: &mut App) {
    app.hits.table = Rect::new(1, 2, 60, 8);
    app.hits.columns = vec![Rect::new(3, 2, 10, 1), Rect::new(14, 2, 20, 1)];
    app.hits.column_ids = vec![0, 1];
}

fn drag(app: &mut App, kind: MouseEventKind, column: u16) {
    mouse(app, kind, column, 2, Instant::now());
}

#[test]
fn the_menu_hides_and_shows_columns_but_keeps_the_last_one() {
    let mut app = app();
    let total = crate::app::columns::column_titles(Kind::Containers).len();
    assert_eq!(total, 5 + Stat::ALL.len());
    press(&mut app, "H");
    assert_eq!(app.columns_menu, Some(0));
    assert_eq!(app.columns_labels().len(), total);
    enter(&mut app); // hides the first
    press(&mut app, "j");
    press(&mut app, " "); // hides the second
    assert_eq!(app.columns().hidden, [0, 1].into());
    assert!(app.columns_labels()[0].starts_with("[ ]") && app.columns_labels()[2].starts_with("[x]"));
    // The keys go to the menu, not to the table, until it closes.
    press(&mut app, "q");
    assert!(app.columns_menu.is_none() && !app.quit);
    // Hiding everything is refused: the last one stays.
    press(&mut app, "H");
    press(&mut app, "r");
    for i in 0..total {
        app.columns_menu = Some(i);
        enter(&mut app);
    }
    assert_eq!(app.columns().visible(total).len(), 1);
    // Reset puts everything back, and the table forgets it ever changed.
    press(&mut app, "r");
    assert!(app.columns().is_default() && !app.columns.contains_key(&Kind::Containers));
    // The columns are of each table: the images are untouched.
    app.columns_menu = Some(0);
    enter(&mut app);
    press(&mut app, "q");
    app.on_key(KeyCode::Char('1'), KeyModifiers::NONE);
    assert!(app.columns().is_default());
}

#[test]
fn the_keys_widen_and_narrow_the_column_under_the_cursor() {
    let mut app = app();
    drawn(&mut app);
    press(&mut app, "H");
    app.on_key(KeyCode::Right, KeyModifiers::NONE);
    assert_eq!(app.columns().widths[&0], 10 + STEP);
    app.on_key(KeyCode::Left, KeyModifiers::NONE);
    app.on_key(KeyCode::Left, KeyModifiers::NONE);
    assert_eq!(app.columns().widths[&0], 10 - STEP);
    for _ in 0..20 {
        app.on_key(KeyCode::Left, KeyModifiers::NONE);
    }
    assert_eq!(app.columns().widths[&0], MIN_WIDTH);
    // A column that is not drawn has no width to start from.
    app.columns_menu = Some(4);
    app.on_key(KeyCode::Right, KeyModifiers::NONE);
    assert!(!app.columns().widths.contains_key(&4));
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert!(app.columns_menu.is_none());
}

#[test]
fn dragging_the_border_of_a_header_changes_its_width() {
    let mut app = app();
    drawn(&mut app);
    // The border of the first cell is the column after it (13).
    drag(&mut app, MouseEventKind::Down(MouseButton::Left), 13);
    assert!(app.sort().is_none(), "grabbing a border does not sort");
    drag(&mut app, MouseEventKind::Drag(MouseButton::Left), 18);
    assert_eq!(app.columns().widths[&0], 15);
    drag(&mut app, MouseEventKind::Drag(MouseButton::Left), 9);
    assert_eq!(app.columns().widths[&0], 6);
    drag(&mut app, MouseEventKind::Up(MouseButton::Left), 9);
    // Let go: moving does nothing more.
    drag(&mut app, MouseEventKind::Drag(MouseButton::Left), 30);
    assert_eq!(app.columns().widths[&0], 6);
    // A click on the title still sorts.
    drag(&mut app, MouseEventKind::Down(MouseButton::Left), 5);
    assert_eq!(app.sort().map(|s| s.column), Some(0));
}

#[test]
fn the_right_click_on_a_header_and_the_clicks_on_the_menu_work_with_the_mouse() {
    let mut app = app();
    drawn(&mut app);
    drag(&mut app, MouseEventKind::Down(MouseButton::Right), 5);
    assert_eq!(app.columns_menu, Some(0));
    app.popup = PopupAreas {
        outer: Rect::new(10, 5, 30, 8),
        entries: vec![Rect::new(11, 6, 28, 1), Rect::new(11, 7, 28, 1)],
        ..Default::default()
    };
    click(&mut app, 12, 7);
    assert_eq!((app.columns_menu, app.columns().hidden.iter().copied().collect::<Vec<_>>()), (Some(1), vec![1]));
    mouse(&mut app, MouseEventKind::ScrollDown, 12, 7, Instant::now());
    assert_eq!(app.columns_menu, Some(2));
    click(&mut app, 0, 0);
    assert!(app.columns_menu.is_none());
}

#[test]
fn the_columns_are_remembered_and_what_the_table_no_longer_has_is_dropped() {
    let mut app = app();
    press(&mut app, "H");
    enter(&mut app);
    app.columns_menu = None;
    app.columns.get_mut(&Kind::Containers).unwrap().set_width(2, 30);
    let state = app.state();
    assert_eq!(state.columns["containers"].hidden, [0].into());
    assert_eq!(state.columns["containers"].widths[&2], 30);
    let mut fresh = crate::app::App::default();
    let mut saved = state;
    saved.columns.get_mut("containers").unwrap().hidden.insert(99);
    saved.columns.insert("nothing".into(), saved.columns["containers"].clone());
    fresh.apply_state(&saved);
    assert_eq!(fresh.columns[&Kind::Containers].hidden, [0].into());
    assert_eq!(fresh.columns[&Kind::Containers].widths[&2], 30);
}
