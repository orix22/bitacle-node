//! The table of keys and mouse actions. The help window and the footer are both generated from it, so they
//! cannot drift from each other; a test checks that every key `app.rs` handles is listed here.

use crate::i18n::{t, t_args};
use crate::keys::{Action, Keys};

/// The group of a binding in the help window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Context {
    Global,
    Tables,
    Detail,
    Menus,
    Mouse,
    Status,
}

impl Context {
    pub const ALL: [Context; 6] =
        [Context::Global, Context::Tables, Context::Detail, Context::Menus, Context::Mouse, Context::Status];

    pub fn title_key(self) -> &'static str {
        match self {
            Context::Global => "help-context-global",
            Context::Tables => "help-context-tables",
            Context::Detail => "help-context-detail",
            Context::Menus => "help-context-menus",
            Context::Mouse => "help-context-mouse",
            Context::Status => "help-context-status",
        }
    }
}

/// One key (or mouse action) and what it does.
#[derive(Debug)]
pub struct Binding {
    pub context: Context,
    /// The keys as shown, one token each (`"j"`, `"Enter"`, `"Alt+1-9"`). Empty for mouse actions.
    pub keys: &'static [&'static str],
    /// The remappable actions behind the first tokens of `keys`: those tokens show the effective key instead.
    pub actions: &'static [Action],
    /// Key of the description in the translations.
    pub description_key: &'static str,
    /// Whether it is also in the one-line footer.
    pub footer: bool,
}

const fn b(context: Context, keys: &'static [&'static str], description_key: &'static str, footer: bool) -> Binding {
    Binding { context, keys, actions: &[], description_key, footer }
}

/// Like `b`, for a binding whose first keys are remappable.
const fn ba(
    context: Context,
    keys: &'static [&'static str],
    actions: &'static [Action],
    description_key: &'static str,
    footer: bool,
) -> Binding {
    Binding { context, keys, actions, description_key, footer }
}

pub fn keymap() -> &'static [Binding] {
    use Context::{Detail, Global, Menus, Mouse, Status, Tables};
    static MAP: &[Binding] = &[
        ba(Global, &["h", "?"], &[Action::Help], "key-help", true),
        ba(Global, &["m"], &[Action::Menu], "key-menu", true),
        ba(Global, &["q"], &[Action::Quit], "key-quit", true),
        b(Global, &["Ctrl+C"], "key-quit-ctrl", false),
        b(Global, &["1-5"], "key-tabs", false),
        ba(Global, &["[", "]"], &[Action::PrevTab, Action::NextTab], "key-tab-step", false),
        b(Global, &["Backspace", "Esc"], "key-back", false),
        ba(Global, &["x"], &[Action::Actions], "key-actions", true),
        ba(Global, &["b"], &[Action::Bulk], "key-bulk", false),
        ba(Global, &["u"], &[Action::Compose], "key-compose", false),
        ba(Global, &["R"], &[Action::Rebuild], "key-rebuild", false),
        ba(Global, &["D"], &[Action::Prune], "key-prune", false),
        ba(Global, &["E"], &[Action::Shell], "key-shell", false),
        ba(Global, &["w"], &[Action::Web], "key-web", false),
        ba(Global, &["a"], &[Action::Attach], "key-attach", false),
        ba(Global, &["t"], &[Action::Timestamps], "key-timestamps", false),
        ba(Global, &["M"], &[Action::Mouse], "key-mouse", false),
        ba(Global, &["Ctrl+l"], &[Action::Redraw], "key-redraw", false),
        ba(Global, &["o"], &[Action::Settings], "key-settings", false),
        ba(Global, &["Y"], &[Action::Theme], "key-theme", false),
        ba(Global, &["O"], &[Action::Hosts], "key-hosts", false),
        b(Global, &[], "key-settings-where", false),
        b(Tables, &["Up", "Down", "j", "k"], "key-move", false),
        b(Tables, &["Ctrl+Up", "Ctrl+Down"], "key-move-fast", false),
        b(Tables, &["Home", "End", "g", "G"], "key-first-last", false),
        b(Tables, &["Enter"], "key-follow", true),
        ba(Tables, &["i"], &[Action::JumpImages], "key-jump-images", false),
        ba(Tables, &["s"], &[Action::JumpServices], "key-jump-services", false),
        ba(Tables, &["c"], &[Action::JumpContainers], "key-jump-containers", false),
        ba(Tables, &["v"], &[Action::JumpVolumes], "key-jump-volumes", false),
        ba(Tables, &["n"], &[Action::JumpNetworks], "key-jump-networks", false),
        b(Tables, &["Alt+1-9"], "key-sort", false),
        b(Tables, &["Alt+0"], "key-unsort", false),
        ba(Tables, &["/"], &[Action::Filter], "key-filter", true),
        b(Tables, &["Tab"], "key-filter-field", false),
        ba(Tables, &["e"], &[Action::HideStopped], "key-hide-stopped", true),
        ba(Tables, &["L"], &[Action::Alias], "key-alias", false),
        ba(Tables, &["H"], &[Action::Columns], "key-columns", false),
        b(Tables, &["Esc"], "key-clear-filter", false),
        ba(Detail, &["d"], &[Action::View], "key-view", false),
        ba(Detail, &[",", "."], &[Action::PrevView, Action::NextView], "key-subview", true),
        b(Detail, &["6-9"], "key-subview-direct", false),
        ba(Detail, &["f", "Tab"], &[Action::Focus], "key-focus", true),
        b(Detail, &["Esc"], "key-leave-focus", false),
        ba(Detail, &["-", "=", "+"], &[Action::SizeDown, Action::SizeUp], "key-size", false),
        ba(Detail, &["\\"], &[Action::HidePanel], "key-hide-panel", false),
        b(Detail, &["PgUp", "PgDn"], "key-scroll", false),
        b(Detail, &["Home", "End", "g", "G"], "key-top-bottom", false),
        ba(Detail, &["/"], &[Action::Search], "key-search", true),
        ba(Detail, &["n", "N"], &[Action::NextMatch, Action::PrevMatch], "key-next-match", true),
        ba(Detail, &["S"], &[Action::SaveLogs], "key-save-logs", true),
        ba(Detail, &["T"], &[Action::Stderr], "key-stderr", false),
        ba(Detail, &["Alt+c"], &[Action::SearchCase], "key-search-case", false),
        b(Detail, &["Left", "Right"], "key-scroll-horizontal", false),
        b(Detail, &[], "key-save-logs-note", false),
        b(Detail, &[], "key-stats-note", false),
        b(Menus, &["Up", "Down", "j", "k"], "key-menu-move", false),
        b(Menus, &[], "key-bulk-example", false),
        b(Menus, &["Enter"], "key-menu-choose", false),
        b(Menus, &["Enter"], "key-menu-confirm", false),
        b(Menus, &["Esc"], "key-menu-cancel", false),
        b(Status, &[">"], "status-help-running", false),
        b(Status, &["!"], "status-help-unhealthy", false),
        b(Status, &["?"], "status-help-starting", false),
        b(Status, &["="], "status-help-paused", false),
        b(Status, &["~"], "status-help-restarting", false),
        b(Status, &["o"], "status-help-created", false),
        b(Status, &["x"], "status-help-exited", false),
        b(Status, &["X"], "status-help-dead", false),
        b(Mouse, &[], "mouse-tab", false),
        b(Mouse, &[], "mouse-row", false),
        b(Mouse, &[], "mouse-double", false),
        b(Mouse, &[], "mouse-wheel", false),
        b(Mouse, &[], "mouse-header", false),
        b(Mouse, &[], "mouse-path", false),
        b(Mouse, &[], "mouse-subview", false),
        b(Mouse, &[], "mouse-border", false),
        b(Mouse, &[], "mouse-filter", false),
        b(Mouse, &[], "mouse-search", false),
        b(Mouse, &[], "mouse-right", false),
        b(Mouse, &[], "mouse-menu", false),
        b(Mouse, &[], "mouse-help", false),
        b(Mouse, &[], "mouse-toggle", false),
    ];
    MAP
}

/// The keys of a binding as shown.
pub fn keys_text(binding: &Binding, keys: &Keys) -> String {
    let shown: Vec<String> = binding
        .keys
        .iter()
        .enumerate()
        .map(|(i, token)| binding.actions.get(i).map_or_else(|| (*token).to_owned(), |a| keys.text(*a)))
        .collect();
    shown.join("/")
}

/// What decides which entries of the footer apply now: the footer shows the help and the menu, and then only the
/// keys that do something in the current context (everything else is in the menu, `m`).
#[derive(Clone, Debug, Default)]
pub struct FooterContext {
    /// An element is selected in the table.
    pub selection: bool,
    /// The keys go to the detail panel.
    pub focus: bool,
    /// The detail panel is shown.
    pub panel: bool,
    /// The panel shows logs.
    pub logs: bool,
    /// A log search is on.
    pub search: bool,
    /// The tab has stopped elements to hide (containers, services).
    pub stoppable: bool,
    /// The names of the previous and next subviews (`, . subview: Inspect > Logs`).
    pub subviews: Option<(String, String)>,
}

impl FooterContext {
    /// Whether a footer binding does something now.
    fn applies(&self, b: &Binding) -> bool {
        let has = |a: Action| b.actions.contains(&a);
        match b.context {
            Context::Tables if self.focus => return false,
            Context::Detail if !self.panel => return false,
            _ => {}
        }
        if b.description_key == "key-follow" || has(Action::Actions) {
            return self.selection;
        }
        if has(Action::HideStopped) {
            return self.stoppable;
        }
        if has(Action::SaveLogs) {
            return self.logs;
        }
        if has(Action::Search) {
            return self.focus && self.logs;
        }
        if has(Action::NextMatch) {
            // Without the focus on the panel `n` jumps to the networks.
            return self.focus && self.search;
        }
        true
    }
}

pub const FOOTER_SEPARATOR: &str = " | ";

/// The one-line footer, derived from the table, with only the entries that fit whole in `width` columns, in the
/// order of the table (the most useful first): a key is never shown cut in half, and the help key is always first.
#[cfg(test)]
pub fn footer_text_fit(keys: &Keys, ctx: &FooterContext, width: usize) -> String {
    footer_fit(keys, ctx, width).into_iter().map(|(_, text)| text).collect::<Vec<_>>().join(FOOTER_SEPARATOR)
}

/// The entries of `footer_text_fit`, each with the action a click on it runs (`None`: not clickable).
pub fn footer_fit(keys: &Keys, ctx: &FooterContext, width: usize) -> Vec<(Option<Action>, String)> {
    let mut shown = Vec::new();
    let mut used = 0;
    for (action, entry) in footer_entries(keys, ctx) {
        let needed = if shown.is_empty() { 0 } else { FOOTER_SEPARATOR.len() } + entry.chars().count();
        if used + needed > width && !shown.is_empty() {
            break;
        }
        used += needed;
        shown.push((action, entry));
    }
    shown
}

/// The whole footer, without a limit of width.
#[cfg(test)]
pub fn footer_text(keys: &Keys, ctx: &FooterContext) -> String {
    footer_entries(keys, ctx).into_iter().map(|(_, text)| text).collect::<Vec<_>>().join(FOOTER_SEPARATOR)
}

fn footer_entries(keys: &Keys, ctx: &FooterContext) -> Vec<(Option<Action>, String)> {
    keymap()
        .iter()
        .filter(|b| b.footer && ctx.applies(b))
        .map(|b| {
            // A click does what the key does; on a pair (previous / next) it goes forward.
            let action = b.actions.last().filter(|a| **a == Action::NextView).or(b.actions.first()).copied();
            let text = match (&ctx.subviews, b.actions.contains(&Action::NextView)) {
                (Some((prev, next)), true) => format!(
                    "{} {}",
                    keys_text(b, keys),
                    t_args("key-subview-to", &[("prev", prev.as_str().into()), ("next", next.as_str().into())])
                ),
                _ => format!("{} {}", keys_text(b, keys), t(b.description_key)),
            };
            (action, text)
        })
        .collect()
}

/// The text of a binding; a yes/no option in `states` says its current state.
fn describe(binding: &Binding, keys: &Keys, states: &[(Action, bool)]) -> String {
    let description = t_args(binding.description_key, &[("key", mentioned_key(binding.description_key, keys).into())]);
    match binding.actions.first().and_then(|a| states.iter().find(|(s, _)| s == a)) {
        Some((_, on)) => format!("{description} [{}]", t(if *on { "help-state-on" } else { "help-state-off" })),
        None => description,
    }
}

/// The key a text names (`{ $key }`), as the user has it: the texts that explain another key must follow remapping.
pub fn mentioned_key(description_key: &str, keys: &Keys) -> String {
    let action = match description_key {
        "mouse-toggle" | "mouse-off" => Action::Mouse,
        "key-settings-where" => Action::Settings,
        "key-bulk-example" => Action::Bulk,
        _ => return String::new(),
    };
    keys.text(action)
}

/// An entry of the general menu for a key of the program: its key and its text, as in the help.
pub fn menu_label(action: Action, keys: &Keys, states: &[(Action, bool)]) -> String {
    let text =
        keymap().iter().find(|b| b.actions.contains(&action)).map_or_else(String::new, |b| describe(b, keys, states));
    format!("{}  {text}", keys.text(action))
}

/// A line of the help window.
#[derive(Debug, PartialEq)]
pub enum HelpLine {
    Heading(String),
    Entry { keys: String, description: String },
    Blank,
}

/// The whole content of the window: each context with its entries, separated by a blank line.
#[cfg(test)]
pub fn help_lines(keys: &Keys) -> Vec<HelpLine> {
    help_lines_with(keys, &[])
}

/// Like `help_lines`; the yes/no options in `states` (an action and whether it is on now) say their current state.
pub fn help_lines_with(keys: &Keys, states: &[(Action, bool)]) -> Vec<HelpLine> {
    let mut lines = Vec::new();
    for context in Context::ALL {
        if !lines.is_empty() {
            lines.push(HelpLine::Blank);
        }
        lines.push(HelpLine::Heading(t(context.title_key())));
        for binding in keymap().iter().filter(|b| b.context == context) {
            lines
                .push(HelpLine::Entry { keys: keys_text(binding, keys), description: describe(binding, keys, states) });
        }
    }
    lines
}

/// State of the open help window. `total` and `height` are set when drawing, so scrolling can be limited.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HelpState {
    pub scroll: usize,
    pub total: usize,
    pub height: usize,
}

impl HelpState {
    /// Records the size of the content and the window and keeps the scroll inside it.
    pub fn fit(&mut self, total: usize, height: usize) {
        (self.total, self.height) = (total, height);
        self.scroll = self.scroll.min(self.max_scroll());
    }

    fn max_scroll(&self) -> usize {
        self.total.saturating_sub(self.height)
    }

    pub fn scroll_by(&mut self, delta: isize) {
        self.scroll = self.scroll.saturating_add_signed(delta).min(self.max_scroll());
    }

    pub fn page(&self) -> isize {
        self.height.saturating_sub(1).max(1) as isize
    }

    pub fn top(&mut self) {
        self.scroll = 0;
    }

    pub fn bottom(&mut self) {
        self.scroll = self.max_scroll();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether a shown key token stands for the character `c`: the token itself, or a range such as `1-5`.
    fn covers(token: &str, c: char) -> bool {
        // "Alt+1-9" -> "1-9"; a lone "+" is the key itself.
        let token = if token.len() > 1 { token.rsplit('+').next().unwrap_or(token) } else { token };
        let chars: Vec<char> = token.chars().collect();
        match chars.as_slice() {
            [only] => *only == c,
            [from, '-', to] => (*from..=*to).contains(&c),
            _ => false,
        }
    }

    /// A context in which every entry that does not depend on the focus applies.
    fn everywhere() -> FooterContext {
        FooterContext {
            selection: true,
            focus: false,
            panel: true,
            logs: true,
            search: true,
            stoppable: true,
            subviews: None,
        }
    }

    #[test]
    fn the_footer_has_only_the_help_the_menu_and_what_applies_now() {
        let keys = Keys::default();
        let footer = |ctx: &FooterContext| footer_text(&keys, ctx);
        // Nothing selected, no panel: only what always works.
        let nothing = footer(&FooterContext::default());
        assert!(nothing.starts_with(&format!("h/? {}", t("key-help"))), "{nothing}");
        assert!(nothing.contains(&format!("m {}", t("key-menu"))), "{nothing}");
        for key in ["key-actions", "key-follow", "key-hide-stopped", "key-save-logs", "key-focus", "key-subview"] {
            assert!(!nothing.contains(&t(key)), "{key} in {nothing}");
        }
        // The navigation, the panel size and the group keys are never in it: the menu and the help have them.
        let all = footer(&everywhere());
        for key in ["key-tabs", "key-back", "key-size", "key-hide-panel", "key-move", "key-bulk", "key-mouse"] {
            assert!(!all.contains(&t(key)), "{key} in {all}");
        }
        assert!(all.contains(&t("key-actions")) && all.contains(&t("key-follow")) && all.contains(&t("key-focus")));
        // With the focus on the panel the table keys go and the search appears (only on logs).
        let focused = footer(&FooterContext { focus: true, ..everywhere() });
        assert!(focused.contains(&t("key-search")) && !focused.contains(&t("key-filter")), "{focused}");
        assert!(focused.contains(&t("key-next-match")));
        assert!(!footer(&FooterContext { focus: true, logs: false, ..everywhere() }).contains(&t("key-search")));
        assert!(!footer(&FooterContext { search: false, ..everywhere() }).contains(&t("key-next-match")));
    }

    #[test]
    fn texts_that_name_another_key_follow_the_remapping() {
        let keys = Keys::with_overrides([("mouse", "f2"), ("settings", "f3")]).unwrap();
        let descriptions: Vec<String> = help_lines(&keys)
            .into_iter()
            .filter_map(|l| match l {
                HelpLine::Entry { description, .. } => Some(description),
                _ => None,
            })
            .collect();
        assert!(descriptions.iter().any(|d| d.starts_with("F2 ")), "{descriptions:?}");
        assert!(descriptions.iter().any(|d| d.contains("(F3)")), "{descriptions:?}");
    }

    #[test]
    fn every_context_has_bindings() {
        for context in Context::ALL {
            assert!(keymap().iter().any(|b| b.context == context), "{context:?} is empty");
        }
    }

    #[test]
    fn every_description_exists_in_the_translations() {
        for binding in keymap() {
            assert_ne!(t(binding.description_key), binding.description_key, "missing {}", binding.description_key);
        }
        for context in Context::ALL {
            assert_ne!(t(context.title_key()), context.title_key());
        }
        for key in ["help-title", "help-close", "help-state-on", "help-state-off"] {
            assert_ne!(t(key), key);
        }
    }

    #[test]
    fn every_character_key_app_handles_is_in_the_table() {
        // Every file of `app` that reads keys (not the tests).
        let sources = [include_str!("app.rs"), include_str!("app/input.rs"), include_str!("app/pointer.rs")];
        let source: String = sources.iter().map(|s| s.split("#[cfg(test)]").next().unwrap()).collect();
        let all_tokens: Vec<&str> = keymap().iter().flat_map(|b| b.keys.iter().copied()).collect();
        let mut found = 0;
        for part in source.split("KeyCode::Char('").skip(1) {
            let mut chars = part.chars();
            let c = chars.next().unwrap();
            if chars.next() != Some('\'') {
                continue;
            }
            found += 1;
            assert!(all_tokens.iter().any(|t| covers(t, c)), "key {c:?} is handled in app.rs but not in the keymap");
        }
        // The scan itself must be finding the keys, or the test would prove nothing.
        assert!(found > 10, "only {found} keys found");
    }

    #[test]
    fn every_action_is_in_the_table_with_its_default_key() {
        let keys = Keys::default();
        for action in Action::ALL {
            let (binding, index) = keymap()
                .iter()
                .find_map(|b| b.actions.iter().position(|a| a == action).map(|i| (b, i)))
                .unwrap_or_else(|| panic!("{} is not in the keymap", action.name()));
            assert_eq!(binding.keys[index], keys.text(*action), "{}", action.name());
        }
    }

    #[test]
    fn every_jump_key_has_its_own_help_entry_and_follows_remapping() {
        let keys = Keys::with_overrides([("jump_images", "z")]).unwrap();
        let entries: Vec<(String, String)> = help_lines(&keys)
            .into_iter()
            .filter_map(|l| match l {
                HelpLine::Entry { keys, description } if description.starts_with("related") => {
                    Some((keys, description))
                }
                _ => None,
            })
            .collect();
        assert_eq!(entries.len(), 5);
        assert_eq!(entries[0], ("z".to_owned(), t("key-jump-images")));
    }

    #[test]
    fn a_remapped_key_shows_in_the_help_and_the_footer() {
        let keys = Keys::with_overrides([("quit", "ctrl+x"), ("size_up", "f6")]).unwrap();
        let entry = |description: &str| {
            help_lines(&keys)
                .into_iter()
                .find_map(|l| match l {
                    HelpLine::Entry { keys, description: d } if d == description => Some(keys),
                    _ => None,
                })
                .unwrap()
        };
        assert_eq!(entry(&t("key-quit")), "Ctrl+x");
        // Only the remappable tokens change: the `+` alias stays.
        assert_eq!(entry(&t("key-size")), "-/F6/+");
        assert!(footer_text(&keys, &everywhere()).contains(&format!("Ctrl+x {}", t("key-quit"))));
        assert!(!footer_text(&keys, &everywhere()).contains(&format!("q {}", t("key-quit"))));
        // The defaults are the old text.
        assert!(footer_text(&Keys::default(), &everywhere()).contains(&format!("q {}", t("key-quit"))));
    }

    #[test]
    fn the_save_key_is_in_the_footer_only_with_logs() {
        let keys = Keys::default();
        let shown = format!("S {}", t("key-save-logs"));
        assert!(footer_text(&keys, &everywhere()).contains(&shown));
        assert!(!footer_text(&keys, &FooterContext { logs: false, ..everywhere() }).contains(&t("key-save-logs")));
        // The help window always explains it.
        let lines = help_lines(&keys);
        assert!(
            lines
                .iter()
                .any(|l| matches!(l, HelpLine::Entry { description, .. } if *description == t("key-save-logs-note")))
        );
    }

    #[test]
    fn the_footer_and_the_window_come_from_the_table() {
        let footer = footer_text(&Keys::default(), &everywhere());
        // Searching the logs and stepping through the matches need the focus on the panel, which hides the table
        // keys: they have their own test.
        let focus_only = |b: &Binding| b.actions.contains(&Action::Search) || b.actions.contains(&Action::NextMatch);
        for binding in keymap().iter().filter(|b| b.footer && !focus_only(b)) {
            assert!(footer.contains(&t(binding.description_key)), "{}", binding.description_key);
        }
        let lines = help_lines(&Keys::default());
        let entries = lines.iter().filter(|l| matches!(l, HelpLine::Entry { .. })).count();
        assert_eq!(entries, keymap().len());
        assert_eq!(lines.iter().filter(|l| matches!(l, HelpLine::Heading(_))).count(), Context::ALL.len());
    }

    #[test]
    fn yes_no_options_show_their_state() {
        let states = [(Action::Timestamps, true), (Action::HidePanel, false)];
        let lines = help_lines_with(&Keys::default(), &states);
        let find = |key: &'static str| {
            lines.iter().find_map(|l| match l {
                HelpLine::Entry { description, .. } if description.starts_with(&t(key)) => Some(description.clone()),
                _ => None,
            })
        };
        assert_eq!(find("key-timestamps").unwrap(), format!("{} [{}]", t("key-timestamps"), t("help-state-on")));
        assert_eq!(find("key-hide-panel").unwrap(), format!("{} [{}]", t("key-hide-panel"), t("help-state-off")));
        // An option without a known state is shown as it was.
        assert_eq!(find("key-mouse").unwrap(), t("key-mouse"));
    }

    #[test]
    fn scrolling_stays_within_the_content() {
        let mut state = HelpState::default();
        state.fit(30, 10);
        state.scroll_by(-5);
        assert_eq!(state.scroll, 0);
        state.scroll_by(7);
        assert_eq!(state.scroll, 7);
        state.scroll_by(100);
        assert_eq!(state.scroll, 20);
        state.top();
        assert_eq!(state.scroll, 0);
        state.bottom();
        assert_eq!(state.scroll, 20);
        // A taller window shrinks the limit.
        state.fit(30, 28);
        assert_eq!(state.scroll, 2);
        state.fit(5, 0);
        assert_eq!(state.scroll, 2);
        state.fit(5, 10);
        assert_eq!(state.scroll, 0);
    }
}
