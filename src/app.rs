//! State of the interface. What the keys do is in `input`, the mouse in `pointer`, the detail panel in `panel` and the
//! popups in `popup`; drawing is in `ui.rs`.

mod columns;
mod input;
mod panel;
mod pointer;
mod popup;

use std::collections::HashMap;
use std::time::{Duration, Instant};

use anyhow::Result;
use ratatui::crossterm::event::{KeyCode, KeyModifiers, MouseButton, MouseEvent, MouseEventKind};
use ratatui::layout::{Position, Rect};
use ratatui::widgets::TableState;

use crate::actions::{
    self, BulkConfirmed, ComposeConfirmed, ComposeOutput, ComposeStatus, Confirmed, CustomConfirmed, EditRequest,
    MenuInput, Modal, Outcome, PruneConfirmed,
};
use crate::columns::Columns;
use crate::compose::{self, ComposeEvent, Tool, Unavailable};
use crate::config::Config;
use crate::detail::{
    DataTable, DetailKey, LogBuffer, LogSearch, Match, Scroll, Subview, compose_config, find_matches, step_match,
};
use crate::editor::{EditResult, SettingsEdit, SettingsResult};
use crate::events::Link;
use crate::help::HelpState;
use crate::i18n::{PATH_SEPARATOR, qualified, t, t_args};
use crate::keys::Action;
use crate::logsave;
use crate::model::{Filter, FilterField, Kind, Snapshot, Sort, VolumeSize, human_size, sort_items};
use crate::mouse::{Bar, ClickTracker, Hit, Hits};
use crate::stats::{self, History, Sample, Stat};
use crate::ui::{RATIO_DEFAULT, RATIO_MAX, RATIO_MIN, ratio_at, ratio_resized};
use columns::ColumnDrag;
use pointer::BarDrag;
pub use pointer::PopupAreas;
#[cfg(test)]
use pointer::{PopupClick, popup_click};

/// The element a view was reached from: the view lists what is related to it.
#[derive(Debug, Clone, PartialEq)]
pub struct Scope {
    pub kind: Kind,
    pub id: String,
    pub label: String,
}

/// A label being typed for an element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliasEdit {
    pub key: String,
    pub text: String,
}

pub struct View {
    pub kind: Kind,
    pub scope: Option<Scope>,
    pub table: TableState,
}

impl View {
    fn new(kind: Kind, scope: Option<Scope>) -> Self {
        Self { kind, scope, table: TableState::default() }
    }

    /// The ids the table shows: the scope first, then the filter, and the order last.
    fn items(
        &self,
        snapshot: &Snapshot,
        filter: &Filter,
        sort: Option<Sort>,
        histories: &HashMap<String, History>,
    ) -> Vec<String> {
        let ids = snapshot.items(self.kind, self.scope.as_ref().map(|s| (s.kind, s.id.as_str())));
        let ids = filter.apply(snapshot, self.kind, ids);
        // The columns after the ordinary ones are the statistics, which live outside the snapshot.
        let stat = sort.and_then(|s| {
            let index = s.column.checked_sub(self.kind.columns().len())?;
            (self.kind == Kind::Containers).then_some((*Stat::ALL.get(index)?, s.descending))
        });
        match stat {
            Some((stat, descending)) => stats::sort_by_stat(ids, histories, stat, descending),
            None => sort_items(snapshot, self.kind, ids, sort),
        }
    }
}

/// Keeps the cursor on the same id after the list changed from `old_ids` to `new_ids`. If the element is gone,
/// the cursor stays at the same position, clamped to the new length.
pub fn reselect(table: &mut TableState, old_ids: &[String], new_ids: &[String]) {
    // select_last() leaves usize::MAX until the next render: clamp it to the real last row.
    let index = table.selected().map(|i| i.min(old_ids.len().saturating_sub(1)));
    let previous = index.and_then(|i| old_ids.get(i));
    let selected = previous
        .and_then(|id| new_ids.iter().position(|n| n == id))
        .or_else(|| (!new_ids.is_empty()).then(|| index.unwrap_or(0).min(new_ids.len() - 1)));
    table.select(selected);
}

/// What the detail panel holds for `Detail::key`.
pub enum Content {
    /// Nothing selected, or a subview computed from the snapshot.
    Empty,
    Loading,
    Text(Vec<String>),
    /// Processes or layers: a table with a header, a selected row and an order.
    Table(DataTable),
    Logs(LogBuffer),
    Stats(History),
    Error(String),
}

pub struct Detail {
    pub key: Option<DetailKey>,
    /// Message key when the container cannot give what the subview shows (stopped, paused): nothing is asked then.
    pub blocked: Option<&'static str>,
    pub content: Content,
    pub scroll: Scroll,
}

/// What the main loop has to do with the background task that feeds the panel.
#[derive(Debug, PartialEq)]
pub enum DetailRequest {
    /// Stop the running task (if any): the new panel needs nothing from Docker.
    Cancel,
    /// Stop the running task (if any) and start one for this key.
    Start(DetailKey),
}

/// What a background task reports. It carries the key it was started for, so late answers are discarded.
#[derive(Debug)]
pub enum DetailEvent {
    Text(Vec<String>),
    Table {
        titles: Vec<String>,
        rows: Vec<Vec<String>>,
    },
    Log {
        stderr: bool,
        bytes: Vec<u8>,
    },
    /// A chunk of the logs of one container of a service or project, to be merged by time with the others.
    SourceLog {
        source: String,
        stderr: bool,
        bytes: Vec<u8>,
    },
    Sample(Sample),
    Error(String),
}

/// What the main loop must do with the real terminal after a key. The app never touches the terminal itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TerminalCommand {
    EnableMouse,
    DisableMouse,
}

/// What the app asks the main loop to do: the app never touches Docker, the terminal or the disk itself. Each one is
/// something the user confirmed or asked for, in the order it was asked.
#[derive(Debug)]
pub enum Effect {
    Action(Confirmed),
    Prune(PruneConfirmed),
    Tool(crate::tools::ToolConfirmed),
    Bulk(BulkConfirmed),
    /// A Compose command, its output streamed to the panel.
    Compose(ComposeConfirmed),
    /// A custom command that runs in the output panel.
    Custom(CustomConfirmed),
    /// A custom command that needs the terminal: it runs outside the TUI.
    Session(CustomConfirmed),
    /// A Compose file to open in the editor (it owns the terminal while it runs).
    EditCompose(EditRequest),
    /// A settings file to edit (or to edit again).
    EditSettings(SettingsEdit),
    /// Connect to another server (the main loop swaps the connection).
    SwitchHost(crate::hosts::Resolved),
    /// A URL to open in the browser.
    Open(String),
    /// The OSC 52 sequence that puts a text on the clipboard.
    Copy(String),
    /// Logs to save: the container name and the text of the file.
    SaveLogs(String, String),
    Terminal(TerminalCommand),
}

/// The warning about options of the configuration file that bitacle-node does not know, if there are any.
pub fn unknown_options(unknown: &[String]) -> Option<String> {
    (!unknown.is_empty()).then(|| {
        t_args("config-unknown", &[("n", (unknown.len() as i64).into()), ("names", unknown.join(", ").into())])
    })
}

/// How long the "logs saved" notice (with the full path) stays through keys and clicks.
const SAVED_NOTICE: Duration = Duration::from_secs(10);

pub struct App {
    pub snapshot: Snapshot,
    /// Navigation path; never empty. The first view is the tab.
    pub stack: Vec<View>,
    pub error: Option<String>,
    /// State of the link with the daemon events, shown in the footer.
    pub link: Link,
    pub quit: bool,
    pub detail: Detail,
    /// Subview chosen for each kind.
    subviews: HashMap<Kind, Subview>,
    pub timestamps: bool,
    /// Settings of the configuration file that the app reads while running.
    pub config: Config,
    /// Whether the movement keys scroll the detail panel instead of moving in the table.
    pub focus: bool,
    /// Share of the body (percentage) that the detail panel takes, and whether it is shown at all.
    pub detail_ratio: u16,
    pub detail_visible: bool,
    /// Whether the border of the panel is being dragged with the mouse.
    dragging: bool,
    bar_drag: Option<BarDrag>,
    /// Visible lines of the detail panel, set when drawing.
    pub detail_height: usize,
    /// Visible columns of the detail panel, set when drawing: the text only moves across if it is wider.
    pub detail_width: usize,
    /// The menu of actions or the confirmation, when open: it takes all the input.
    pub modal: Option<Modal>,
    /// Which button of a confirmation has the focus (`true` = yes); `None` = the default of that confirmation.
    pub confirm_focus: Option<bool>,
    pub popup: PopupAreas,
    /// The help window, when open: like a popup, it takes all the input.
    pub help: Option<HelpState>,
    /// Clickable zones of the last frame, set when drawing.
    pub hits: Hits,
    clicks: ClickTracker,
    /// Filter of each kind of table; it applies to every view of that kind, wherever it was reached from.
    filters: HashMap<Kind, Filter>,
    /// Order of each kind of table, like the filters; absent means the default order.
    sorts: HashMap<Kind, Sort>,
    /// Hidden columns and fixed widths of each kind of table; absent means the table decides.
    columns: HashMap<Kind, Columns>,
    /// The header border being dragged with the mouse.
    column_drag: Option<ColumnDrag>,
    /// The menu of columns, when open (the cursor): like the help, it takes all the input.
    pub columns_menu: Option<usize>,
    /// Whether the keys are being typed into the filter of the current view.
    pub editing_filter: bool,
    /// The user's labels of elements, by `alias_key` (saved in the state file).
    pub aliases: std::collections::BTreeMap<String, String>,
    /// The label being typed, when the editor of a label is open.
    pub editing_alias: Option<AliasEdit>,
    /// Search over the log lines of the panel; it goes away when the panel shows something else.
    pub search: Option<LogSearch>,
    /// How Compose is run here; `None` until detected, or when it is not installed.
    pub compose_tool: Option<Tool>,
    compose_running: bool,
    /// The command that runs in the panel is a custom one, not Compose (the texts of its end differ).
    custom_running: bool,
    /// Result of the last prune, shown in the footer until the next key.
    pub notice: Option<String>,
    /// Until when `notice` survives keys and clicks (only the "logs saved" one, which carries a long path).
    notice_until: Option<Instant>,
    /// Failure of the last action, shown in the footer until the next key.
    pub action_error: Option<String>,
    /// Host of the remote daemon (`DOCKER_HOST`), which published ports are reached on; `None` when local.
    pub web_host: Option<String>,
    /// The `DOCKER_HOST` of a remote daemon (`None` for the local one): Compose runs against it, and the
    /// title and the help say so.
    pub remote_host: Option<String>,
    /// Name of the server chosen from `hosts.toml`, shown in the title.
    pub host_name: Option<String>,
    /// The URL of the daemon in use (`None`: this machine's socket), to mark it in the servers menu and to tell
    /// whether editing the servers changed it.
    pub host_url: Option<String>,
    /// The servers of `hosts.toml`, for the menu to connect to another one.
    pub hosts: Vec<crate::hosts::HostEntry>,
    /// Where the pointer opened the menu (a right click); `None` for the keyboard, which centers it.
    pub menu_anchor: Option<(u16, u16)>,
    /// What the keys and clicks asked the main loop to do, in order (see `take_effects`).
    effects: Vec<Effect>,
    /// Whether the mouse is captured (`M` toggles it, so the terminal can select text meanwhile).
    pub mouse_capture: bool,
    /// Last samples of the running containers of the table, by id (see `wanted_table_stats`).
    pub table_stats: HashMap<String, History>,
    /// Whether the table is wide enough for the statistics columns; set when drawing.
    pub stat_columns: bool,
    /// Whether something visible changed since the last draw. A statistics sample that draws the same text does
    /// not set it, so a quiet table is not redrawn on every interval.
    /// Set when the configuration was reloaded: what changed on screen is not a choice of the user, so the state
    /// file must not take it (see `state::Tracker::rebase`).
    pub state_rebase: bool,
    pub redraw: bool,
    /// Set by the `redraw` action: the main loop clears the terminal before the next draw.
    pub clear_screen: bool,
    /// Short id of the container we run in; hidden from the list unless `show_self` is on.
    pub self_id: Option<String>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            snapshot: Snapshot::default(),
            stack: vec![View::new(Kind::Containers, None)],
            error: None,
            link: Link::Connecting,
            quit: false,
            detail: Detail { key: None, blocked: None, content: Content::Empty, scroll: Scroll::new(false) },
            subviews: HashMap::new(),
            timestamps: false,
            config: Config::default(),
            focus: false,
            detail_ratio: RATIO_DEFAULT,
            detail_visible: true,
            dragging: false,
            bar_drag: None,
            detail_height: 10,
            detail_width: 40,
            modal: None,
            confirm_focus: None,
            popup: PopupAreas::default(),
            help: None,
            hits: Hits::default(),
            clicks: ClickTracker::default(),
            filters: HashMap::new(),
            sorts: HashMap::new(),
            columns: HashMap::new(),
            column_drag: None,
            columns_menu: None,
            editing_filter: false,
            aliases: std::collections::BTreeMap::default(),
            editing_alias: None,
            search: None,
            compose_tool: None,
            compose_running: false,
            custom_running: false,
            notice: None,
            notice_until: None,
            action_error: None,
            web_host: None,
            remote_host: None,
            host_name: None,
            host_url: None,
            hosts: Vec::new(),
            menu_anchor: None,
            mouse_capture: true,
            effects: Vec::new(),
            table_stats: HashMap::new(),
            stat_columns: false,
            state_rebase: false,
            redraw: true,
            clear_screen: false,
            self_id: None,
        }
    }
}

impl App {
    /// An app with the configuration applied: the initial toggles and the settings read later.
    pub fn with_config(config: Config) -> Self {
        let mut app = Self { timestamps: config.logs.timestamps, ..Self::default() };
        if config.hide_stopped {
            for kind in [Kind::Containers, Kind::Images, Kind::Volumes, Kind::Services, Kind::Networks] {
                app.filters.insert(kind, Filter { hide_stopped: true, ..Default::default() });
            }
        }
        app.mouse_capture = config.mouse;
        if let (_, Some(_)) = config.logs.time_format() {
            app.notice =
                Some(t_args("logs-format-invalid", &[("format", config.logs.timestamp_format.as_str().into())]));
        }
        app.config = config;
        app
    }

    /// What the user can change while running and the state file remembers (see `state`).
    pub fn state(&self) -> crate::state::State {
        use crate::ansi::ColorMode;
        let hide = self.hides_stopped();
        crate::state::State {
            color: Some(if self.config.color { ColorMode::Always } else { ColorMode::Never }),
            mouse: Some(self.mouse_capture),
            hide_stopped: Some(hide),
            timestamps: Some(self.timestamps),
            language: self.config.language.clone(),
            theme: Some(self.config.theme.preset.name().to_owned()),
            panel_visible: Some(self.detail_visible),
            panel_ratio: Some(self.detail_ratio),
            sorts: self
                .sorts
                .iter()
                .filter_map(|(kind, sort)| {
                    let (name, _) = crate::config::KIND_NAMES.iter().find(|(_, k)| k == kind)?;
                    Some(((*name).to_owned(), Some((sort.column, sort.descending))))
                })
                .collect(),
            columns: self
                .columns
                .iter()
                .filter_map(|(kind, columns)| {
                    let (name, _) = crate::config::KIND_NAMES.iter().find(|(_, k)| k == kind)?;
                    Some(((*name).to_owned(), columns.clone()))
                })
                .collect(),
            aliases: self.aliases.clone(),
        }
    }

    /// Whether the stopped elements are hidden (the toggle only applies to containers and services).
    fn hides_stopped(&self) -> bool {
        [Kind::Containers, Kind::Services].iter().any(|k| self.filters.get(k).is_some_and(|f| f.hide_stopped))
    }

    /// Puts the parts of the saved state that are not options of the configuration: the panel and the orders.
    pub fn apply_state(&mut self, state: &crate::state::State) {
        self.aliases = state.aliases.clone();
        if let Some(visible) = state.panel_visible {
            self.detail_visible = visible;
        }
        if let Some(ratio) = state.panel_ratio {
            self.detail_ratio = ratio.clamp(RATIO_MIN, RATIO_MAX);
        }
        for (name, sort) in &state.sorts {
            let Some((_, kind)) = crate::config::KIND_NAMES.iter().find(|(n, _)| n == name) else { continue };
            // A column the table no longer has (an older state) is dropped.
            if let Some((column, descending)) = sort.filter(|(column, _)| *column < kind.sortable_columns()) {
                self.sorts.insert(*kind, Sort { column, descending });
            }
        }
        for (name, saved) in &state.columns {
            let Some((_, kind)) = crate::config::KIND_NAMES.iter().find(|(n, _)| n == name) else { continue };
            // Columns the table no longer has (an older state) are dropped.
            let total = kind.sortable_columns();
            let mut columns = saved.clone();
            columns.hidden.retain(|c| *c < total);
            columns.widths.retain(|c, _| *c < total);
            if !columns.is_default() {
                self.columns.insert(*kind, columns);
            }
        }
    }

    /// What the keys and clicks asked for since the last call, in order, for the main loop to do.
    pub fn take_effects(&mut self) -> Vec<Effect> {
        std::mem::take(&mut self.effects)
    }

    /// Turns the mouse capture on or off and asks the main loop to do it in the terminal.
    fn set_mouse(&mut self, on: bool) {
        self.mouse_capture = on;
        self.effects.push(Effect::Terminal(if on {
            TerminalCommand::EnableMouse
        } else {
            TerminalCommand::DisableMouse
        }));
    }

    #[allow(clippy::expect_used, reason = "the stack always holds the base view")]
    pub fn view(&self) -> &View {
        self.stack.last().expect("the view stack is never empty")
    }

    #[allow(clippy::expect_used, reason = "the stack always holds the base view")]
    fn view_mut(&mut self) -> &mut View {
        self.stack.last_mut().expect("the view stack is never empty")
    }

    /// Ids shown by the current view.
    pub fn items(&self) -> Vec<String> {
        self.view().items(&self.snapshot, self.filter(), self.sort(), &self.table_stats)
    }

    /// The order of the kind of the current view.
    pub fn sort(&self) -> Option<Sort> {
        self.sorts.get(&self.view().kind).copied()
    }

    /// Sorts the table by a column (see `Sort::press`), or removes the order with `None`. The cursor stays on its
    /// element: the order never changes which elements there are.
    fn press_column(&mut self, column: Option<usize>) {
        let previous = self.selected_id();
        let kind = self.view().kind;
        let next = column.and_then(|c| (c < kind.sortable_columns()).then(|| Sort::press(self.sort(), c)));
        match next {
            Some(Some(sort)) => self.sorts.insert(kind, sort),
            Some(None) | None => self.sorts.remove(&kind),
        };
        self.keep_selection(previous);
    }

    /// Puts the cursor back on `previous` after the rows changed (order, filter), or on the first row if it is gone.
    fn keep_selection(&mut self, previous: Option<String>) {
        let items = self.items();
        let selected =
            previous.and_then(|id| items.iter().position(|i| *i == id)).or_else(|| (!items.is_empty()).then_some(0));
        self.view_mut().table.select(selected);
    }

    /// The filter of the kind of the current view.
    pub fn filter(&self) -> &Filter {
        static NONE: Filter = Filter { text: String::new(), field: FilterField::All, hide_stopped: false };
        self.filters.get(&self.view().kind).unwrap_or(&NONE)
    }

    /// Changes the filter of the current view's kind. The cursor stays on its element if it still passes the
    /// filter, and goes to the first row if not.
    fn change_filter(&mut self, change: impl FnOnce(&mut Filter)) {
        let previous = self.selected_id();
        let kind = self.view().kind;
        change(self.filters.entry(kind).or_default());
        self.keep_selection(previous);
    }

    /// Moves the filter to the next field the current tab has.
    fn next_filter_field(&mut self) {
        let kind = self.view().kind;
        self.change_filter(|f| f.field = f.field.next(kind));
    }

    /// The key of the label of an element: the kind, the name (it survives a recreated container or image tag)
    /// and the server when there is one. A label is kept when its element goes away, so it is there again if the
    /// element comes back with the same name.
    pub fn alias_key(&self, kind: Kind, id: &str) -> String {
        let host = self.daemon_name().map_or_default(|h| format!("{h}/"));
        let (name, _) = crate::config::KIND_NAMES.iter().find(|(_, k)| *k == kind).copied().unwrap_or(("", kind));
        format!("{host}{name}:{}", self.snapshot.label(kind, id))
    }

    /// The label the user gave to an element.
    pub fn alias_of(&self, kind: Kind, id: &str) -> Option<&str> {
        self.aliases.get(&self.alias_key(kind, id)).map(String::as_str)
    }

    /// Opens the label editor for an element, with the current label as the starting text.
    pub fn start_alias(&mut self, kind: Kind, id: &str) {
        let key = self.alias_key(kind, id);
        let text = self.aliases.get(&key).cloned().unwrap_or_default();
        self.editing_filter = false;
        self.editing_alias = Some(AliasEdit { key, text });
    }

    pub fn selected_id(&self) -> Option<String> {
        let items = self.items();
        let index = self.view().table.selected()?.min(items.len().checked_sub(1)?);
        items.into_iter().nth(index)
    }

    /// Takes the result of a reload. A failure is shown, not fatal, and keeps the last data.
    pub fn on_snapshot(&mut self, result: Result<Snapshot>) {
        match result {
            Ok(mut new) => {
                if !self.config.show_self {
                    let own = self.self_id.as_deref();
                    new.containers.retain(|c| !crate::selfid::is_self(own, &c.id));
                }
                // The sizes come from another read: a reload keeps those it already knows.
                let known: HashMap<&str, VolumeSize> =
                    self.snapshot.volumes.iter().map(|v| (v.name.as_str(), v.size)).collect();
                for volume in &mut new.volumes {
                    volume.size = known.get(volume.name.as_str()).copied().unwrap_or_default();
                }
                let old = std::mem::replace(&mut self.snapshot, new);
                // Every view of the path keeps its cursor on the same element, not only the visible one.
                for view in &mut self.stack {
                    let filter = self.filters.get(&view.kind).cloned().unwrap_or_default();
                    let sort = self.sorts.get(&view.kind).copied();
                    let (old_ids, new_ids) = (
                        view.items(&old, &filter, sort, &self.table_stats),
                        view.items(&self.snapshot, &filter, sort, &self.table_stats),
                    );
                    reselect(&mut view.table, &old_ids, &new_ids);
                }
                // A container that stopped (or is gone) has no statistics any more.
                let running: std::collections::HashSet<&str> =
                    self.snapshot.containers.iter().filter(|c| c.running).map(|c| c.id.as_str()).collect();
                self.table_stats.retain(|id, _| running.contains(id.as_str()));
                self.error = None;
            }
            Err(e) => self.error = Some(format!("{e:#}")),
        }
    }

    /// Whether the volume sizes are worth a `system df`: the volume table is the active one and shows SIZE.
    pub fn wants_volume_sizes(&self) -> bool {
        self.view().kind == Kind::Volumes && !self.columns().is_hidden(2)
    }

    /// The sizes of a df read. A volume the read does not mention (created after it) stays as it was.
    /// Returns whether a size changed: the table is redrawn only then.
    pub fn on_volume_sizes(&mut self, sizes: &HashMap<String, VolumeSize>) -> bool {
        let mut changed = false;
        for volume in &mut self.snapshot.volumes {
            if let Some(size) = sizes.get(&volume.name).filter(|s| **s != volume.size) {
                volume.size = *size;
                changed = true;
            }
        }
        changed
    }

    /// A sample of the statistics of a container of the table. One that arrives after the container stopped is
    /// dropped, or it would bring back the history that stopping removed. Returns whether what the table shows
    /// changed: a sample that draws exactly the same cells does not need a redraw.
    pub fn on_table_sample(&mut self, id: &str, sample: Sample) -> bool {
        if !self.snapshot.containers.iter().any(|c| c.id == id && c.running) {
            return false;
        }
        let before = Stat::ALL.map(|stat| stats::cell_of(self.table_stats.get(id).and_then(History::last), stat));
        // The table only shows the last value: keeping the whole history here would cost memory for hundreds of
        // containers and nothing would read it.
        let history = self.table_stats.entry(id.to_owned()).or_insert_with(|| History::with_window(2));
        history.push(sample);
        let after = Stat::ALL.map(|stat| stats::cell_of(history.last(), stat));
        if before == after {
            return false;
        }
        // A value that changed off screen is not visible by itself, but when the table is sorted by a statistic it
        // can move rows in or out of view, so that order always needs a redraw.
        let sorted_by_stat = self.sort().is_some_and(|sort| sort.column >= self.view().kind.columns().len());
        sorted_by_stat || self.visible_row(id)
    }

    /// Whether `id` is one of the rows the table can show now. `true` before the first draw, when the size is not
    /// known yet: drawing once more is harmless, missing a change is not.
    fn visible_row(&self, id: &str) -> bool {
        let height = usize::from(self.hits.table.height.saturating_sub(1));
        if height == 0 {
            return true;
        }
        let offset = self.view().table.offset();
        self.items().iter().skip(offset).take(height).any(|row| row == id)
    }

    /// The containers the table needs live statistics of: every running one of the active table (not only the rows
    /// on screen, so sorting by CPU or memory has data for all), if the columns are shown and the option is on.
    pub fn wanted_table_stats(&self) -> Vec<String> {
        if self.view().kind != Kind::Containers || !self.stat_columns || !self.config.stats.table {
            return Vec::new();
        }
        stats::running_ids(&self.snapshot, &self.items())
    }

    /// The pieces of the title path, each with the length of the stack that clicking it goes back to. The last one
    /// carries the number of elements.
    pub fn path_segments(&self) -> Vec<(String, usize)> {
        let mut segments = vec![(self.stack[0].kind.title(), 1)];
        for (i, view) in self.stack.iter().enumerate().skip(1) {
            // The scope names the element of the previous kind: `Services (web) > Containers`.
            if let (Some(scope), Some(prev)) = (view.scope.as_ref(), segments.last_mut()) {
                *prev = (qualified(&prev.0, &scope.label), i);
            }
            segments.push((view.kind.title(), i + 1));
        }
        let count = self.items().len() as i64;
        if let Some((last, _)) = segments.last_mut() {
            *last = qualified(last, count);
        }
        segments
    }

    /// Title path: `Images (nginx:1) > Containers (web) > Volumes (2)`.
    pub fn path(&self) -> String {
        let texts: Vec<String> = self.path_segments().into_iter().map(|(text, _)| text).collect();
        texts.join(PATH_SEPARATOR)
    }

    /// Clears the notice at a key or a click, unless it is one that must stay a while longer.
    fn expire_notice(&mut self) {
        if self.notice_until.is_some_and(|until| Instant::now() < until) {
            return;
        }
        (self.notice, self.notice_until) = (None, None);
    }

    fn move_selection(&mut self, delta: isize) {
        if self.focus {
            if !self.move_row(delta) {
                self.scroll_detail(delta);
            }
        } else {
            self.move_table(delta);
        }
    }

    fn move_table(&mut self, delta: isize) {
        let len = self.items().len();
        if len == 0 {
            return;
        }
        let current = self.view().table.selected().unwrap_or(0).min(len - 1) as isize;
        self.view_mut().table.select(Some((current + delta).clamp(0, len as isize - 1) as usize));
    }

    /// Opens a tab: the path starts again from it.
    fn switch_tab(&mut self, kind: Kind) {
        self.editing_filter = false;
        self.stack = vec![View::new(kind, None)];
        self.snapshot_select_first();
    }

    /// Moves to the previous or next tab (`[` `]`), wrapping around.
    pub(super) fn step_tab(&mut self, delta: isize) {
        let all = Kind::ALL;
        let current = all.iter().position(|k| *k == self.stack[0].kind).unwrap_or(0) as isize;
        self.switch_tab(all[(current + delta).rem_euclid(all.len() as isize) as usize]);
    }

    fn snapshot_select_first(&mut self) {
        if !self.items().is_empty() {
            self.view_mut().table.select(Some(0));
        }
    }

    /// Pushes the view of `target` restricted to the selected element. Nothing happens without a selection.
    fn follow(&mut self, target: Kind) {
        let Some(id) = self.selected_id() else { return };
        let kind = self.view().kind;
        let label = self.snapshot.label(kind, &id);
        self.stack.push(View::new(target, Some(Scope { kind, id, label })));
        self.snapshot_select_first();
    }

    /// `Enter`: follows the chain image/service/volume/network -> containers, container -> volumes.
    fn enter(&mut self) {
        let target = match self.view().kind {
            Kind::Images | Kind::Services | Kind::Volumes | Kind::Networks => Kind::Containers,
            Kind::Containers => Kind::Volumes,
        };
        let Some(id) = self.selected_id() else { return };
        // Never push a view that would be empty: say why there is nothing to see instead.
        if self.snapshot.related(self.view().kind, &id, target).is_empty() {
            let key = match target {
                Kind::Volumes => "enter-no-volumes",
                _ => "enter-no-containers",
            };
            self.modal = Some(Modal::Alert(t(key)));
            return;
        }
        self.follow(target);
    }

    fn back(&mut self) {
        if self.stack.len() > 1 {
            self.stack.pop();
        }
    }

    /// Adds a text to the notice of the footer, after what it already says.
    pub fn add_notice(&mut self, text: String) {
        self.notice = Some(match self.notice.take() {
            Some(notice) => format!("{notice} | {text}"),
            None => text,
        });
    }

    fn say(&mut self, text: String) {
        self.notice = Some(text);
        self.notice_until = Some(Instant::now() + SAVED_NOTICE);
    }

    /// The daemon bitacle-node looks at, as the user knows it (the name in `hosts.toml`, or the URL): `None` for this
    /// machine's. The tools' confirmation names it and the labels are kept per daemon.
    fn daemon_name(&self) -> Option<&str> {
        self.host_name.as_deref().or(self.remote_host.as_deref())
    }

    /// `i`/`s`/`c`/`v`/`n`: opens the `target` tab restricted to what is related to the selected element, so the
    /// title path reads `Images (nginx:1) > Containers (2)` and clicking `Images` (or `Backspace`) comes back.
    /// Without anything related it warns instead of opening an empty table; on the kind already shown it does nothing.
    fn jump(&mut self, target: Kind) {
        let kind = self.view().kind;
        let Some(id) = self.selected_id() else { return };
        if target == kind {
            return;
        }
        if self.snapshot.related(kind, &id, target).is_empty() {
            let label = self.snapshot.label(kind, &id);
            self.modal =
                Some(Modal::Alert(t_args("jump-none", &[("kind", target.title().into()), ("name", label.into())])));
            return;
        }
        self.follow(target);
    }
}

#[cfg(test)]
mod tests;
