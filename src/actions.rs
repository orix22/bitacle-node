//! Actions on the selected element and the state machine of the menu and the confirmation. Pure logic: nothing
//! here talks to Docker or draws, so all of it is testable. The only way to get a `Confirmed` (the one thing the
//! Docker side accepts) is to go through the confirmation.

mod bulk;
mod clean;
mod compose_menu;

pub use bulk::*;
pub use clean::*;
pub use compose_menu::*;

use crate::compose::{self, ComposeAction, Context, Tool, Unavailable};
use crate::config::CustomCommand;
use crate::custom;
use crate::editor::{SettingsEdit, SettingsFile};
use crate::menu::{self, MenuEntry, actions_for_element};
use crate::model::{Container, FilterField, Kind, Snapshot};
use crate::tools::{self, CleanTool, ToolConfirmed};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// An interactive shell inside the container (`docker exec -it`).
    Shell,
    /// The input and output of the main process (`docker attach`).
    Attach,
    Start,
    Stop,
    Restart,
    Pause,
    Unpause,
    Remove,
    /// Opens a published port in the browser (`w`).
    Web,
    /// Saves the logs held by the panel to a file (`s` on the logs).
    SaveLogs,
}

impl Action {
    /// Key of the text of the menu entry.
    pub fn label_key(self) -> &'static str {
        match self {
            Action::Shell => "action-shell",
            Action::Attach => "action-attach",
            Action::Start => "action-start",
            Action::Stop => "action-stop",
            Action::Restart => "action-restart",
            Action::Pause => "action-pause",
            Action::Unpause => "action-unpause",
            Action::Remove => "action-remove",
            Action::Web => "action-web",
            Action::SaveLogs => "action-save-logs",
        }
    }

    pub fn destructive(self) -> bool {
        self == Action::Remove
    }
}

/// The element an action is for. The name is for the texts; Docker gets the id.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub kind: Kind,
    pub id: String,
    pub name: String,
}

/// An action the user has confirmed. The field is private to this module, so it cannot be built elsewhere.
#[derive(Clone, Debug, PartialEq)]
pub struct Confirmed {
    pub target: Target,
    pub action: Action,
    _private: (),
}

/// What else an action touches, computed from the relations of the snapshot.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Impact {
    /// Names of the containers that use the image, mount the volume or are attached to the network.
    pub containers: Vec<String>,
    /// Compose project/service the container belongs to, which may bring it back.
    pub service: Option<String>,
    /// The container runs privileged: a shell in it is a shell on the host, almost.
    pub privileged: bool,
}

/// A shell (or an attach) needs a container that runs and is not frozen (`exec` fails on a paused one).
pub fn exec_available(running: bool, paused: bool) -> bool {
    running && !paused
}

/// Actions that make sense for the element, given its state (never «start» a container that runs).
pub fn available(snapshot: &Snapshot, kind: Kind, id: &str) -> Vec<Action> {
    match kind {
        Kind::Containers => {
            let Some(c) = snapshot.containers.iter().find(|c| c.id == id) else { return Vec::new() };
            let mut actions = if c.paused {
                vec![Action::Unpause, Action::Stop]
            } else if exec_available(c.running, c.paused) {
                vec![Action::Shell, Action::Attach, Action::Stop, Action::Restart, Action::Pause, Action::Remove]
            } else {
                vec![Action::Start, Action::Restart, Action::Remove]
            };
            if !c.published.is_empty() {
                actions.insert(0, Action::Web);
            }
            // Every container has logs, running or not.
            actions.push(Action::SaveLogs);
            actions
        }
        Kind::Images if snapshot.images.iter().any(|i| i.id == id) => vec![Action::Remove],
        Kind::Volumes if snapshot.volumes.iter().any(|v| v.name == id) => vec![Action::Remove],
        // Docker refuses to remove its own networks: do not even offer it.
        Kind::Networks if snapshot.network(id).is_some_and(|n| !n.is_predefined()) => vec![Action::Remove],
        _ => Vec::new(),
    }
}

/// The target of an element of the snapshot, with the name the texts use.
pub fn target(snapshot: &Snapshot, kind: Kind, id: &str) -> Target {
    Target { kind, id: id.to_owned(), name: snapshot.label(kind, id) }
}

pub fn impact(snapshot: &Snapshot, target: &Target) -> Impact {
    match target.kind {
        Kind::Images | Kind::Volumes | Kind::Networks => Impact {
            containers: snapshot.containers_of(target.kind, &target.id).iter().map(|c| c.name.clone()).collect(),
            service: None,
            privileged: false,
        },
        Kind::Containers => {
            let container = snapshot.containers.iter().find(|c| c.id == target.id);
            Impact {
                containers: Vec::new(),
                service: container.and_then(|c| c.service.as_ref()).map(|id| snapshot.label(Kind::Services, id)),
                privileged: container.is_some_and(|c| c.privileged),
            }
        }
        Kind::Services => Impact::default(),
    }
}

/// What the popup shows. `None` in `App` means there is no popup.
#[derive(Clone, Debug, PartialEq)]
pub enum Modal {
    /// The entries of `menu::actions_for_element`; empty when the element has none (the popup then says so).
    Menu {
        target: Target,
        entries: Vec<MenuEntry>,
        cursor: usize,
    },
    /// The general menu (`m`): the actions of the selected element (`target`, if any) and then those of the whole
    /// program that make sense now.
    Main {
        target: Option<Target>,
        entries: Vec<MenuEntry>,
        cursor: usize,
    },
    Confirm {
        target: Target,
        action: Action,
        impact: Impact,
    },
    /// The URLs to choose from when a container publishes several ports (`w`).
    WebMenu {
        urls: Vec<String>,
        cursor: usize,
    },
    /// Which settings file to edit (`o`): the servers or the configuration.
    SettingsMenu {
        cursor: usize,
    },
    /// The language of the texts, chosen among the embedded ones.
    LanguageMenu {
        cursor: usize,
    },
    /// The servers of `hosts.toml` to connect to (`O`): what each entry connects to, and its text.
    HostMenu {
        servers: Vec<(String, crate::hosts::Resolved)>,
        cursor: usize,
    },
    /// The color theme, chosen among the built-in ones (`theme::Preset::all`).
    /// `shown` is the theme being previewed: the last one the cursor stood on (the entries after the themes are the
    /// «Accept» and «Cancel» buttons).
    ThemeMenu {
        cursor: usize,
        shown: usize,
    },
    /// The file the user saved is not valid: edit it again or discard (the reason is in `errors`).
    SettingsInvalid {
        edit: SettingsEdit,
        errors: Vec<String>,
        cursor: usize,
    },
    /// The single menu of cleaning (`D`): the prune of each kind and the tools, see `CLEAN_ENTRIES`.
    CleanMenu {
        cursor: usize,
    },
    PruneConfirm {
        kind: Kind,
        targets: Vec<Target>,
        bytes: Option<u64>,
    },
    /// Nothing of that kind to clean: a message, nothing to confirm.
    PruneEmpty {
        kind: Kind,
    },
    /// What a tool will remove, on which daemon (`host`, `None` for this machine's) and, when known, how much space
    /// it frees. A reinforced tool (`CleanTool::reinforced`) needs a second yes: `armed` says the first one was given.
    ToolConfirm {
        tool: CleanTool,
        host: Option<String>,
        bytes: Option<u64>,
        armed: bool,
    },
    /// The groups a bulk action can be applied to (`b`).
    BulkMenu {
        groups: Vec<BulkGroup>,
        cursor: usize,
    },
    /// The bulk actions (`BULK_ACTIONS`) for a chosen group.
    BulkActions {
        group: BulkGroup,
        cursor: usize,
    },
    /// Every container the action will touch, by name: only a `y` runs it.
    BulkConfirm {
        group: BulkGroup,
        action: Action,
        targets: Vec<Target>,
    },
    /// A message with nothing to confirm.
    BulkNote(BulkNote),
    /// A warning that a requested action cannot be done: a dialog with a «Confirm» button (`Enter` or a click).
    Alert(String),
    /// The Compose actions (`u`) of the selected element's project.
    ComposeMenu {
        tool: Tool,
        context: Context,
        /// The remote `DOCKER_HOST`, when the daemon is not this machine's.
        remote: Option<String>,
        actions: Vec<ComposeAction>,
        cursor: usize,
    },
    /// Which of the several Compose files of the project to edit.
    ComposeFilePick {
        tool: Tool,
        context: Context,
        cursor: usize,
    },
    /// The exact command that will run: only a `y` runs it.
    ComposeConfirm {
        action: ComposeAction,
        project: String,
        command: Vec<String>,
        /// Environment variables of the child process (`DOCKER_HOST` for a remote daemon).
        env: Vec<(String, String)>,
        /// The volumes a `down --volumes` removes (shown in the confirmation); empty for the other actions.
        volumes: Vec<String>,
        /// A reinforced action needs a second yes: `armed` says the first one was given.
        armed: bool,
    },
    /// The exact, already expanded command of a custom command: only a `y` runs it.
    CustomConfirm {
        name: String,
        command: Vec<String>,
        attach: bool,
    },
    /// Why there are no Compose actions here.
    ComposeNote(Unavailable),
    /// The output of the command that runs (or ran), in a panel.
    ComposeOutput(ComposeOutput),
}

/// What the output panel shows.
#[derive(Clone, Debug, PartialEq)]
pub struct ComposeOutput {
    pub title: String,
    pub lines: Vec<String>,
    pub status: ComposeStatus,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ComposeStatus {
    Running,
    Exited(i32),
    Failed(String),
}

/// Lines of output kept: a long `build` must not grow without limit.
const OUTPUT_LINES: usize = 500;

impl ComposeOutput {
    pub fn new(title: String) -> Self {
        Self { title, lines: Vec::new(), status: ComposeStatus::Running }
    }

    pub fn push(&mut self, line: String) {
        self.lines.push(line);
        if self.lines.len() > OUTPUT_LINES {
            self.lines.remove(0);
        }
    }
}

/// What a key or a click did to the popup.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    /// The popup stays open (or was changed).
    Keep(Modal),
    Close,
    /// The user confirmed: this is the only place that creates a `Confirmed`.
    Run(Confirmed),
    /// The user confirmed a prune: the only place that creates a `PruneConfirmed`.
    RunPrune(PruneConfirmed),
    /// The user confirmed a cleaning tool: the only place that creates a `ToolConfirmed`.
    RunTool(ToolConfirmed),
    /// The tools menu.
    OpenClean,
    /// The language menu (an entry of the settings menu).
    OpenLanguage,
    OpenTheme,
    SwitchHost(crate::hosts::Resolved),
    /// Press this key of the program (a `Global` entry of the general menu).
    RunKey(crate::keys::Action),
    SetTheme(crate::theme::Preset),
    /// The user chose this language code: it is saved and applies after a restart.
    SetLanguage(&'static str),
    /// The user confirmed a bulk action: the only place that creates a `BulkConfirmed`.
    RunBulk(BulkConfirmed),
    /// The user confirmed a Compose command: the only place that creates a `ComposeConfirmed`.
    RunCompose(ComposeConfirmed),
    /// The user chose the Compose file to edit.
    EditCompose(EditRequest),
    /// The user chose a settings file to edit (or to edit again).
    EditSettings(SettingsEdit),
    /// The user confirmed a custom command: the only place that creates a `CustomConfirmed`.
    RunCustom(CustomConfirmed),
    /// Open the published ports of this container (id) in the browser.
    OpenWeb(String),
    /// Save the logs shown for this container (id) to a file.
    SaveLogs(String),
    /// Open this URL in the browser: opening one is harmless, so it needs no confirmation.
    Open(String),
    /// The Compose menu (or its note) of the selected element.
    OpenCompose,
    /// The group actions for the selected element.
    OpenBulk,
    /// Show the related elements of this kind.
    Jump(Kind),
    /// Put this text on the clipboard.
    Copy(String),
    /// Fill the filter of the tab with this field and text.
    FilterBy(FilterField, String),
    /// Edit the user's label of this element.
    EditAlias(Kind, String),
}

/// The settings files of the menu `o`, in order.
pub const SETTINGS_FILES: [SettingsFile; 2] = [SettingsFile::Hosts, SettingsFile::Config];

pub fn open_settings() -> Modal {
    Modal::SettingsMenu { cursor: 0 }
}

pub fn settings_menu_step(modal: Modal, input: MenuInput) -> Outcome {
    let Modal::SettingsMenu { cursor } = modal else { return Outcome::Close };
    // The files first, then «Language» and «Theme».
    match navigate(cursor, SETTINGS_FILES.len() + 2, input) {
        Nav::Cursor(cursor) => Outcome::Keep(Modal::SettingsMenu { cursor }),
        Nav::Chosen(i) if i == SETTINGS_FILES.len() => Outcome::OpenLanguage,
        Nav::Chosen(i) if i == SETTINGS_FILES.len() + 1 => Outcome::OpenTheme,
        Nav::Chosen(i) => Outcome::EditSettings(SettingsEdit::new(SETTINGS_FILES[i])),
        Nav::Close => Outcome::Close,
    }
}

/// The theme menu: every theme, then «Accept» and «Cancel». The cursor on a theme previews it (see `App::apply`).
pub fn theme_menu_step(modal: Modal, input: MenuInput) -> Outcome {
    let Modal::ThemeMenu { cursor, shown } = modal else { return Outcome::Close };
    let presets = crate::theme::Preset::all();
    let n = presets.len();
    match navigate(cursor, n + 2, input) {
        Nav::Cursor(cursor) => {
            Outcome::Keep(Modal::ThemeMenu { cursor, shown: if cursor < n { cursor } else { shown } })
        }
        // Enter on a theme accepts it, like «Accept».
        Nav::Chosen(i) if i < n => Outcome::SetTheme(presets[i]),
        Nav::Chosen(i) if i == n => Outcome::SetTheme(presets[shown.min(n - 1)]),
        Nav::Chosen(_) | Nav::Close => Outcome::Close,
    }
}

/// The general menu: an entry of the element goes the way it does in its own menu; one of the program presses its key.
pub fn main_menu_step(snapshot: &Snapshot, modal: Modal, input: MenuInput) -> Outcome {
    let Modal::Main { target, entries, cursor } = modal else { return Outcome::Close };
    match navigate(cursor, entries.len(), input) {
        Nav::Cursor(cursor) => Outcome::Keep(Modal::Main { target, entries, cursor }),
        Nav::Chosen(i) => match (&entries[i], &target) {
            (MenuEntry::Global(action, _), _) => Outcome::RunKey(*action),
            (_, Some(target)) => choose_menu_entry(snapshot, target, &entries, i),
            (_, None) => Outcome::Close,
        },
        Nav::Close => Outcome::Close,
    }
}

pub fn host_menu_step(modal: Modal, input: MenuInput) -> Outcome {
    let Modal::HostMenu { servers, cursor } = modal else { return Outcome::Close };
    match navigate(cursor, servers.len(), input) {
        Nav::Cursor(cursor) => Outcome::Keep(Modal::HostMenu { servers, cursor }),
        Nav::Chosen(i) => Outcome::SwitchHost(servers[i].1.clone()),
        Nav::Close => Outcome::Close,
    }
}

pub fn language_menu_step(modal: Modal, input: MenuInput) -> Outcome {
    let Modal::LanguageMenu { cursor } = modal else { return Outcome::Close };
    let codes = crate::i18n::supported_languages();
    match navigate(cursor, codes.len(), input) {
        Nav::Cursor(cursor) => Outcome::Keep(Modal::LanguageMenu { cursor }),
        Nav::Chosen(i) => Outcome::SetLanguage(codes[i]),
        Nav::Close => Outcome::Close,
    }
}

/// «Edit again» (entry 0) or «discard» (entry 1). Discarding needs nothing more: the file already went back to
/// what it was when the invalid text was found.
pub fn settings_invalid_step(modal: Modal, input: MenuInput) -> Outcome {
    let Modal::SettingsInvalid { edit, errors, cursor } = modal else { return Outcome::Close };
    match navigate(cursor, 2, input) {
        Nav::Cursor(cursor) => Outcome::Keep(Modal::SettingsInvalid { edit, errors, cursor }),
        Nav::Chosen(0) => Outcome::EditSettings(edit),
        // Esc is «discard» too: nothing invalid is ever applied.
        Nav::Chosen(_) | Nav::Close => Outcome::Close,
    }
}

/// Opens the menu for an element; `None` when it has no entries at all.
pub fn open(
    snapshot: &Snapshot,
    kind: Kind,
    id: &str,
    custom: &[CustomCommand],
    tool: Option<Tool>,
    host: Option<&str>,
) -> Option<Modal> {
    let entries = actions_for_element(snapshot, kind, id, custom, tool, host);
    (!entries.is_empty()).then(|| Modal::Menu { target: target(snapshot, kind, id), entries, cursor: 0 })
}

/// A custom command the user has confirmed: exactly the command that was shown. Private field: only the
/// confirmation builds it.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomConfirmed {
    pub name: String,
    pub command: Vec<String>,
    pub attach: bool,
    _private: (),
}

/// The confirmation of a custom command, with the command already expanded for the element.
fn choose_custom(snapshot: &Snapshot, target: &Target, command: &CustomCommand) -> Modal {
    let element = custom::element_of(snapshot, target.kind, &target.id);
    Modal::CustomConfirm {
        name: command.name.clone(),
        command: custom::expand(&command.command, &element),
        attach: command.attach,
    }
}

/// Opens the confirmation of a shell directly (the `E` key); `None` when the container cannot take one.
pub fn open_shell(snapshot: &Snapshot, kind: Kind, id: &str) -> Option<Modal> {
    (kind == Kind::Containers && available(snapshot, kind, id).contains(&Action::Shell))
        .then(|| choose(snapshot, &target(snapshot, kind, id), Action::Shell))
}

/// Opens the confirmation of an attach directly (the `a` key); `None` when the container is not running.
pub fn open_attach(snapshot: &Snapshot, kind: Kind, id: &str) -> Option<Modal> {
    (kind == Kind::Containers && available(snapshot, kind, id).contains(&Action::Attach))
        .then(|| choose(snapshot, &target(snapshot, kind, id), Action::Attach))
}

/// Picks an entry of the menu: shows the confirmation of that action with its impact.
fn choose(snapshot: &Snapshot, target: &Target, action: Action) -> Modal {
    Modal::Confirm { target: target.clone(), action, impact: impact(snapshot, target) }
}

/// What a menu input means for a list of `len` entries with the cursor at `cursor`: the same for every menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Nav {
    /// The menu stays open with the cursor here (moved, or not).
    Cursor(usize),
    /// This entry was chosen (always a valid index).
    Chosen(usize),
    Close,
}

fn navigate(cursor: usize, len: usize, input: MenuInput) -> Nav {
    let last = len.saturating_sub(1);
    match input {
        MenuInput::Down => Nav::Cursor((cursor + 1).min(last)),
        MenuInput::Up => Nav::Cursor(cursor.saturating_sub(1)),
        MenuInput::Choose if len > 0 => Nav::Chosen(cursor.min(last)),
        MenuInput::Pick(i) if i < len => Nav::Chosen(i),
        MenuInput::Choose | MenuInput::Pick(_) | MenuInput::Ignore => Nav::Cursor(cursor),
        MenuInput::Cancel => Nav::Close,
    }
}

/// A movement or a choice in the menu, independent of the input device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuInput {
    Down,
    Up,
    Choose,
    /// Choose this entry directly (a click).
    Pick(usize),
    Cancel,
    Ignore,
}

/// What choosing an entry of the menu leads to: the web entry opens ports, the rest ask for confirmation.
fn choose_entry(snapshot: &Snapshot, target: &Target, action: Action) -> Outcome {
    match action {
        Action::Web => Outcome::OpenWeb(target.id.clone()),
        Action::SaveLogs => Outcome::SaveLogs(target.id.clone()),
        _ => Outcome::Keep(choose(snapshot, target, action)),
    }
}

/// The menu of URLs: the one chosen is opened.
pub fn web_menu_step(modal: Modal, input: MenuInput) -> Outcome {
    let Modal::WebMenu { urls, cursor } = modal else { return Outcome::Close };
    match navigate(cursor, urls.len(), input) {
        Nav::Cursor(cursor) => Outcome::Keep(Modal::WebMenu { urls, cursor }),
        Nav::Chosen(i) => Outcome::Open(urls[i].clone()),
        Nav::Close => Outcome::Close,
    }
}

/// The entry `i` of the menu.
fn choose_menu_entry(snapshot: &Snapshot, target: &Target, entries: &[MenuEntry], i: usize) -> Outcome {
    match &entries[i] {
        MenuEntry::Action(action) => choose_entry(snapshot, target, *action),
        MenuEntry::Compose => Outcome::OpenCompose,
        MenuEntry::Bulk => Outcome::OpenBulk,
        MenuEntry::Tools => Outcome::OpenClean,
        MenuEntry::Jump(kind) => Outcome::Jump(*kind),
        MenuEntry::Copy(field) => {
            menu::copy_value(snapshot, target.kind, &target.id, *field).map_or(Outcome::Close, Outcome::Copy)
        }
        MenuEntry::FilterBy(field, text) => Outcome::FilterBy(*field, text.clone()),
        MenuEntry::Alias => Outcome::EditAlias(target.kind, target.id.clone()),
        MenuEntry::Custom(command) => Outcome::Keep(choose_custom(snapshot, target, command)),
        MenuEntry::Global(action, _) => Outcome::RunKey(*action),
    }
}

pub fn menu_step(snapshot: &Snapshot, modal: Modal, input: MenuInput) -> Outcome {
    let Modal::Menu { target, entries, cursor } = modal else { return Outcome::Close };
    match navigate(cursor, entries.len(), input) {
        Nav::Cursor(cursor) => Outcome::Keep(Modal::Menu { target, entries, cursor }),
        Nav::Chosen(i) => choose_menu_entry(snapshot, &target, &entries, i),
        Nav::Close => Outcome::Close,
    }
}

impl Modal {
    /// A question with yes and no buttons.
    pub fn is_confirm(&self) -> bool {
        matches!(
            self,
            Modal::Confirm { .. }
                | Modal::PruneConfirm { .. }
                | Modal::ToolConfirm { .. }
                | Modal::BulkConfirm { .. }
                | Modal::ComposeConfirm { .. }
                | Modal::CustomConfirm { .. }
        )
    }

    /// A message (or the output panel): any key or click closes it.
    pub fn is_message(&self) -> bool {
        matches!(self, Modal::PruneEmpty { .. } | Modal::BulkNote(_) | Modal::ComposeNote(_) | Modal::ComposeOutput(_))
    }

    /// Whether this is a confirmation of something destructive: its default button is «No», so a stray Enter is safe.
    pub fn destructive(&self) -> bool {
        match self {
            Modal::Confirm { action, .. } | Modal::BulkConfirm { action, .. } => action.destructive(),
            Modal::ComposeConfirm { action, .. } => action.destructive(),
            Modal::PruneConfirm { .. } | Modal::ToolConfirm { .. } => true,
            _ => false,
        }
    }
}

/// A movement or a choice in whatever menu is open: the one entry point for the keyboard and the mouse. `host` is the
/// daemon the tools act on, for their confirmation. A confirmation or a message is closed (see `confirm_step`).
pub fn step(snapshot: &Snapshot, host: Option<&str>, modal: Modal, input: MenuInput) -> Outcome {
    match modal {
        Modal::Menu { .. } => menu_step(snapshot, modal, input),
        Modal::WebMenu { .. } => web_menu_step(modal, input),
        Modal::SettingsMenu { .. } => settings_menu_step(modal, input),
        Modal::SettingsInvalid { .. } => settings_invalid_step(modal, input),
        Modal::LanguageMenu { .. } => language_menu_step(modal, input),
        Modal::ThemeMenu { .. } => theme_menu_step(modal, input),
        Modal::HostMenu { .. } => host_menu_step(modal, input),
        Modal::Main { .. } => main_menu_step(snapshot, modal, input),
        Modal::CleanMenu { .. } => clean_menu_step(snapshot, host, modal, input),
        Modal::BulkMenu { .. } => bulk_menu_step(modal, input),
        Modal::BulkActions { .. } => bulk_actions_step(snapshot, modal, input),
        Modal::ComposeMenu { .. } => compose_menu_step(snapshot, modal, input),
        Modal::ComposeFilePick { .. } => file_pick_step(modal, input),
        _ => Outcome::Close,
    }
}

/// In the confirmation only an explicit yes runs the action; anything else cancels.
pub fn confirm_step(modal: Modal, yes: bool) -> Outcome {
    match modal {
        Modal::Confirm { target, action, .. } if yes => Outcome::Run(Confirmed { target, action, _private: () }),
        // The reinforced tool needs a second yes: the first one only arms it.
        Modal::ToolConfirm { tool, host, bytes, armed: false } if yes && tool.reinforced() => {
            Outcome::Keep(Modal::ToolConfirm { tool, host, bytes, armed: true })
        }
        Modal::ToolConfirm { tool, .. } if yes => Outcome::RunTool(ToolConfirmed::new(tool)),
        Modal::PruneConfirm { kind, targets, .. } if yes => {
            Outcome::RunPrune(PruneConfirmed { kind, targets, _private: () })
        }
        // An empty list is never run, whatever the caller built.
        Modal::BulkConfirm { action, targets, .. } if yes && !targets.is_empty() => {
            Outcome::RunBulk(BulkConfirmed { action, targets, _private: () })
        }
        // An empty command is never run, whatever the caller built.
        Modal::ComposeConfirm { action, project, command, env, volumes, armed: false }
            if yes && !command.is_empty() && action.reinforced() =>
        {
            Outcome::Keep(Modal::ComposeConfirm { action, project, command, env, volumes, armed: true })
        }
        Modal::ComposeConfirm { action, project, command, env, .. } if yes && !command.is_empty() => {
            Outcome::RunCompose(ComposeConfirmed { action, project, command, env, _private: () })
        }
        // An empty command is never run, whatever the caller built.
        Modal::CustomConfirm { name, command, attach } if yes && !command.is_empty() => {
            Outcome::RunCustom(CustomConfirmed { name, command, attach, _private: () })
        }
        _ => Outcome::Close,
    }
}

#[cfg(test)]
mod tests;
