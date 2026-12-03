//! What the keys do: the remappable actions, the fixed keys, and the keys of a popup or of a line being typed.

use super::{
    Action, AliasEdit, App, Filter, HelpState, KeyCode, KeyModifiers, Kind, MenuInput, Modal, Outcome, actions,
};

/// Columns an arrow key moves the text of the panel across.
const ACROSS_STEP: isize = 4;
/// Rows or lines Ctrl + a movement key moves at once.
const FAST_STEP: isize = 10;

/// The distance of a movement key: `FAST_STEP` times its direction with Ctrl, `None` for any other key.
fn fast_step(code: KeyCode, modifiers: KeyModifiers) -> Option<isize> {
    if !modifiers.contains(KeyModifiers::CONTROL) {
        return None;
    }
    match code {
        KeyCode::Down | KeyCode::Char('j') => Some(FAST_STEP),
        KeyCode::Up | KeyCode::Char('k') => Some(-FAST_STEP),
        _ => None,
    }
}

/// What a key does in a menu.
fn menu_input(code: KeyCode) -> MenuInput {
    match code {
        KeyCode::Down | KeyCode::Char('j') => MenuInput::Down,
        KeyCode::Up | KeyCode::Char('k') => MenuInput::Up,
        KeyCode::Enter => MenuInput::Choose,
        KeyCode::Esc => MenuInput::Cancel,
        _ => MenuInput::Ignore,
    }
}

/// What a key does to a line of text being typed: the filter, a label or a search.
enum LineKey {
    /// Ctrl-C still quits.
    Quit,
    /// Enter keeps the text.
    Done,
    /// Esc drops it.
    Cancel,
    Tab,
    Pop,
    Push(char),
    Ignore,
}

fn line_key(code: KeyCode, modifiers: KeyModifiers) -> LineKey {
    // A character typed with AltGr (Ctrl+Alt on Windows terminals) is text, not a control key.
    let control = modifiers.contains(KeyModifiers::CONTROL) && !crate::keys::is_altgr(code, modifiers);
    match code {
        KeyCode::Char('c') if control => LineKey::Quit,
        KeyCode::Enter => LineKey::Done,
        KeyCode::Esc => LineKey::Cancel,
        KeyCode::Tab => LineKey::Tab,
        KeyCode::Backspace => LineKey::Pop,
        KeyCode::Char(c) if !control => LineKey::Push(c),
        _ => LineKey::Ignore,
    }
}

impl App {
    pub fn on_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        self.action_error = None;
        self.expire_notice();
        self.clicks.reset();
        if self.help.is_some() {
            return self.on_help_key(code, modifiers);
        }
        if self.columns_menu.is_some() {
            return self.on_columns_key(code, modifiers);
        }
        if let Some(modal) = self.modal.clone() {
            return self.on_modal_key(modal, code, modifiers);
        }
        if self.editing_alias.is_some() {
            return self.on_alias_key(code, modifiers);
        }
        if self.editing_filter {
            return self.on_filter_key(code, modifiers);
        }
        if self.search.as_ref().is_some_and(|s| s.editing) {
            return self.on_search_key(code, modifiers);
        }
        let pressed = self.config.keys.pressed(code, modifiers);
        // Detail actions first, then tables, then global: the order the guards below need when a key is shared
        // (`/` searches when the logs have the focus and filters otherwise).
        if pressed.iter().rev().any(|action| self.run_action(*action)) {
            return;
        }
        if let Some(step) = fast_step(code, modifiers) {
            return self.move_selection(step);
        }
        match code {
            KeyCode::Char('?') => self.help = Some(HelpState::default()),
            // The alias of the size-up key.
            KeyCode::Char('+') => self.resize_detail(1),
            KeyCode::Esc if self.search.is_some() => self.search = None,
            // Alt + a digit sorts by that column (the plain digits are the tabs); Alt+0 removes the order.
            KeyCode::Char(c @ '0'..='9') if modifiers.contains(KeyModifiers::ALT) => {
                let column = (c != '0').then(|| usize::from(c as u8 - b'1'));
                // With the focus on a table of the panel the keys sort that table.
                if !(self.focus && self.press_detail_column(column)) {
                    self.press_column(column);
                }
            }
            KeyCode::Esc if !self.focus && self.filter().is_active() => {
                self.change_filter(|f| *f = Filter::default());
            }
            KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => self.quit = true,
            KeyCode::Down | KeyCode::Char('j') => self.move_selection(1),
            KeyCode::Up | KeyCode::Char('k') => self.move_selection(-1),
            KeyCode::Home | KeyCode::Char('g') if self.focus && self.move_row(isize::MIN / 2) => {}
            KeyCode::End | KeyCode::Char('G') if self.focus && self.move_row(isize::MAX / 2) => {}
            KeyCode::PageUp if self.focus && self.move_row(-self.page()) => {}
            KeyCode::PageDown if self.focus && self.move_row(self.page()) => {}
            KeyCode::Home | KeyCode::Char('g') if self.focus => self.detail.scroll.top(),
            KeyCode::End | KeyCode::Char('G') if self.focus => {
                let (total, height) = (self.detail_total(), self.detail_height);
                self.detail.scroll.bottom(total, height);
                self.keep_paused_while_searching();
            }
            KeyCode::Home | KeyCode::Char('g') => self.view_mut().table.select_first(),
            KeyCode::End | KeyCode::Char('G') => self.view_mut().table.select_last(),
            // With the focus on the panel the side arrows move its text across (the tabs have Tab).
            KeyCode::Left if self.focus => self.scroll_across(-ACROSS_STEP),
            KeyCode::Right if self.focus => self.scroll_across(ACROSS_STEP),
            KeyCode::PageUp => self.scroll_detail(-self.page()),
            KeyCode::PageDown => self.scroll_detail(self.page()),
            KeyCode::Esc if self.focus => self.focus = false,
            // 6.. pick the subviews of the bottom panel (6-9, then 0 for the fifth), the way 1-5 pick the tabs.
            KeyCode::Char(c @ '6'..='9') => self.select_subview(usize::from(c as u8 - b'6')),
            KeyCode::Char('0') => self.select_subview(4),
            KeyCode::Char('1') => self.switch_tab(Kind::Images),
            KeyCode::Char('2') => self.switch_tab(Kind::Services),
            KeyCode::Char('3') => self.switch_tab(Kind::Containers),
            KeyCode::Char('4') => self.switch_tab(Kind::Volumes),
            KeyCode::Char('5') => self.switch_tab(Kind::Networks),
            // Tab and Shift+Tab move the focus between the table and the panel, like `f`.
            KeyCode::Tab | KeyCode::BackTab => self.focus = !self.focus,
            KeyCode::Enter => self.enter(),
            KeyCode::Backspace | KeyCode::Esc => self.back(),
            _ => {}
        }
    }

    /// Runs a remappable action if it applies now; `false` lets the key fall through to the fixed ones.
    pub(super) fn run_action(&mut self, action: Action) -> bool {
        let logs = self.focus && self.logs_shown();
        match action {
            Action::Help => self.help = Some(HelpState::default()),
            // With the focus on the logs these search in them; otherwise the same keys filter and jump.
            Action::Search if logs => self.start_search(),
            Action::SaveLogs if self.logs_visible() => self.save_logs(),
            Action::Stderr if self.logs_visible() => self.toggle_stderr(),
            Action::SearchCase if self.search.is_some() => self.toggle_search_case(),
            Action::NextMatch if self.focus && self.search.is_some() => self.step_search(true),
            Action::PrevMatch if self.focus && self.search.is_some() => self.step_search(false),
            Action::Filter => self.editing_filter = true,
            Action::Columns => self.open_columns_menu(),
            Action::Alias => {
                if let Some(id) = self.selected_id() {
                    let kind = self.view().kind;
                    self.start_alias(kind, &id);
                }
            }
            Action::HideStopped if matches!(self.view().kind, Kind::Containers | Kind::Services) => {
                self.change_filter(|f| f.hide_stopped = !f.hide_stopped);
            }
            Action::Actions => self.open_menu(),
            Action::Menu => self.open_main_menu(),
            Action::PrevTab => self.step_tab(-1),
            Action::NextTab => self.step_tab(1),
            Action::Prune => self.modal = Some(actions::open_clean()),
            Action::Settings => self.modal = Some(actions::open_settings()),
            Action::Theme => self.open_theme_menu(),
            Action::Hosts => self.open_hosts_menu(),
            Action::Bulk => self.open_bulk(),
            Action::Compose => self.open_compose(false),
            Action::Rebuild => self.open_compose(true),
            Action::Shell => self.open_shell(),
            Action::Web => self.open_web(),
            Action::Attach => self.open_attach(),
            Action::Quit => self.quit = true,
            Action::View | Action::NextView => self.step_subview(1),
            Action::PrevView => self.step_subview(-1),
            Action::SizeDown => self.resize_detail(-1),
            Action::SizeUp => self.resize_detail(1),
            Action::HidePanel => self.toggle_detail(),
            Action::Focus => self.focus = !self.focus,
            Action::Timestamps => self.timestamps = !self.timestamps,
            Action::Redraw => {
                self.clear_screen = true;
                self.redraw = true;
            }
            Action::Mouse => self.set_mouse(!self.mouse_capture),
            // Only the drawing changes: the selection, the filter and the panel stay as they are.
            // Jump to a kind related to the selected element (pointless to the kind already shown).
            Action::JumpImages => self.jump(Kind::Images),
            Action::JumpServices => self.jump(Kind::Services),
            Action::JumpContainers => self.jump(Kind::Containers),
            Action::JumpNetworks => self.jump(Kind::Networks),
            Action::JumpVolumes => self.jump(Kind::Volumes),
            _ => return false,
        }
        true
    }

    /// While a popup is open it gets every key; only Ctrl-C still quits.
    pub(super) fn on_modal_key(&mut self, modal: Modal, code: KeyCode, modifiers: KeyModifiers) {
        if code == KeyCode::Char('c') && modifiers.contains(KeyModifiers::CONTROL) {
            self.quit = true;
            return;
        }
        let outcome = match modal {
            _ if modal.is_confirm() => match code {
                // Enter presses the focused button; a destructive confirmation starts on «No».
                KeyCode::Enter => {
                    actions::confirm_step(modal.clone(), self.confirm_focus.unwrap_or(!modal.destructive()))
                }
                KeyCode::Esc | KeyCode::Char('n' | 'N') => Outcome::Close,
                KeyCode::Left | KeyCode::Right | KeyCode::Tab | KeyCode::BackTab | KeyCode::Char('h' | 'l') => {
                    self.confirm_focus = Some(!self.confirm_focus.unwrap_or(!modal.destructive()));
                    Outcome::Keep(modal)
                }
                // Any other key does nothing: a stray key must not answer a question about something destructive.
                _ => Outcome::Keep(modal),
            },
            // A warning: only Enter (its button) or Esc closes it, so a stray key does not dismiss it unread.
            Modal::Alert(_) => match code {
                KeyCode::Enter | KeyCode::Esc => Outcome::Close,
                _ => Outcome::Keep(modal),
            },
            // A message only: any key closes it. Closing the output panel leaves the command running.
            _ if modal.is_message() => Outcome::Close,
            _ => actions::step(&self.snapshot, self.daemon_name(), modal, menu_input(code)),
        };
        self.apply(outcome);
    }

    /// While the help is open it gets every key: it scrolls and closes; only Ctrl-C still quits.
    pub(super) fn on_help_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        let closes = self.config.keys.pressed(code, modifiers).contains(&Action::Help);
        let Some(help) = self.help.as_mut() else { return };
        match code {
            KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => self.quit = true,
            KeyCode::Esc | KeyCode::Enter | KeyCode::Char('?') => self.help = None,
            _ if closes => self.help = None,
            KeyCode::Down | KeyCode::Char('j') => help.scroll_by(1),
            KeyCode::Up | KeyCode::Char('k') => help.scroll_by(-1),
            KeyCode::PageDown => help.scroll_by(help.page()),
            KeyCode::PageUp => help.scroll_by(-help.page()),
            KeyCode::Home | KeyCode::Char('g') => help.top(),
            KeyCode::End | KeyCode::Char('G') => help.bottom(),
            _ => {}
        }
    }

    /// The yes/no options and whether each is on now, for the help window.
    pub fn option_states(&self) -> Vec<(Action, bool)> {
        let hide_stopped = self.hides_stopped();
        vec![
            (Action::Timestamps, self.timestamps),
            (Action::Mouse, self.mouse_capture),
            (Action::HideStopped, hide_stopped),
            (Action::HidePanel, !self.detail_visible),
            (Action::Focus, self.focus),
        ]
    }

    /// Keys while a label is typed: Enter keeps it (an empty one removes it), Esc leaves it as it was.
    pub(super) fn on_alias_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        let Some(edit) = self.editing_alias.as_mut() else { return };
        match line_key(code, modifiers) {
            LineKey::Quit => self.quit = true,
            LineKey::Done => {
                let AliasEdit { key, text } = self.editing_alias.take().unwrap_or_else(|| unreachable!());
                let text = text.trim().to_owned();
                if text.is_empty() {
                    self.aliases.remove(&key);
                } else {
                    self.aliases.insert(key, text);
                }
            }
            LineKey::Cancel => self.editing_alias = None,
            LineKey::Pop => {
                edit.text.pop();
            }
            LineKey::Push(c) => edit.text.push(c),
            LineKey::Tab | LineKey::Ignore => {}
        }
    }

    /// Keys while the filter is being typed: everything goes to the text except Enter, Esc and Ctrl-C.
    pub(super) fn on_filter_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        match line_key(code, modifiers) {
            LineKey::Quit => self.quit = true,
            LineKey::Done => self.editing_filter = false,
            LineKey::Tab => self.next_filter_field(),
            LineKey::Cancel => {
                self.editing_filter = false;
                self.change_filter(|f| f.text.clear());
            }
            LineKey::Pop => self.change_filter(|f| {
                f.text.pop();
            }),
            LineKey::Push(c) => self.change_filter(|f| f.text.push(c)),
            LineKey::Ignore => {}
        }
    }

    /// Keys while the search is being typed, like the filter ones: Enter fixes it, Esc removes it.
    pub(super) fn on_search_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        if self.config.keys.pressed(code, modifiers).contains(&Action::SearchCase) {
            return self.toggle_search_case();
        }
        let Some(search) = &mut self.search else { return };
        match line_key(code, modifiers) {
            LineKey::Quit => self.quit = true,
            LineKey::Done => search.editing = false,
            LineKey::Cancel => self.search = None,
            LineKey::Pop => {
                search.query.pop();
                self.query_changed();
            }
            LineKey::Push(c) => {
                search.query.push(c);
                self.query_changed();
            }
            LineKey::Tab | LineKey::Ignore => {}
        }
    }
}
