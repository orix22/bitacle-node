//! Tests of `App`, by area; the helpers they share are here.

mod columns;
mod compose;
mod help_state;
mod navigation;
mod panel;
mod popups;
mod table;

use std::time::Duration;

use anyhow::anyhow;

use super::*;
use crate::menu::{CopyField, MenuEntry};
use crate::model::fixtures::snapshot;

/// Takes the first effect of one kind out of the queue, as the main loop would do with it.
macro_rules! effect_takers {
    ($($name:ident: $variant:ident => $ty:ty;)*) => {
        impl App {
            $(fn $name(&mut self) -> Option<$ty> {
                let i = self.effects.iter().position(|e| matches!(e, Effect::$variant(..)))?;
                match self.effects.remove(i) {
                    Effect::$variant(value) => Some(value),
                    _ => unreachable!(),
                }
            })*
        }
    };
}

effect_takers! {
    take_action: Action => Confirmed;
    take_prune: Prune => PruneConfirmed;
    take_tool: Tool => crate::tools::ToolConfirmed;
    take_bulk: Bulk => BulkConfirmed;
    take_compose: Compose => ComposeConfirmed;
    take_custom: Custom => CustomConfirmed;
    take_session: Session => CustomConfirmed;
    take_edit: EditCompose => EditRequest;
    take_settings: EditSettings => SettingsEdit;
    take_open: Open => String;
    take_copy: Copy => String;
    take_terminal_command: Terminal => TerminalCommand;
}

impl App {
    fn take_save_logs(&mut self) -> Option<(String, String)> {
        let i = self.effects.iter().position(|e| matches!(e, Effect::SaveLogs(..)))?;
        match self.effects.remove(i) {
            Effect::SaveLogs(name, content) => Some((name, content)),
            _ => unreachable!(),
        }
    }
}

fn app() -> App {
    let mut app = App::default();
    app.on_snapshot(Ok(snapshot()));
    app
}

/// Answers yes to the open confirmation with the keyboard: Enter, after Tab if it starts on «No».
fn confirm(app: &mut App) {
    if app.modal.as_ref().is_some_and(Modal::destructive) {
        app.on_key(KeyCode::Tab, KeyModifiers::NONE);
    }
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
}

fn press(app: &mut App, keys: &str) {
    for c in keys.chars() {
        app.on_key(KeyCode::Char(c), KeyModifiers::NONE);
    }
}

fn enter(app: &mut App) {
    app.on_key(KeyCode::Enter, KeyModifiers::NONE);
}

fn selected(app: &App) -> Option<String> {
    app.selected_id()
}

fn ids(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

fn modal_kind(app: &App) -> Option<&'static str> {
    match app.modal {
        None => None,
        Some(Modal::Menu { .. }) => Some("menu"),
        Some(Modal::Confirm { .. } | Modal::PruneConfirm { .. } | Modal::BulkConfirm { .. }) => Some("confirm"),
        Some(Modal::CleanMenu { .. } | Modal::ToolConfirm { .. } | Modal::PruneEmpty { .. }) => Some("clean"),
        Some(Modal::SettingsMenu { .. } | Modal::SettingsInvalid { .. }) => Some("settings"),
        Some(Modal::BulkMenu { .. } | Modal::BulkActions { .. }) => Some("bulk"),
        Some(Modal::BulkNote(_) | Modal::ComposeNote(_) | Modal::Alert(_)) => Some("note"),
        Some(Modal::ComposeMenu { .. } | Modal::ComposeFilePick { .. }) => Some("compose"),
        Some(Modal::ComposeConfirm { .. } | Modal::CustomConfirm { .. }) => Some("confirm"),
        Some(Modal::ComposeOutput(_)) => Some("output"),
        Some(Modal::WebMenu { .. }) => Some("web"),
        Some(Modal::LanguageMenu { .. }) => Some("language"),
        Some(Modal::ThemeMenu { .. }) => Some("theme"),
        Some(Modal::HostMenu { .. }) => Some("hosts"),
        Some(Modal::Main { .. }) => Some("main"),
    }
}

fn areas() -> PopupAreas {
    PopupAreas {
        outer: Rect::new(10, 5, 30, 8),
        entries: vec![Rect::new(11, 6, 28, 1), Rect::new(11, 7, 28, 1)],
        yes: Rect::new(12, 11, 10, 1),
        no: Rect::new(24, 11, 10, 1),
        ..Default::default()
    }
}

/// An app whose selected container (cache, `c1`) has the Compose labels of a project that lives in `dir`.
fn compose_app(dir: &str) -> App {
    let mut app = app();
    app.compose_tool = Some(Tool::Plugin);
    let labels = &mut app.snapshot.containers.iter_mut().find(|c| c.id == "c1").unwrap().labels;
    for (k, v) in [
        ("com.docker.compose.project", "demo"),
        ("com.docker.compose.service", "cache"),
        ("com.docker.compose.project.working_dir", dir),
        ("com.docker.compose.project.config_files", "/tmp/a.yaml"),
    ] {
        labels.insert(k.to_owned(), v.to_owned());
    }
    app
}

fn mouse(app: &mut App, kind: MouseEventKind, column: u16, row: u16, now: Instant) {
    app.on_mouse(MouseEvent { kind, column, row, modifiers: KeyModifiers::NONE }, now);
}

fn click(app: &mut App, column: u16, row: u16) {
    mouse(app, MouseEventKind::Down(MouseButton::Left), column, row, Instant::now());
}

/// The app with the selected container publishing these (host IP, container port, host port) TCP ports.
/// An app on the logs of the selected container, focused, with two lines in the buffer.
fn logs_app() -> App {
    let mut app = app();
    app.switch_tab(Kind::Containers);
    while app.subview() != Subview::Logs {
        press(&mut app, "d");
    }
    let key = app.wanted_detail().unwrap();
    app.take_detail_request();
    app.on_detail(&key, DetailEvent::Log { stderr: false, bytes: b"one\ntwo\n".to_vec() });
    press(&mut app, "f");
    app
}

fn web_app(ports: &[(&str, u16, u16)]) -> App {
    let mut app = app();
    let id = app.selected_id().expect("a selected container");
    let c = app.snapshot.containers.iter_mut().find(|c| c.id == id).expect("it is in the snapshot");
    c.published = ports
        .iter()
        .map(|(ip, private, public)| crate::web::Published { ip: (*ip).into(), private: *private, public: *public })
        .collect();
    app
}

fn custom_app(attach: bool) -> App {
    let command = crate::config::CustomCommand {
        name: "Echo".into(),
        kinds: vec![Kind::Containers],
        command: vec!["echo".into(), "{{name}}".into()],
        attach,
    };
    let mut app = App::with_config(Config { custom_commands: vec![command], ..Config::default() });
    app.on_snapshot(Ok(snapshot()));
    app.switch_tab(Kind::Containers);
    app
}

/// Opens the menu of the selected container and chooses its last entry: the custom command.
fn choose_custom(app: &mut App) {
    press(app, "x");
    press(app, &"j".repeat(60)); // the cursor stops at the last entry
    enter(app);
    assert_eq!(modal_kind(app), Some("confirm"));
}

fn right_click(app: &mut App, column: u16, row: u16) {
    mouse(app, MouseEventKind::Down(MouseButton::Right), column, row, Instant::now());
}

/// The entries of the open menu.
/// Moves the cursor of the open menu of the element to this entry, with the keyboard, and chooses it.
fn choose_entry(app: &mut App, entry: &MenuEntry) {
    let at = menu_entries(app).iter().position(|e| e == entry).expect("the menu has that entry");
    press(app, &"j".repeat(at));
    enter(app);
}

/// Draws the open menu of the element in the test areas (one row per entry from row 6, in a taller box) and returns
/// the row of this entry. Give `areas()` back before clicking on a confirmation, whose buttons are on row 11.
fn entry_row(app: &mut App, entry: &MenuEntry) -> u16 {
    let entries = menu_entries(app);
    let at = entries.iter().position(|e| e == entry).expect("the menu has that entry");
    app.popup = PopupAreas {
        outer: Rect::new(10, 5, 30, 4 + entries.len() as u16),
        entries: (0..entries.len() as u16).map(|i| Rect::new(11, 6 + i, 28, 1)).collect(),
        ..areas()
    };
    6 + at as u16
}

fn menu_entries(app: &App) -> Vec<MenuEntry> {
    let Some(Modal::Menu { entries, .. }) = &app.modal else { panic!("menu expected") };
    entries.clone()
}

fn sample(cpu: f64, memory: u64) -> Sample {
    Sample { cpu: Some(cpu), memory, ..Default::default() }
}

fn key_of(app: &App) -> DetailKey {
    app.detail.key.clone().expect("something is selected")
}

fn key_of_wanted(app: &App, sub: Subview) -> DetailKey {
    DetailKey { kind: app.view().kind, id: app.selected_id().unwrap(), sub, timestamps: false, containers: Vec::new() }
}

/// Zones as a 100x30 screen would have them: tabs at row 0, the table from row 1 (header on row 2),
/// the detail panel from row 14.
fn with_zones(app: &mut App) {
    app.hits = Hits {
        tabs: vec![
            (Rect::new(0, 0, 8, 1), Kind::Images),
            (Rect::new(9, 0, 10, 1), Kind::Services),
            (Rect::new(20, 0, 12, 1), Kind::Containers),
            (Rect::new(33, 0, 9, 1), Kind::Volumes),
            (Rect::new(43, 0, 10, 1), Kind::Networks),
        ],
        table: Rect::new(1, 2, 98, 10),
        path: vec![(Rect::new(3, 1, 6, 1), 1), (Rect::new(12, 1, 10, 1), 2), (Rect::new(25, 1, 7, 1), 2)],
        subviews: vec![(Rect::new(2, 14, 7, 1), Subview::Inspect), (Rect::new(12, 14, 4, 1), Subview::Logs)],
        detail: Rect::new(0, 14, 100, 14),
        filter: Rect::new(3, 12, 12, 1),
        columns: vec![Rect::new(1, 2, 12, 1), Rect::new(14, 2, 20, 1), Rect::new(35, 2, 30, 1)],
        ..Hits::default()
    };
}

fn click_at(app: &mut App, column: u16, row: u16, now: Instant) {
    mouse(app, MouseEventKind::Down(MouseButton::Left), column, row, now);
}

fn wheel(app: &mut App, up: bool, column: u16, row: u16) {
    let kind = if up { MouseEventKind::ScrollUp } else { MouseEventKind::ScrollDown };
    mouse(app, kind, column, row, Instant::now());
}

/// An app showing the logs of the selected container, with the focus on them.
fn app_with_logs(text: &str) -> App {
    let mut app = app();
    press(&mut app, "d");
    app.take_detail_request();
    let key = app.detail.key.clone().unwrap();
    app.on_detail(&key, DetailEvent::Log { stderr: false, bytes: text.as_bytes().to_vec() });
    app.detail_height = 4;
    press(&mut app, "f");
    app
}

fn many_lines() -> String {
    (0..40).map(|i| if i % 10 == 5 { format!("line {i} error\n") } else { format!("line {i}\n") }).collect()
}

fn type_filter(app: &mut App, text: &str) {
    press(app, "/");
    press(app, text);
}

fn alt(app: &mut App, digit: char) {
    app.on_key(KeyCode::Char(digit), KeyModifiers::ALT);
}

fn open_help(app: &mut App, height: usize, total: usize) {
    press(app, "h");
    let help = app.help.as_mut().unwrap();
    help.fit(total, height);
    app.popup = PopupAreas { outer: Rect::new(10, 5, 40, 12), yes: Rect::new(11, 15, 9, 1), ..Default::default() };
}
