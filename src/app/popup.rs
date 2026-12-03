//! The popups (menus, confirmations, messages), what choosing in them leads to, and the reports of what ran.

use super::{
    App, ComposeEvent, ComposeOutput, ComposeStatus, Config, EditRequest, EditResult, Effect, Kind, Modal, Outcome,
    Result, SettingsEdit, SettingsResult, Unavailable, actions, compose, human_size, t, t_args, unknown_options,
};

use crate::keys::Action as KeyAction;

impl App {
    /// Applies what a key or a click did to the popup.
    pub(super) fn apply(&mut self, outcome: Outcome) {
        self.apply_outcome(outcome);
        self.preview_theme();
    }

    /// While the theme menu is open the interface wears the theme under the cursor; when it closes (accepted or
    /// not) it wears the one of the configuration again.
    fn preview_theme(&mut self) {
        let theme = match &self.modal {
            Some(Modal::ThemeMenu { shown, .. }) => {
                let mut settings = self.config.theme.clone();
                settings.preset = crate::theme::Preset::all()[*shown];
                settings.theme()
            }
            _ => self.config.theme.theme(),
        };
        if theme != crate::theme::get() {
            crate::theme::set(theme);
            self.redraw = true;
        }
    }

    fn apply_outcome(&mut self, outcome: Outcome) {
        if !matches!(outcome, Outcome::Keep(_)) {
            self.confirm_focus = None;
        }
        match outcome {
            Outcome::Keep(modal) => self.modal = Some(modal),
            Outcome::Close => self.modal = None,
            Outcome::Run(confirmed) => {
                self.modal = None;
                self.effects.push(Effect::Action(confirmed));
            }
            Outcome::RunPrune(confirmed) => {
                self.modal = None;
                self.effects.push(Effect::Prune(confirmed));
            }
            Outcome::RunTool(confirmed) => {
                self.modal = None;
                self.effects.push(Effect::Tool(confirmed));
            }
            Outcome::OpenLanguage => {
                // The cursor starts on the language in use (or the one saved, which applies after a restart).
                let codes = crate::i18n::supported_languages();
                let current = self.config.language.as_deref().map(|l| crate::i18n::select_language(Some(l), None));
                let cursor = codes.iter().position(|c| Some(*c) == current).unwrap_or(0);
                self.modal = Some(Modal::LanguageMenu { cursor });
            }
            Outcome::OpenTheme => self.open_theme_menu(),
            Outcome::RunKey(action) => {
                // The popup closes first: the key may open another one.
                self.modal = None;
                self.run_action(action);
            }
            Outcome::SwitchHost(choice) => {
                self.modal = None;
                self.effects.push(Effect::SwitchHost(choice));
            }
            Outcome::SetTheme(preset) => {
                // Applied at once; saved with the rest of the state (see `App::state`).
                self.config.theme.preset = preset;
                self.modal = None;
            }
            Outcome::SetLanguage(code) => {
                // Saved with the rest of the state (see `App::state`); the texts are built once, so it needs a restart.
                self.config.language = Some(code.to_owned());
                self.modal = None;
                self.notice = Some(t("language-saved"));
            }
            Outcome::OpenClean => self.modal = Some(actions::open_clean()),
            Outcome::RunBulk(confirmed) => {
                self.modal = None;
                self.effects.push(Effect::Bulk(confirmed));
            }
            Outcome::OpenWeb(id) => {
                self.modal = None;
                self.start_web(&id);
            }
            Outcome::SaveLogs(_) => {
                self.modal = None;
                self.save_logs();
            }
            Outcome::Open(url) => {
                self.modal = None;
                self.effects.push(Effect::Open(url));
            }
            Outcome::OpenCompose => {
                self.modal = None;
                self.open_compose(false);
            }
            Outcome::OpenBulk => {
                self.modal = None;
                self.open_bulk();
            }
            Outcome::Jump(kind) => {
                self.modal = None;
                self.jump(kind);
            }
            Outcome::Copy(text) => {
                self.modal = None;
                self.effects.push(Effect::Copy(crate::menu::osc52(&text)));
                self.notice = Some(t("copied"));
            }
            Outcome::EditAlias(kind, id) => {
                self.modal = None;
                self.start_alias(kind, &id);
            }
            Outcome::FilterBy(field, text) => {
                self.modal = None;
                self.change_filter(|f| (f.field, f.text) = (field, text));
            }
            Outcome::RunCustom(confirmed) if confirmed.attach => {
                // The terminal is handed over to the command; the TUI comes back when it ends.
                self.modal = None;
                self.custom_running = true;
                self.effects.push(Effect::Session(confirmed));
            }
            // One command at a time in the panel, whoever started it.
            Outcome::RunCustom(_) if self.compose_running => self.modal = Some(Modal::ComposeNote(Unavailable::Busy)),
            Outcome::RunCustom(confirmed) => {
                self.modal =
                    Some(Modal::ComposeOutput(ComposeOutput::new(compose::display_command(&confirmed.command))));
                self.compose_running = true;
                self.custom_running = true;
                self.effects.push(Effect::Custom(confirmed));
            }
            Outcome::EditSettings(edit) => {
                self.modal = None;
                self.effects.push(Effect::EditSettings(edit));
            }
            Outcome::EditCompose(request) => {
                self.modal = None;
                self.effects.push(Effect::EditCompose(request));
            }
            Outcome::RunCompose(confirmed) => {
                // The panel opens at once and fills as the command writes.
                let title = actions::compose_title(&confirmed);
                self.modal = Some(Modal::ComposeOutput(ComposeOutput::new(title)));
                self.compose_running = true;
                self.custom_running = false;
                self.effects.push(Effect::Compose(confirmed));
            }
        }
    }

    /// Opens the menu of actions of the selected element (nothing for an element without actions).
    pub(super) fn open_menu(&mut self) {
        self.menu_anchor = None;
        if let Some(id) = self.selected_id() {
            self.modal = self.menu_of(&id);
        }
    }

    /// The general menu (`m`): what can be done with the selected element, then what can be done in the program now.
    /// An action that does nothing in this context (nothing to hide, no logs) is not listed.
    pub(super) fn open_main_menu(&mut self) {
        self.menu_anchor = None;
        let kind = self.view().kind;
        let (target, mut entries) = match self.selected_id() {
            Some(id) => (
                Some(actions::target(&self.snapshot, kind, &id)),
                crate::menu::actions_for_element(
                    &self.snapshot,
                    kind,
                    &id,
                    &self.config.custom_commands,
                    self.compose_tool,
                    self.remote_host.as_deref(),
                ),
            ),
            None => (None, Vec::new()),
        };
        // The cleaning tools are already an entry of the element's list.
        let has_tools = entries.contains(&crate::menu::MenuEntry::Tools);
        let mut keys = vec![KeyAction::Filter];
        if matches!(kind, Kind::Containers | Kind::Services) {
            keys.push(KeyAction::HideStopped);
        }
        keys.push(KeyAction::Columns);
        if self.detail_visible {
            keys.push(KeyAction::Focus);
        }
        if self.logs_visible() {
            keys.push(KeyAction::Timestamps);
        }
        keys.push(KeyAction::HidePanel);
        if !has_tools {
            keys.push(KeyAction::Prune);
        }
        keys.extend([
            KeyAction::Theme,
            KeyAction::Hosts,
            KeyAction::Settings,
            KeyAction::Mouse,
            KeyAction::Help,
            KeyAction::Quit,
        ]);
        let states = self.option_states();
        entries.extend(
            keys.into_iter()
                .map(|a| crate::menu::MenuEntry::Global(a, crate::help::menu_label(a, &self.config.keys, &states))),
        );
        self.modal = Some(Modal::Main { target, entries, cursor: 0 });
    }

    /// The menu of an element of the current tab: the same entries whoever opens it.
    pub(super) fn menu_of(&self, id: &str) -> Option<Modal> {
        let kind = self.view().kind;
        actions::open(
            &self.snapshot,
            kind,
            id,
            &self.config.custom_commands,
            self.compose_tool,
            self.remote_host.as_deref(),
        )
    }

    /// The menu of servers: this machine and each one of `hosts.toml`; the one in use is marked.
    pub(super) fn open_hosts_menu(&mut self) {
        let mut servers = vec![(t("host-local"), crate::hosts::Resolved::default())];
        for entry in &self.hosts {
            let resolved = crate::hosts::Resolved {
                url: Some(entry.url.clone()),
                name: Some(entry.name.clone()),
                tls_verify: entry.tls_verify,
                from_env: false,
            };
            let shown = crate::host::host_label(Some(&entry.url)).unwrap_or_else(|| entry.url.clone());
            servers.push((format!("{}  {shown}", entry.name), resolved));
        }
        // The one in use is found by its URL: started with DOCKER_HOST or a URL not in the file, none is marked.
        let current = servers.iter().position(|(_, s)| s.url == self.host_url);
        for (i, (label, _)) in servers.iter_mut().enumerate() {
            *label = format!("{} {label}", if Some(i) == current { "*" } else { " " });
        }
        self.modal = Some(Modal::HostMenu { servers, cursor: current.unwrap_or(0) });
    }

    /// Starts showing another server: what belonged to the old one is dropped and the first read of the new one fills
    /// the tables again.
    pub fn switch_host(&mut self, choice: &crate::hosts::Resolved) {
        self.host_name.clone_from(&choice.name);
        self.host_url.clone_from(&choice.url);
        self.web_host = crate::web::remote_host(choice.url.as_deref());
        self.remote_host = choice.url.clone().filter(|h| !crate::host::is_local(Some(h)));
        self.snapshot = crate::model::Snapshot::default();
        self.table_stats.clear();
        self.stack.truncate(1);
        self.error = None;
        self.link = crate::events::Link::Connecting;
        self.notice = None;
        self.redraw = true;
    }

    /// The menu of color themes, with the cursor on the one in use.
    pub(super) fn open_theme_menu(&mut self) {
        let cursor = crate::theme::Preset::all().iter().position(|p| *p == self.config.theme.preset).unwrap_or(0);
        self.modal = Some(Modal::ThemeMenu { cursor, shown: cursor });
    }

    /// Opens the published ports of a container: straight away when there is one, a menu when there are several,
    /// a warning when there are none.
    pub(super) fn start_web(&mut self, id: &str) {
        let mut urls = self
            .snapshot
            .containers
            .iter()
            .find(|c| c.id == id)
            .map_or_default(|c| crate::web::web_urls(c, self.web_host.as_deref()));
        match urls.len() {
            0 => self.action_error = Some(t("web-none")),
            1 => self.effects.push(Effect::Open(urls.remove(0))),
            _ => self.modal = Some(Modal::WebMenu { urls, cursor: 0 }),
        }
    }

    /// The `w` key: the ports of the selected container.
    pub(super) fn open_web(&mut self) {
        if self.view().kind != Kind::Containers {
            return;
        }
        if let Some(id) = self.selected_id() {
            self.start_web(&id);
        }
    }

    /// Opens the confirmation of a shell in the selected container (nothing if it cannot take one).
    pub(super) fn open_shell(&mut self) {
        if let Some(id) = self.selected_id() {
            self.modal = actions::open_shell(&self.snapshot, self.view().kind, &id);
        }
    }

    /// Opens the confirmation of an attach to the selected container (nothing if it is not running).
    pub(super) fn open_attach(&mut self) {
        if let Some(id) = self.selected_id() {
            self.modal = actions::open_attach(&self.snapshot, self.view().kind, &id);
        }
    }

    /// Opens the Compose menu (`u`), or the confirmation of a rebuild (`R`), for the selected element.
    pub(super) fn open_compose(&mut self, rebuild: bool) {
        if self.compose_running {
            self.modal = Some(Modal::ComposeNote(Unavailable::Busy));
            return;
        }
        let (kind, selected) = (self.view().kind, self.selected_id());
        let exists = |dir: &str| std::path::Path::new(dir).is_dir();
        let remote = self.remote_host.as_deref();
        self.modal = Some(if rebuild {
            actions::open_rebuild(&self.snapshot, kind, selected.as_deref(), self.compose_tool, remote, exists)
        } else {
            actions::open_compose(&self.snapshot, kind, selected.as_deref(), self.compose_tool, remote, exists)
        });
    }

    /// Opens the bulk actions for the selected element and the rows the table shows.
    pub(super) fn open_bulk(&mut self) {
        let visible = self.items();
        let selected = self.selected_id();
        self.modal = Some(actions::open_bulk(&self.snapshot, self.view().kind, selected.as_deref(), &visible));
    }

    /// A line or the end of the running Compose command: it goes to the panel if it is still open, and the end
    /// is always reported in the footer.
    pub fn on_compose(&mut self, event: ComposeEvent) {
        if let ComposeEvent::Done(result) = &event {
            self.compose_running = false;
            self.report_end(result);
            self.custom_running = false;
        }
        let Some(Modal::ComposeOutput(output)) = &mut self.modal else { return };
        match event {
            ComposeEvent::Line(line) => output.push(line),
            ComposeEvent::Done(Ok(code)) => output.status = ComposeStatus::Exited(code),
            ComposeEvent::Done(Err(why)) => output.status = ComposeStatus::Failed(why),
        }
    }

    /// The end of a command in the footer: Compose and custom commands have their own texts.
    pub(super) fn report_end(&mut self, result: &Result<i32, String>) {
        let (done, exit) =
            if self.custom_running { ("custom-done", "custom-exit") } else { ("compose-done", "compose-exit") };
        match result {
            Ok(0) => self.notice = Some(t(done)),
            Ok(code) => self.action_error = Some(t_args(exit, &[("code", i64::from(*code).into())])),
            Err(why) => self.action_error = Some(t_args("compose-failed", &[("message", why.as_str().into())])),
        }
    }

    /// Reports how a custom command that had the terminal ended.
    pub fn on_session_done(&mut self, result: Result<i32, String>) {
        self.report_end(&result);
        self.custom_running = false;
    }

    /// Shows how a bulk action ended: the successes as a notice and the failures as an error.
    pub fn on_bulk_done(&mut self, report: &crate::docker::BulkReport) {
        self.report_counts(("bulk-done", report.done), "bulk-failed", &report.failed);
    }

    /// Shows how a prune ended: the successes as a notice and the refusals as an error.
    pub fn on_prune_done(&mut self, report: &crate::docker::PruneReport) {
        self.report_counts(("prune-done", report.removed), "prune-failed", &report.failed);
    }

    /// How many elements went well as a notice, and the failures (with how many) as an error.
    pub(super) fn report_counts(
        &mut self,
        (done_key, done): (&'static str, usize),
        failed_key: &'static str,
        failed: &[String],
    ) {
        self.notice = Some(t_args(done_key, &[("n", (done as i64).into())]));
        self.action_error = (!failed.is_empty())
            .then(|| t_args(failed_key, &[("n", (failed.len() as i64).into()), ("errors", failed.join("; ").into())]));
    }

    /// Shows how a cleaning tool ended: the freed space as a notice and what Docker refused as an error.
    pub fn on_tool_done(&mut self, report: &crate::tools::ToolReport) {
        self.notice = Some(t_args("tools-done", &[("size", human_size(report.freed).into())]));
        self.action_error =
            (!report.failed.is_empty()).then(|| t_args("tools-failed", &[("errors", report.failed.join("; ").into())]));
    }

    /// How the edit of a settings file ended, apart from a valid one (`apply_config`, `apply_hosts`).
    pub fn on_settings_done(&mut self, edit: SettingsEdit, result: SettingsResult) {
        match result {
            SettingsResult::NoEditor => self.modal = Some(Modal::ComposeNote(Unavailable::NoEditor)),
            SettingsResult::NotEditable(why) | SettingsResult::Failed(why) => {
                self.action_error = Some(t_args("settings-failed", &[("message", why.as_str().into())]));
            }
            SettingsResult::Invalid(errors) => {
                self.modal = Some(Modal::SettingsInvalid { edit, errors, cursor: 0 });
            }
            SettingsResult::Unchanged | SettingsResult::Applied(..) => {}
        }
    }

    /// Applies a configuration the user just saved, as far as it can be done while running: colors, mouse, intervals,
    /// keys and custom commands. The language is the one thing that needs a restart.
    pub fn apply_config(&mut self, config: Config, unknown: &[String]) {
        let restart = config.language != self.config.language;
        if config.mouse != self.config.mouse {
            self.set_mouse(config.mouse);
        }
        // A color switch made with the key survives a reload that did not touch the option.
        let color = if config.color_mode == self.config.color_mode { self.config.color } else { config.color };
        self.config = Config { color, ..config };
        self.state_rebase = true;
        let mut text = t(if restart { "settings-config-restart" } else { "settings-config-applied" });
        if let Some(unknown) = unknown_options(unknown) {
            text = format!("{text} {unknown}");
        }
        self.say(text);
    }

    /// Says the servers were reloaded; `restart` when the server in use is not the one bitacle-node is connected to.
    pub fn on_hosts_applied(&mut self, count: usize, restart: bool) {
        let mut text = t_args("settings-hosts-applied", &[("n", (count as i64).into())]);
        if restart {
            text = format!("{text} {}", t("settings-hosts-restart"));
        }
        self.say(text);
    }

    /// How the edit of a Compose file ended: a problem is said, an invalid file shows what Compose complained
    /// about, and a valid one offers to apply it (`up -d`) with the usual confirmation.
    pub fn on_edit_done(&mut self, request: &EditRequest, result: EditResult) {
        match result {
            EditResult::Unchanged => {}
            EditResult::NoEditor => self.modal = Some(Modal::ComposeNote(Unavailable::NoEditor)),
            EditResult::NotEditable(why) => {
                let args = [("path", request.path.as_str().into()), ("why", why.as_str().into())];
                self.action_error = Some(t_args("edit-not-editable", &args));
            }
            EditResult::Failed(why) => {
                self.action_error = Some(t_args("compose-failed", &[("message", why.as_str().into())]));
            }
            EditResult::Invalid(lines) => {
                let title = compose::display_command(&compose::validate_command(request.tool, &request.context));
                let mut output = ComposeOutput::new(title);
                output.lines = lines;
                output.status = ComposeStatus::Exited(1);
                self.modal = Some(Modal::ComposeOutput(output));
            }
            EditResult::Valid if self.compose_running => self.modal = Some(Modal::ComposeNote(Unavailable::Busy)),
            EditResult::Valid => self.modal = Some(actions::apply_after_edit(request.tool, &request.context)),
        }
    }
}
