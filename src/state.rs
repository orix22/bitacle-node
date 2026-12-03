//! What the user changes while bitacle-node runs (colors, mouse, hidden stopped elements, timestamps, the size of the
//! panel, the order of the tables) is remembered in `state.toml`, a file of its own in `$XDG_STATE_HOME/bitacle-node/`.
//! The user's `config.toml` is never written: that would lose their comments and their order.
//!
//! The file only holds what was changed inside the program. The priority is: command line > this file >
//! `config.toml` > defaults, and the command line is never saved. `Tracker` decides what changed and when to
//! write (pure, tested); `save` writes atomically.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::ansi::ColorMode;
use crate::columns::{Columns, MAX_WIDTH, MIN_WIDTH};
use crate::config::Config;

/// How long a change waits before it is written, so a burst of keys makes one write.
pub const DEBOUNCE: Duration = Duration::from_secs(1);

/// The order of one table as saved: column and direction. `None` is "the default order".
pub type SavedSort = Option<(usize, bool)>;

/// The remembered options. Every field is optional: `None` means "not changed, whatever the file says".
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub color: Option<ColorMode>,
    pub mouse: Option<bool>,
    pub hide_stopped: Option<bool>,
    pub timestamps: Option<bool>,
    pub language: Option<String>,
    /// The name of a built-in color theme (`theme::Preset`).
    pub theme: Option<String>,
    pub panel_visible: Option<bool>,
    pub panel_ratio: Option<u16>,
    /// By the name of the kind (`containers`, `images`...).
    pub sorts: BTreeMap<String, SavedSort>,
    /// The hidden and the fixed-width columns of each table, by the name of the kind. A table with nothing changed
    /// is not written.
    pub columns: BTreeMap<String, Columns>,
    /// The user's own labels of elements (`App::alias_key` is the key). They are local to bitacle-node: Docker cannot
    /// change the labels of an existing container or image.
    pub aliases: BTreeMap<String, String>,
}

#[derive(Deserialize, Default)]
struct Raw {
    color: Option<String>,
    mouse: Option<bool>,
    hide_stopped: Option<bool>,
    language: Option<String>,
    theme: Option<String>,
    logs: Option<RawLogs>,
    panel: Option<RawPanel>,
    sort: Option<BTreeMap<String, String>>,
    columns: Option<BTreeMap<String, RawColumns>>,
    aliases: Option<BTreeMap<String, String>>,
}

#[derive(Deserialize, Default)]
struct RawLogs {
    timestamps: Option<bool>,
}

#[derive(Deserialize, Default)]
struct RawColumns {
    hidden: Option<Vec<usize>>,
    /// Column index (as text, TOML keys are text) to width.
    widths: Option<BTreeMap<String, u16>>,
}

fn parse_columns(raw: RawColumns) -> Result<Columns> {
    let mut columns = Columns { hidden: raw.hidden.into_iter().flatten().collect(), ..Columns::default() };
    for (column, width) in raw.widths.into_iter().flatten() {
        let column = column.parse().with_context(|| format!("invalid column {column:?}"))?;
        anyhow::ensure!((MIN_WIDTH..=MAX_WIDTH).contains(&width), "invalid width {width} for column {column}");
        columns.widths.insert(column, width);
    }
    Ok(columns)
}

fn render_columns(out: &mut String, kind: &str, columns: &Columns) {
    out.push_str(&format!("\n[columns.{kind}]\n"));
    if !columns.hidden.is_empty() {
        let hidden: Vec<String> = columns.hidden.iter().map(usize::to_string).collect();
        out.push_str(&format!("hidden = [{}]\n", hidden.join(", ")));
    }
    if !columns.widths.is_empty() {
        let widths: Vec<String> = columns.widths.iter().map(|(c, w)| format!("{c} = {w}")).collect();
        out.push_str(&format!("widths = {{ {} }}\n", widths.join(", ")));
    }
}

#[derive(Deserialize, Default)]
struct RawPanel {
    visible: Option<bool>,
    ratio: Option<u16>,
}

fn sort_text(sort: SavedSort) -> String {
    match sort {
        Some((column, descending)) => format!("{column} {}", if descending { "desc" } else { "asc" }),
        None => "none".to_owned(),
    }
}

fn parse_sort(text: &str) -> Result<SavedSort> {
    if text == "none" {
        return Ok(None);
    }
    let (column, direction) = text.split_once(' ').with_context(|| format!("invalid order {text:?}"))?;
    let column = column.parse().with_context(|| format!("invalid order {text:?}"))?;
    match direction {
        "asc" => Ok(Some((column, false))),
        "desc" => Ok(Some((column, true))),
        _ => anyhow::bail!("invalid order {text:?}"),
    }
}

impl State {
    pub fn parse(source: &str) -> Result<Self> {
        let raw: Raw = toml::from_str(source).context("invalid state")?;
        let color = raw
            .color
            .map(|c| ColorMode::parse(&c).with_context(|| format!("color must be auto, always or never, not {c:?}")))
            .transpose()?;
        let mut sorts = BTreeMap::new();
        for (kind, text) in raw.sort.into_iter().flatten() {
            sorts.insert(kind, parse_sort(&text)?);
        }
        let mut columns = BTreeMap::new();
        for (kind, raw) in raw.columns.into_iter().flatten() {
            let parsed = parse_columns(raw).with_context(|| format!("invalid columns of {kind}"))?;
            if !parsed.is_default() {
                columns.insert(kind, parsed);
            }
        }
        Ok(Self {
            color,
            mouse: raw.mouse,
            hide_stopped: raw.hide_stopped,
            timestamps: raw.logs.and_then(|l| l.timestamps),
            language: raw.language.filter(|l| !l.is_empty()),
            theme: raw.theme.filter(|t| crate::theme::Preset::parse(t).is_some()),
            panel_visible: raw.panel.as_ref().and_then(|p| p.visible),
            panel_ratio: raw.panel.as_ref().and_then(|p| p.ratio),
            sorts,
            columns,
            aliases: raw.aliases.into_iter().flatten().filter(|(_, v)| !v.is_empty()).collect(),
        })
    }

    pub fn render(&self) -> String {
        let quote = |s: &str| toml::Value::String(s.to_owned()).to_string();
        let mut out = String::from("# Written by bitacle-node: what was changed inside the program. Safe to delete.\n");
        if let Some(color) = self.color {
            out.push_str(&format!("color = \"{}\"\n", color.name()));
        }
        if let Some(mouse) = self.mouse {
            out.push_str(&format!("mouse = {mouse}\n"));
        }
        if let Some(hide) = self.hide_stopped {
            out.push_str(&format!("hide_stopped = {hide}\n"));
        }
        if let Some(language) = &self.language {
            out.push_str(&format!("language = {}\n", quote(language)));
        }
        if let Some(theme) = &self.theme {
            out.push_str(&format!("theme = {}\n", quote(theme)));
        }
        if let Some(timestamps) = self.timestamps {
            out.push_str(&format!("\n[logs]\ntimestamps = {timestamps}\n"));
        }
        if self.panel_visible.is_some() || self.panel_ratio.is_some() {
            out.push_str("\n[panel]\n");
            if let Some(visible) = self.panel_visible {
                out.push_str(&format!("visible = {visible}\n"));
            }
            if let Some(ratio) = self.panel_ratio {
                out.push_str(&format!("ratio = {ratio}\n"));
            }
        }
        if !self.sorts.is_empty() {
            out.push_str("\n[sort]\n");
            for (kind, sort) in &self.sorts {
                out.push_str(&format!("{kind} = \"{}\"\n", sort_text(*sort)));
            }
        }
        for (kind, columns) in self.columns.iter().filter(|(_, c)| !c.is_default()) {
            render_columns(&mut out, kind, columns);
        }
        if !self.aliases.is_empty() {
            out.push_str("\n[aliases]\n");
            for (key, label) in &self.aliases {
                out.push_str(&format!("{} = {}\n", quote(key), quote(label)));
            }
        }
        out
    }

    /// Puts what was saved over the configuration (under the command line, over the file).
    pub fn apply(&self, config: &mut Config) {
        if let Some(mode) = self.color {
            config.color_mode = mode;
            // Before the environment is asked (`main::finish_runtime`): only `never` is certain.
            config.color = mode != ColorMode::Never;
        }
        config.mouse = self.mouse.unwrap_or(config.mouse);
        config.hide_stopped = self.hide_stopped.unwrap_or(config.hide_stopped);
        config.logs.timestamps = self.timestamps.unwrap_or(config.logs.timestamps);
        if let Some(language) = &self.language {
            config.language = Some(language.clone());
        }
        if let Some(preset) = self.theme.as_deref().and_then(crate::theme::Preset::parse) {
            config.theme.preset = preset;
        }
    }

    /// The options of the configuration this state sets, as dotted paths: where `--print-config` says "saved".
    pub fn keys(&self) -> Vec<&'static str> {
        [
            (self.color.is_some(), "ui.color"),
            (self.mouse.is_some(), "mouse"),
            (self.hide_stopped.is_some(), "hide_stopped"),
            (self.timestamps.is_some(), "logs.timestamps"),
            (self.language.is_some(), "language"),
            (self.theme.is_some(), "theme.name"),
        ]
        .into_iter()
        .filter(|(set, _)| *set)
        .map(|(_, key)| key)
        .collect()
    }
}

/// `$XDG_STATE_HOME/bitacle-node/state.toml`, else `~/.local/state/bitacle-node/state.toml` (see `config::xdg_dir`).
pub fn state_path(xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    Some(crate::config::xdg_dir(xdg, home, ".local/state")?.join("state.toml"))
}

/// Reads the state. A missing file is an empty state; a corrupt one is ignored too, and the second value says why
/// so the program can warn (it is never an error: the state is a convenience).
pub fn load(path: &Path) -> (State, Option<String>) {
    match std::fs::read_to_string(path) {
        Ok(text) => match State::parse(&text) {
            Ok(state) => (state, None),
            Err(e) => (State::default(), Some(format!("{e:#}"))),
        },
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (State::default(), None),
        Err(e) => (State::default(), Some(e.to_string())),
    }
}

/// Writes the state atomically: a temporary file in the same directory, then `rename`, so a crash or a second
/// bitacle-node never leaves a half-written file.
pub fn save(path: &Path, state: &State) -> Result<()> {
    let dir = path.parent().context("the state file has no directory")?;
    std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let temporary = dir.join(format!(".state.toml.{}.tmp", std::process::id()));
    let written = std::fs::write(&temporary, state.render()).and_then(|()| std::fs::rename(&temporary, path));
    if written.is_err() {
        let _ = std::fs::remove_file(&temporary);
    }
    written.with_context(|| format!("writing {}", path.display()))
}

/// Deletes the state file (`--reset-state`). A missing file is fine.
pub fn reset(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(e).with_context(|| format!("deleting {}", path.display()))
        }
        _ => Ok(()),
    }
}

/// Follows what the program shows and decides what to save: only the options whose value changed while running
/// (never the ones the command line or the file set), written after `DEBOUNCE` of quiet.
#[derive(Debug)]
pub struct Tracker {
    last: State,
    saved: State,
    dirty_since: Option<Instant>,
}

impl Tracker {
    /// `current` is what is on screen now; `saved` is what the file had.
    pub fn new(current: State, saved: State) -> Self {
        Self { last: current, saved, dirty_since: None }
    }

    /// Looks at what is on screen: a field that differs from the last look was changed by the user.
    pub fn observe(&mut self, current: State, now: Instant) {
        let (old, saved) = (&self.last, &mut self.saved);
        macro_rules! track {
            ($($field:ident),*) => {$(
                if old.$field != current.$field {
                    saved.$field = current.$field.clone();
                    self.dirty_since.get_or_insert(now);
                }
            )*};
        }
        track!(color, mouse, hide_stopped, timestamps, language, theme, panel_visible, panel_ratio, aliases);
        let kinds: std::collections::BTreeSet<&String> = old.sorts.keys().chain(current.sorts.keys()).collect();
        for kind in kinds {
            let before = old.sorts.get(kind).copied().flatten();
            let after = current.sorts.get(kind).copied().flatten();
            if before != after {
                saved.sorts.insert(kind.clone(), after);
                self.dirty_since.get_or_insert(now);
            }
        }
        let kinds: std::collections::BTreeSet<&String> = old.columns.keys().chain(current.columns.keys()).collect();
        for kind in kinds {
            let before = old.columns.get(kind).cloned().unwrap_or_default();
            let after = current.columns.get(kind).cloned().unwrap_or_default();
            if before != after {
                saved.columns.insert(kind.clone(), after);
                self.dirty_since.get_or_insert(now);
            }
        }
        self.last = current;
    }

    /// Takes what is on screen as the new starting point without saving it: a change that did not come from the
    /// user (the configuration was edited and reloaded).
    pub fn rebase(&mut self, current: State) {
        self.last = current;
    }

    /// Whether something changed and has waited long enough.
    pub fn due(&self, now: Instant) -> bool {
        self.dirty_since.is_some_and(|since| now.duration_since(since) >= DEBOUNCE)
    }

    /// Whether something changed and was not written yet (to write it on the way out).
    pub fn pending(&self) -> bool {
        self.dirty_since.is_some()
    }

    /// What to write now; marks it as written (a failed write is not retried on every tick).
    pub fn take(&mut self) -> &State {
        self.dirty_since = None;
        &self.saved
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("bitacle-node-state-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn full() -> State {
        State {
            color: Some(ColorMode::Never),
            mouse: Some(false),
            hide_stopped: Some(true),
            timestamps: Some(true),
            language: Some("ca".into()),
            theme: Some("nord".into()),
            panel_visible: Some(false),
            panel_ratio: Some(40),
            sorts: BTreeMap::from([("containers".into(), Some((2, true))), ("images".into(), None)]),
            columns: BTreeMap::from([(
                "containers".into(),
                Columns { hidden: [1, 4].into(), widths: [(0, 14), (2, 30)].into() },
            )]),
            aliases: BTreeMap::from([("containers:web".into(), "front \"door\"".into())]),
        }
    }

    #[test]
    fn every_remembered_option_is_saved_when_the_user_changes_it() {
        // Each field on its own: one the tracker forgot (the language did) would never reach the file.
        let full = full();
        let fields: Vec<State> = vec![
            State { color: full.color, ..State::default() },
            State { mouse: full.mouse, ..State::default() },
            State { hide_stopped: full.hide_stopped, ..State::default() },
            State { timestamps: full.timestamps, ..State::default() },
            State { language: full.language.clone(), ..State::default() },
            State { theme: full.theme.clone(), ..State::default() },
            State { panel_visible: full.panel_visible, ..State::default() },
            State { panel_ratio: full.panel_ratio, ..State::default() },
            State { sorts: full.sorts.clone(), ..State::default() },
            State { columns: full.columns.clone(), ..State::default() },
            State { aliases: full.aliases.clone(), ..State::default() },
        ];
        for changed in fields {
            let mut tracker = Tracker::new(State::default(), State::default());
            tracker.observe(changed.clone(), Instant::now());
            assert!(tracker.pending(), "not saved: {changed:?}");
        }
        // And all of them together end up in what is written.
        let mut tracker = Tracker::new(State::default(), State::default());
        tracker.observe(full.clone(), Instant::now());
        // (A table left in its default order is not a change.)
        let mut expected = full;
        expected.sorts.remove("images");
        assert_eq!(tracker.saved, expected);
    }

    #[test]
    fn the_path_follows_xdg_state_then_home() {
        assert_eq!(state_path(Some("/s"), Some("/h")), Some("/s/bitacle-node/state.toml".into()));
        assert_eq!(state_path(Some(""), Some("/h")), Some("/h/.local/state/bitacle-node/state.toml".into()));
        assert_eq!(state_path(None, None), None);
        // A relative one is ignored, as the XDG specification says.
        assert_eq!(state_path(Some("rel"), Some("/h")), Some("/h/.local/state/bitacle-node/state.toml".into()));
    }

    #[test]
    fn a_rendered_state_parses_back_to_itself() {
        assert_eq!(State::parse(&full().render()).unwrap(), full());
        assert_eq!(State::parse("").unwrap(), State::default());
        assert!(State::parse("color = \"purple\"").is_err());
        assert!(State::parse("[sort]\ncontainers = \"x\"").is_err());
        assert!(State::parse("mouse = 3").is_err());
    }

    #[test]
    fn the_state_goes_over_the_file_values_and_only_where_it_has_them() {
        let mut config = crate::config::parse("mouse = true\nhide_stopped = true\n").unwrap().config;
        State { mouse: Some(false), color: Some(ColorMode::Never), ..State::default() }.apply(&mut config);
        assert!(!config.mouse && config.hide_stopped && !config.color);
        assert_eq!(config.color_mode, ColorMode::Never);
        assert_eq!(
            State { mouse: Some(true), color: Some(ColorMode::Auto), ..Default::default() }.keys(),
            ["ui.color", "mouse"]
        );
    }

    #[test]
    fn only_what_changed_inside_the_program_is_kept() {
        let start = State { color: Some(ColorMode::Always), mouse: Some(true), ..State::default() };
        let t0 = Instant::now();
        let mut tracker = Tracker::new(start.clone(), State::default());
        tracker.observe(start.clone(), t0);
        assert!(!tracker.pending(), "looking at an unchanged screen saves nothing");
        tracker.observe(State { color: Some(ColorMode::Never), ..start.clone() }, t0);
        assert!(tracker.pending());
        assert!(!tracker.due(t0 + Duration::from_millis(900)) && tracker.due(t0 + DEBOUNCE));
        // The mouse was not touched: it stays out of the file.
        assert_eq!(tracker.take(), &State { color: Some(ColorMode::Never), ..State::default() });
        assert!(!tracker.pending() && !tracker.due(t0 + DEBOUNCE * 5));
        // Going back to the starting value is a change too, and is saved.
        tracker.observe(start.clone(), t0 + DEBOUNCE * 6);
        assert_eq!(tracker.take().color, Some(ColorMode::Always));
    }

    #[test]
    fn a_burst_of_changes_waits_from_the_first_one_and_keeps_the_last_value() {
        let t0 = Instant::now();
        let mut tracker = Tracker::new(State::default(), State::default());
        for (i, ratio) in [30u16, 35, 40].into_iter().enumerate() {
            tracker.observe(
                State { panel_ratio: Some(ratio), ..State::default() },
                t0 + Duration::from_millis(i as u64 * 300),
            );
        }
        assert!(tracker.due(t0 + DEBOUNCE));
        assert_eq!(tracker.take().panel_ratio, Some(40));
    }

    #[test]
    fn sorts_are_tracked_per_kind_and_removing_one_is_saved_as_none() {
        let t0 = Instant::now();
        let sorted = State { sorts: BTreeMap::from([("images".into(), Some((1, false)))]), ..State::default() };
        let mut tracker = Tracker::new(State::default(), State::default());
        tracker.observe(sorted.clone(), t0);
        assert_eq!(tracker.take().sorts["images"], Some((1, false)));
        tracker.observe(State::default(), t0);
        assert_eq!(tracker.take().sorts["images"], None);
    }

    #[test]
    fn columns_are_saved_per_kind_and_going_back_to_the_default_is_saved_too() {
        let t0 = Instant::now();
        let hidden = Columns { hidden: [2].into(), ..Columns::default() };
        let changed = State { columns: BTreeMap::from([("volumes".into(), hidden.clone())]), ..State::default() };
        let mut tracker = Tracker::new(State::default(), State::default());
        tracker.observe(changed, t0);
        assert_eq!(tracker.take().columns["volumes"], hidden);
        tracker.observe(State::default(), t0);
        assert!(tracker.take().columns["volumes"].is_default());
        // A table with the defaults is not written, and a bad column or width is an error, not a panic.
        let state = State { columns: BTreeMap::from([("volumes".into(), Columns::default())]), ..State::default() };
        assert!(!state.render().contains("columns"));
        assert!(State::parse("[columns.images]\nwidths = { x = 5 }").is_err());
        assert!(State::parse("[columns.images]\nwidths = { 1 = 0 }").is_err());
        assert!(State::parse("[columns.images]\nhidden = [1]").unwrap().columns.contains_key("images"));
        assert!(State::parse("[columns.images]\n").unwrap().columns.is_empty());
    }

    #[test]
    fn a_rebase_is_not_a_user_change() {
        let mut tracker = Tracker::new(State::default(), State::default());
        tracker.rebase(State { mouse: Some(false), ..State::default() });
        tracker.observe(State { mouse: Some(false), ..State::default() }, Instant::now());
        assert!(!tracker.pending());
    }

    #[test]
    fn saving_is_atomic_and_leaves_no_temporary_file_and_never_touches_the_config() {
        let dir = temp("save");
        let config = dir.join("config.toml");
        std::fs::write(&config, "# my comment\nmouse = true\n").unwrap();
        let path = dir.join("state").join("bitacle-node").join("state.toml");
        save(&path, &full()).unwrap();
        assert_eq!(load(&path), (full(), None));
        // Overwriting works, and nothing but the state file is left in its directory.
        save(&path, &State { mouse: Some(true), ..State::default() }).unwrap();
        assert_eq!(load(&path).0.mouse, Some(true));
        let names: Vec<_> =
            std::fs::read_dir(path.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names, ["state.toml"]);
        assert_eq!(std::fs::read_to_string(&config).unwrap(), "# my comment\nmouse = true\n");
        reset(&path).unwrap();
        assert!(!path.exists());
        reset(&path).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_failed_save_is_an_error_not_a_panic_and_a_corrupt_file_is_ignored_with_a_reason() {
        let dir = temp("fail");
        // The directory of the state is a file: it cannot be created.
        let blocker = dir.join("blocker");
        std::fs::write(&blocker, "x").unwrap();
        assert!(save(&blocker.join("bitacle-node").join("state.toml"), &full()).is_err());
        let path = dir.join("state.toml");
        std::fs::write(&path, "mouse = [").unwrap();
        let (state, warning) = load(&path);
        assert_eq!(state, State::default());
        assert!(warning.is_some());
        assert_eq!(load(&dir.join("none.toml")), (State::default(), None));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
