//! Configurable keys (`[keys]` in the configuration file). Each remappable action has a stable name and a default
//! key; the file can override any of them with a string such as `"q"`, `"ctrl+x"` or `"f5"`.
//!
//! Everything here is pure: parsing, conflict detection and matching a pressed key against the table.
//! Keys that are not actions (arrows, `j`/`k`, `Enter`, `Esc`, the digits...) are fixed and reserved.

use anyhow::{Context, Result};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Where an action is available. Two actions conflict when they share a key and their scopes overlap: the same
/// scope, or either one global. Tables and Detail may share keys (`n`, `/`): the focus tells them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    Global,
    Tables,
    Detail,
}

impl Scope {
    fn overlaps(self, other: Scope) -> bool {
        self == other || self == Scope::Global || other == Scope::Global
    }

    fn name(self) -> &'static str {
        match self {
            Scope::Global => "global",
            Scope::Tables => "tables",
            Scope::Detail => "detail",
        }
    }
}

macro_rules! actions {
    ($($variant:ident => $name:literal, $default:literal, $scope:ident;)*) => {
        /// An action whose key can be changed.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum Action { $($variant),* }

        impl Action {
            pub const ALL: &'static [Action] = &[$(Action::$variant),*];

            /// The name used in the configuration file.
            pub fn name(self) -> &'static str {
                match self { $(Action::$variant => $name),* }
            }

            /// The key it has when the file says nothing.
            pub fn default_key(self) -> &'static str {
                match self { $(Action::$variant => $default),* }
            }

            pub fn scope(self) -> Scope {
                match self { $(Action::$variant => Scope::$scope),* }
            }
        }
    };
}

actions! {
    Help => "help", "h", Global;
    Quit => "quit", "q", Global;
    Actions => "actions", "x", Global;
    Bulk => "bulk", "b", Global;
    Compose => "compose_up", "u", Global;
    Rebuild => "rebuild", "R", Global;
    Prune => "prune", "D", Global;
    Shell => "shell", "E", Global;
    Web => "web", "w", Global;
    Attach => "attach", "a", Global;
    Timestamps => "timestamps", "t", Global;
    Mouse => "mouse", "M", Global;
    Menu => "menu", "m", Global;
    PrevTab => "prev_tab", "[", Global;
    NextTab => "next_tab", "]", Global;
    Redraw => "redraw", "ctrl+l", Global;
    Settings => "settings", "o", Global;
    Theme => "theme", "Y", Global;
    Hosts => "hosts", "O", Global;
    Filter => "filter", "/", Tables;
    HideStopped => "hide_stopped", "e", Tables;
    Alias => "alias", "L", Tables;
    Columns => "columns", "H", Tables;
    JumpImages => "jump_images", "i", Tables;
    JumpServices => "jump_services", "s", Tables;
    JumpContainers => "jump_containers", "c", Tables;
    JumpVolumes => "jump_volumes", "v", Tables;
    JumpNetworks => "jump_networks", "n", Tables;
    View => "view", "d", Detail;
    PrevView => "prev_view", ",", Detail;
    NextView => "next_view", ".", Detail;
    Focus => "focus", "f", Detail;
    SizeDown => "size_down", "-", Detail;
    SizeUp => "size_up", "=", Detail;
    HidePanel => "hide_panel", "\\", Detail;
    Search => "search", "/", Detail;
    NextMatch => "next_match", "n", Detail;
    PrevMatch => "prev_match", "N", Detail;
    SaveLogs => "save_logs", "S", Detail;
    Stderr => "stderr", "T", Detail;
    SearchCase => "search_case", "alt+c", Detail;
}

impl Action {
    pub fn from_name(name: &str) -> Option<Action> {
        Action::ALL.iter().copied().find(|a| a.name() == name)
    }
}

/// Drops what does not tell keys apart: `Shift` on a character (the case is already in the character) and any
/// modifier we do not handle.
fn normalize(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
    let mut modifiers = modifiers & (KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SHIFT);
    if matches!(code, KeyCode::Char(_)) {
        modifiers.remove(KeyModifiers::SHIFT);
    }
    KeyEvent::new(code, modifiers)
}

/// A character that comes with Ctrl and Alt together: what `AltGr` looks like on Windows terminals and in WSL.
pub fn is_altgr(code: KeyCode, modifiers: KeyModifiers) -> bool {
    matches!(code, KeyCode::Char(_)) && modifiers.contains(KeyModifiers::CONTROL | KeyModifiers::ALT)
}

/// Parses `"q"`, `"R"`, `"ctrl+x"`, `"alt+left"`, `"f5"`, `"enter"`, `"pgup"`... Modifiers are `ctrl`, `alt` and
/// `shift` (case-insensitive); a lone character keeps its case, so `"R"` and `"shift+r"` are the same key.
pub fn parse_key(text: &str) -> Result<KeyEvent> {
    let mut rest = text;
    let mut modifiers = KeyModifiers::NONE;
    loop {
        let lower = rest.to_ascii_lowercase();
        let (flag, len) = if lower.starts_with("ctrl+") {
            (KeyModifiers::CONTROL, 5)
        } else if lower.starts_with("alt+") {
            (KeyModifiers::ALT, 4)
        } else if lower.starts_with("shift+") {
            (KeyModifiers::SHIFT, 6)
        } else {
            break;
        };
        // The key itself may be "+", as in "ctrl++": stop when only that is left.
        if rest.len() == len {
            break;
        }
        modifiers |= flag;
        rest = &rest[len..];
    }
    let mut chars = rest.chars();
    let code = match (chars.next(), chars.next()) {
        (None, _) => anyhow::bail!("invalid key {text:?}: empty"),
        (Some(c), None) => {
            anyhow::ensure!(!c.is_control(), "invalid key {text:?}: control character");
            if modifiers.contains(KeyModifiers::SHIFT) {
                anyhow::ensure!(c.is_alphabetic(), "invalid key {text:?}: shift only combines with letters");
                modifiers.remove(KeyModifiers::SHIFT);
                KeyCode::Char(c.to_uppercase().next().unwrap_or(c))
            } else {
                KeyCode::Char(c)
            }
        }
        _ => named_key(&rest.to_ascii_lowercase())
            .with_context(|| format!("invalid key {text:?}: unknown name {rest:?}"))?,
    };
    // Shift+Tab is its own key code for the terminal.
    if code == KeyCode::Tab && modifiers.contains(KeyModifiers::SHIFT) {
        return Ok(KeyEvent::new(KeyCode::BackTab, modifiers));
    }
    Ok(normalize(code, modifiers))
}

fn named_key(name: &str) -> Option<KeyCode> {
    if let Some(n) = name.strip_prefix('f').and_then(|n| n.parse::<u8>().ok()) {
        return (1..=24).contains(&n).then_some(KeyCode::F(n));
    }
    Some(match name {
        "enter" | "return" => KeyCode::Enter,
        "esc" | "escape" => KeyCode::Esc,
        "tab" => KeyCode::Tab,
        "backtab" => KeyCode::BackTab,
        "backspace" => KeyCode::Backspace,
        "space" => KeyCode::Char(' '),
        "up" => KeyCode::Up,
        "down" => KeyCode::Down,
        "left" => KeyCode::Left,
        "right" => KeyCode::Right,
        "home" => KeyCode::Home,
        "end" => KeyCode::End,
        "pgup" | "pageup" => KeyCode::PageUp,
        "pgdn" | "pagedown" => KeyCode::PageDown,
        "delete" | "del" => KeyCode::Delete,
        "insert" | "ins" => KeyCode::Insert,
        _ => return None,
    })
}

/// A key as shown to the user (and as `parse_key` reads it back).
pub fn key_text(key: &KeyEvent) -> String {
    let mut out = String::new();
    if key.modifiers.contains(KeyModifiers::CONTROL) {
        out.push_str("Ctrl+");
    }
    if key.modifiers.contains(KeyModifiers::ALT) {
        out.push_str("Alt+");
    }
    if key.modifiers.contains(KeyModifiers::SHIFT) && key.code != KeyCode::BackTab {
        out.push_str("Shift+");
    }
    match key.code {
        KeyCode::Char(' ') => out.push_str("Space"),
        KeyCode::Char(c) => out.push(c),
        KeyCode::F(n) => out.push_str(&format!("F{n}")),
        KeyCode::Enter => out.push_str("Enter"),
        KeyCode::Esc => out.push_str("Esc"),
        KeyCode::Tab => out.push_str("Tab"),
        KeyCode::BackTab => out.push_str("Shift+Tab"),
        KeyCode::Backspace => out.push_str("Backspace"),
        KeyCode::Up => out.push_str("Up"),
        KeyCode::Down => out.push_str("Down"),
        KeyCode::Left => out.push_str("Left"),
        KeyCode::Right => out.push_str("Right"),
        KeyCode::Home => out.push_str("Home"),
        KeyCode::End => out.push_str("End"),
        KeyCode::PageUp => out.push_str("PgUp"),
        KeyCode::PageDown => out.push_str("PgDn"),
        KeyCode::Delete => out.push_str("Delete"),
        KeyCode::Insert => out.push_str("Insert"),
        other => out.push_str(&format!("{other:?}")),
    }
    out
}

/// Keys that act on their own and cannot be given to an action: `Ctrl+C` (always quits) and the keys the
/// navigation is built on.
fn reserved(key: &KeyEvent) -> Option<&'static str> {
    if key.code == KeyCode::Char('c') && key.modifiers == KeyModifiers::CONTROL {
        return Some("Ctrl+C always quits");
    }
    // Ctrl + a movement key scrolls fast.
    if key.modifiers == KeyModifiers::CONTROL
        && matches!(key.code, KeyCode::Up | KeyCode::Down | KeyCode::Char('j' | 'k'))
    {
        return Some("fixed key of the navigation");
    }
    let plain = key.modifiers.is_empty();
    let fixed = match key.code {
        KeyCode::Enter
        | KeyCode::Esc
        | KeyCode::Tab
        | KeyCode::BackTab
        | KeyCode::Backspace
        | KeyCode::Up
        | KeyCode::Down
        | KeyCode::Home
        | KeyCode::End
        | KeyCode::PageUp
        | KeyCode::PageDown => plain || key.code == KeyCode::BackTab,
        // Alt + a digit sorts the table.
        KeyCode::Char('0'..='9') if key.modifiers == KeyModifiers::ALT => true,
        // `?` and `+` are aliases of the help and size-up keys.
        KeyCode::Char('j' | 'k' | 'g' | 'G' | '?' | '+' | '1'..='9') => plain,
        _ => false,
    };
    fixed.then_some("fixed key of the navigation")
}

/// The effective key of every action.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keys {
    /// In the order of `Action::ALL`.
    keys: Vec<KeyEvent>,
}

impl Default for Keys {
    #[allow(clippy::expect_used, reason = "the default keys are constants, tested to parse")]
    fn default() -> Self {
        let keys = Action::ALL.iter().map(|a| parse_key(a.default_key()).expect("valid default key")).collect();
        Self { keys }
    }
}

impl Keys {
    /// The defaults with `overrides` (`(action name, key text)`) applied. Unknown names are ignored here (the
    /// configuration reports them); invalid keys, reserved keys and conflicts are errors that say which actions.
    #[cfg(test)]
    pub fn with_overrides<'a>(overrides: impl IntoIterator<Item = (&'a str, &'a str)>) -> Result<Self> {
        Self::default().overridden(overrides)
    }

    /// These keys with some actions rebound (the same checks as `with_overrides`): how a later source of
    /// configuration (the state file, the command line) changes what an earlier one set.
    pub fn overridden<'a>(&self, overrides: impl IntoIterator<Item = (&'a str, &'a str)>) -> Result<Self> {
        let mut keys = self.clone();
        for (name, text) in overrides {
            let Some(action) = Action::from_name(name) else { continue };
            let key = parse_key(text).with_context(|| format!("keys.{name}"))?;
            if let Some(why) = reserved(&key) {
                anyhow::bail!("keys.{name}: {text:?} cannot be used ({why})");
            }
            keys.keys[action as usize] = key;
        }
        keys.check_conflicts()?;
        Ok(keys)
    }

    fn check_conflicts(&self) -> Result<()> {
        for (i, a) in Action::ALL.iter().enumerate() {
            for b in &Action::ALL[i + 1..] {
                if self.key(*a) == self.key(*b) && a.scope().overlaps(b.scope()) {
                    anyhow::bail!(
                        "keys: `{}` ({}) and `{}` ({}) both use {}",
                        a.name(),
                        a.scope().name(),
                        b.name(),
                        b.scope().name(),
                        key_text(&self.key(*a))
                    );
                }
            }
        }
        Ok(())
    }

    pub fn key(&self, action: Action) -> KeyEvent {
        self.keys[action as usize]
    }

    /// The key of an action as shown.
    pub fn text(&self, action: Action) -> String {
        key_text(&self.key(action))
    }

    /// The actions bound to the key pressed (several when scopes share it, e.g. `s`).
    pub fn pressed(&self, code: KeyCode, modifiers: KeyModifiers) -> Vec<Action> {
        let matching =
            |event: KeyEvent| Action::ALL.iter().copied().filter(|a| self.key(*a) == event).collect::<Vec<_>>();
        let exact = matching(normalize(code, modifiers));
        // AltGr (which types `[`, `{`, `@`... on many keyboards) reaches the program as Ctrl+Alt on Windows terminals
        // and in WSL: when no action has that exact Ctrl+Alt key, the character is the one typed.
        if exact.is_empty() && is_altgr(code, modifiers) {
            matching(normalize(code, KeyModifiers::NONE))
        } else {
            exact
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode, modifiers: KeyModifiers) -> KeyEvent {
        KeyEvent::new(code, modifiers)
    }

    #[test]
    fn plain_characters_keep_their_case() {
        assert_eq!(parse_key("q").unwrap(), key(KeyCode::Char('q'), KeyModifiers::NONE));
        assert_eq!(parse_key("R").unwrap(), key(KeyCode::Char('R'), KeyModifiers::NONE));
        assert_eq!(parse_key("/").unwrap(), key(KeyCode::Char('/'), KeyModifiers::NONE));
        assert_eq!(parse_key("+").unwrap(), key(KeyCode::Char('+'), KeyModifiers::NONE));
    }

    #[test]
    fn modifiers_combine_and_are_case_insensitive() {
        assert_eq!(parse_key("ctrl+x").unwrap(), key(KeyCode::Char('x'), KeyModifiers::CONTROL));
        assert_eq!(
            parse_key("Ctrl+Alt+x").unwrap(),
            key(KeyCode::Char('x'), KeyModifiers::CONTROL | KeyModifiers::ALT)
        );
        assert_eq!(parse_key("ctrl++").unwrap(), key(KeyCode::Char('+'), KeyModifiers::CONTROL));
        // Shift on a letter is the uppercase letter.
        assert_eq!(parse_key("shift+r").unwrap(), parse_key("R").unwrap());
        assert_eq!(parse_key("shift+tab").unwrap().code, KeyCode::BackTab);
    }

    #[test]
    fn function_and_named_keys() {
        assert_eq!(parse_key("f5").unwrap(), key(KeyCode::F(5), KeyModifiers::NONE));
        assert_eq!(parse_key("F12").unwrap().code, KeyCode::F(12));
        assert_eq!(parse_key("alt+left").unwrap(), key(KeyCode::Left, KeyModifiers::ALT));
        assert_eq!(parse_key("PgUp").unwrap().code, KeyCode::PageUp);
        assert_eq!(parse_key("space").unwrap().code, KeyCode::Char(' '));
        assert_eq!(parse_key("enter").unwrap().code, KeyCode::Enter);
    }

    #[test]
    fn invalid_strings_are_errors() {
        for bad in ["", "ctrl+", "f0", "f25", "banana", "ctrl+shift+1", "shift+1", "ab", "\n"] {
            assert!(parse_key(bad).is_err(), "{bad:?} should not parse");
        }
    }

    #[test]
    fn shown_keys_parse_back() {
        for action in Action::ALL {
            let event = Keys::default().key(*action);
            assert_eq!(parse_key(&key_text(&event)).unwrap(), event, "{}", action.name());
        }
        for text in ["ctrl+x", "alt+f5", "pgdn", "space", "shift+tab"] {
            let event = parse_key(text).unwrap();
            assert_eq!(parse_key(&key_text(&event)).unwrap(), event, "{text}");
        }
    }

    #[test]
    fn the_defaults_are_the_current_keys_and_do_not_conflict() {
        let keys = Keys::default();
        keys.check_conflicts().unwrap();
        for (action, text) in [
            (Action::Quit, "q"),
            (Action::Help, "h"),
            (Action::Filter, "/"),
            (Action::Rebuild, "R"),
            (Action::PrevMatch, "N"),
            (Action::HidePanel, "\\"),
        ] {
            assert_eq!(keys.text(action), text);
        }
        // Names are unique, and every one is found again.
        for action in Action::ALL {
            assert_eq!(Action::from_name(action.name()), Some(*action));
        }
        // No default is reserved.
        for action in Action::ALL {
            assert_eq!(reserved(&keys.key(*action)), None, "{}", action.name());
        }
    }

    #[test]
    fn redraw_has_a_free_default_and_ctrl_movement_is_reserved() {
        let keys = Keys::default();
        assert_eq!(keys.text(Action::Redraw), "Ctrl+l");
        assert_eq!(keys.pressed(KeyCode::Char('l'), KeyModifiers::CONTROL), [Action::Redraw]);
        for text in ["ctrl+down", "ctrl+up", "ctrl+j", "ctrl+k"] {
            assert!(Keys::with_overrides([("redraw", text)]).is_err(), "{text}");
        }
        assert!(Keys::with_overrides([("redraw", "f5")]).is_ok());
    }

    #[test]
    fn a_conflict_names_both_actions() {
        let error = format!("{:#}", Keys::with_overrides([("quit", "x")]).unwrap_err());
        assert!(error.contains("`quit`") && error.contains("`actions`") && error.contains('x'), "{error}");
        // Same key in Tables and Detail is allowed (the focus decides), as by default.
        Keys::with_overrides([("jump_images", "z"), ("view", "z")]).unwrap();
        // A global action collides with every scope.
        assert!(Keys::with_overrides([("quit", "f")]).is_err());
        // Swapping two keys is fine once both are given.
        let keys = Keys::with_overrides([("quit", "x"), ("actions", "q")]).unwrap();
        assert_eq!((keys.text(Action::Quit), keys.text(Action::Actions)), ("x".into(), "q".into()));
    }

    #[test]
    fn ctrl_c_and_the_navigation_keys_cannot_be_reassigned() {
        for text in ["ctrl+c", "enter", "esc", "j", "3", "alt+2", "up", "tab"] {
            let error = format!("{:#}", Keys::with_overrides([("quit", text)]).unwrap_err());
            assert!(error.contains("cannot be used"), "{text}: {error}");
        }
        // But Ctrl+x and Alt+j are free.
        Keys::with_overrides([("quit", "ctrl+x")]).unwrap();
    }

    #[test]
    fn subview_keys_conflict_with_other_detail_and_global_keys() {
        assert!(Keys::with_overrides([("next_view", "f")]).is_err()); // detail: focus
        assert!(Keys::with_overrides([("prev_view", "q")]).is_err()); // global: quit
        assert!(Keys::with_overrides([("next_view", "z"), ("prev_view", "y")]).is_ok());
        let keys = Keys::default();
        assert_eq!(keys.pressed(KeyCode::Char('.'), KeyModifiers::NONE), [Action::NextView]);
        assert_eq!(keys.pressed(KeyCode::Char(','), KeyModifiers::NONE), [Action::PrevView]);
    }

    #[test]
    fn an_invalid_key_says_which_option() {
        let error = format!("{:#}", Keys::with_overrides([("help", "banana")]).unwrap_err());
        assert!(error.contains("keys.help") && error.contains("banana"), "{error}");
    }

    #[test]
    fn pressed_keys_are_matched_ignoring_shift_on_characters() {
        let keys = Keys::with_overrides([("quit", "f10"), ("help", "ctrl+x")]).unwrap();
        assert_eq!(keys.pressed(KeyCode::F(10), KeyModifiers::NONE), [Action::Quit]);
        assert_eq!(keys.pressed(KeyCode::Char('x'), KeyModifiers::CONTROL), [Action::Help]);
        // The old key no longer does it; a plain `x` is still the action menu.
        assert!(keys.pressed(KeyCode::Char('q'), KeyModifiers::NONE).is_empty());
        assert_eq!(keys.pressed(KeyCode::Char('x'), KeyModifiers::NONE), [Action::Actions]);
        // Terminals may report Shift with an uppercase letter.
        assert_eq!(keys.pressed(KeyCode::Char('D'), KeyModifiers::SHIFT), [Action::Prune]);
        // AltGr arrives as Ctrl+Alt: `{` typed with it is still `{`.
        assert_eq!(
            Keys::default().pressed(KeyCode::Char(','), KeyModifiers::CONTROL | KeyModifiers::ALT),
            [Action::PrevView]
        );
        // A real Ctrl+Alt binding wins over the AltGr reading of the same keys.
        let keys = Keys::with_overrides([("quit", "ctrl+alt+x")]).unwrap();
        assert_eq!(keys.pressed(KeyCode::Char('x'), KeyModifiers::CONTROL | KeyModifiers::ALT), [Action::Quit]);
        // Both scopes of a shared key are returned: only the tables have `s` here, so one action comes back.
        assert_eq!(keys.pressed(KeyCode::Char('s'), KeyModifiers::NONE), [Action::JumpServices]);
    }
}
