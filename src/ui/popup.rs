//! The popups drawn over everything: the help, the menus, the confirmations, the messages and the output panel.

use super::*;

/// The help window: the table of keys, scrollable, with a Close button (`yes` in the areas) on its last row.
pub(super) fn draw_help(
    frame: &mut Frame,
    state: &mut HelpState,
    keys: &Keys,
    states: &[(KeyAction, bool)],
    remote: bool,
) -> PopupAreas {
    let mut lines = help_lines_with(keys, states);
    if remote {
        // What does not follow the daemon to the other machine: told where the user looks for help.
        lines.push(HelpLine::Blank);
        lines.push(HelpLine::Heading(t("help-remote-heading")));
        lines.push(HelpLine::Heading(t("help-remote-custom")));
        lines.push(HelpLine::Heading(t("help-remote-compose")));
    }
    let screen = frame.area();
    let keys_width = lines
        .iter()
        .filter_map(|l| if let HelpLine::Entry { keys, .. } = l { Some(keys.chars().count()) } else { None })
        .max()
        .unwrap_or(0);
    // A line longer than the window goes on the next row instead of being cut at the border.
    let lines = wrap_help(lines, keys_width, usize::from(screen.width).saturating_sub(4));
    let content_width = lines
        .iter()
        .map(|l| match l {
            HelpLine::Entry { description, .. } => keys_width + 2 + description.chars().count(),
            HelpLine::Heading(h) => h.chars().count(),
            HelpLine::Blank => 0,
        })
        .max()
        .unwrap_or(0);
    let outer = centered(screen, (content_width as u16).saturating_add(4), (lines.len() as u16).saturating_add(4));
    let inner = draw_box(frame, outer, theme::get().block().title(format!(" {} ", t("help-title"))));
    // The last row of the window is the Close button; the rest is the scrolled text.
    let body_height = inner.height.saturating_sub(1);
    state.fit(lines.len(), usize::from(body_height));
    let text: Vec<Line> = lines
        .iter()
        .skip(state.scroll)
        .take(usize::from(body_height))
        .map(|l| match l {
            HelpLine::Heading(h) => Line::styled(h.as_str(), Style::new().add_modifier(Modifier::BOLD)),
            HelpLine::Entry { keys, description } => Line::from(vec![
                Span::styled(format!("{keys:<keys_width$}  "), Theme::fg(theme::get().accent)),
                Span::raw(description.as_str()),
            ]),
            HelpLine::Blank => Line::from(""),
        })
        .collect();
    frame.render_widget(Paragraph::new(text), Rect::new(inner.x, inner.y, inner.width, body_height));
    let bar = draw_scrollbar(
        frame,
        right_border(outer, inner.y, body_height),
        lines.len(),
        usize::from(body_height),
        state.scroll,
    );
    let close_text = format!("[ {} ]", t("help-close"));
    let close_row = Rect::new(inner.x, inner.bottom().saturating_sub(1), inner.width, u16::from(inner.height > 0));
    let close = Rect::new(close_row.x, close_row.y, close_text.chars().count() as u16, close_row.height)
        .intersection(close_row);
    frame.render_widget(Line::styled(close_text, Style::new().add_modifier(Modifier::BOLD)), close);
    PopupAreas { outer, yes: close, bar, ..Default::default() }
}

/// Splits `text` into rows of at most `width` columns, breaking at spaces (a word longer than the row is cut).
pub(super) fn wrap_words(text: &str, width: usize) -> Vec<String> {
    let width = width.max(1);
    let mut rows: Vec<String> = Vec::new();
    let mut row = String::new();
    for word in text.split_whitespace() {
        let mut word = word.to_owned();
        while word.chars().count() > width {
            if !row.is_empty() {
                rows.push(std::mem::take(&mut row));
            }
            let head: String = word.chars().take(width).collect();
            word = word.chars().skip(width).collect();
            rows.push(head);
        }
        let needed = row.chars().count() + usize::from(!row.is_empty()) + word.chars().count();
        if !row.is_empty() && needed > width {
            rows.push(std::mem::take(&mut row));
        }
        if !row.is_empty() {
            row.push(' ');
        }
        row.push_str(&word);
    }
    if !row.is_empty() || rows.is_empty() {
        rows.push(row);
    }
    rows
}

/// The help lines with the long ones wrapped to `available` columns: the description goes under itself, the keys
/// column stays empty on the continuation rows.
fn wrap_help(lines: Vec<HelpLine>, keys_width: usize, available: usize) -> Vec<HelpLine> {
    let mut out = Vec::with_capacity(lines.len());
    for line in lines {
        match line {
            HelpLine::Entry { keys, description } if keys_width + 2 + description.chars().count() > available => {
                let room = available.saturating_sub(keys_width + 2).max(10);
                let mut rows = wrap_words(&description, room).into_iter();
                out.push(HelpLine::Entry { keys, description: rows.next().unwrap_or_default() });
                out.extend(rows.map(|description| HelpLine::Entry { keys: String::new(), description }));
            }
            HelpLine::Heading(h) if h.chars().count() > available => {
                out.extend(wrap_words(&h, available.max(10)).into_iter().map(HelpLine::Heading));
            }
            other => out.push(other),
        }
    }
    out
}

/// Key of the question of a confirmation. Kept as constants (never built) so the texts can be checked.
pub(super) fn confirm_key(target: &Target, action: Action) -> &'static str {
    match (target.kind, action) {
        (Kind::Containers, Action::Shell) => "confirm-container-shell",
        (Kind::Containers, Action::Attach) => "confirm-container-attach",
        (Kind::Containers, Action::Start) => "confirm-container-start",
        (Kind::Containers, Action::Stop) => "confirm-container-stop",
        (Kind::Containers, Action::Restart) => "confirm-container-restart",
        (Kind::Containers, Action::Pause) => "confirm-container-pause",
        (Kind::Containers, Action::Unpause) => "confirm-container-unpause",
        (Kind::Containers, Action::Remove) => "confirm-container-remove",
        // The web action opens a browser straight away: it has no confirmation.
        (Kind::Images, _) => "confirm-image-remove",
        (Kind::Networks, _) => "confirm-network-remove",
        _ => "confirm-volume-remove",
    }
}

/// The lines about what else the action touches.
pub(super) fn impact_lines(target: &Target, impact: &Impact) -> Vec<String> {
    let mut lines = Vec::new();
    if !impact.containers.is_empty() {
        let key = match target.kind {
            Kind::Images => "impact-image-used",
            Kind::Networks => "impact-network-used",
            _ => "impact-volume-used",
        };
        let args =
            [("n", FluentValue::from(impact.containers.len() as i64)), ("names", impact.containers.join(", ").into())];
        lines.push(t_args(key, &args));
    }
    if let Some(service) = &impact.service {
        lines.push(t_args("impact-container-service", &[("service", service.as_str().into())]));
    }
    if lines.is_empty() {
        lines.push(t("impact-none"));
    }
    lines
}

/// A rectangle of `width` x `height` centered in `area` (clipped to it).
pub(super) fn centered(area: Rect, width: u16, height: u16) -> Rect {
    let (width, height) = (width.min(area.width), height.min(area.height));
    Rect::new(area.x + (area.width - width) / 2, area.y + (area.height - height) / 2, width, height)
}

/// Rows needed to show `text` in `width` columns, counting a word wrap pessimistically (one row more per line
/// when it does not fit).
pub(super) fn wrapped_rows(text: &str, width: u16) -> u16 {
    let width = width.max(1) as usize;
    let chars = text.chars().count();
    (chars / width + usize::from(!chars.is_multiple_of(width) || chars == 0) + usize::from(chars > width)) as u16
}

/// Draws the menu or the confirmation over everything and returns where its parts are, for the mouse.
pub(super) fn draw_modal(
    frame: &mut Frame,
    modal: &Modal,
    remote: bool,
    anchor: Option<(u16, u16)>,
    focus_yes: bool,
) -> PopupAreas {
    match modal {
        Modal::Menu { target, entries, .. } if entries.is_empty() => {
            let title = t_args("menu-title", &[("name", target.name.as_str().into())]);
            draw_note_at(frame, &title, &t("menu-empty"), anchor)
        }
        Modal::Menu { target, entries, cursor } => {
            let title = t_args("menu-title", &[("name", target.name.as_str().into())]);
            let labels: Vec<String> = entries.iter().map(MenuEntry::label).collect();
            draw_menu_with_intro(frame, &title, None, &labels, *cursor, anchor)
        }
        Modal::Main { entries, cursor, .. } => {
            let labels: Vec<String> = entries.iter().map(MenuEntry::label).collect();
            draw_menu_with_intro(frame, &t("main-menu-title"), None, &labels, *cursor, anchor)
        }
        Modal::Confirm { target, action, impact } => {
            let question = t_args(confirm_key(target, *action), &[("name", target.name.as_str().into())]);
            let mut lines = vec![question];
            if matches!(action, Action::Shell | Action::Attach) {
                // Nothing else is affected, but ending the main process stops the container: say how to let go.
                lines.extend((*action == Action::Attach).then(|| t("attach-warning")));
                // A privileged container deserves an explicit warning.
                lines.extend(impact.privileged.then(|| t("impact-container-privileged")));
            } else {
                lines.extend(impact_lines(target, impact));
            }
            let red = action.destructive() || impact.privileged;
            draw_confirm(
                frame,
                focus_yes,
                lines,
                if red { theme::get().confirm_danger } else { theme::get().confirm_warn },
            )
        }
        Modal::WebMenu { urls, cursor } => draw_menu(frame, &t("web-menu-title"), urls, *cursor),
        Modal::SettingsMenu { cursor } => {
            let labels =
                [t("settings-edit-hosts"), t("settings-edit-config"), t("settings-language"), t("settings-theme")];
            draw_menu(frame, &t("settings-menu-title"), &labels, *cursor)
        }
        Modal::LanguageMenu { cursor } => {
            let labels: Vec<String> =
                crate::i18n::languages().iter().map(|l| format!("{}  {}", l.code, l.meta.name)).collect();
            draw_menu(frame, &t("language-menu-title"), &labels, *cursor)
        }
        Modal::HostMenu { servers, cursor } => {
            let labels: Vec<String> = servers.iter().map(|(label, _)| label.clone()).collect();
            draw_menu(frame, &t("hosts-menu-title"), &labels, *cursor)
        }
        Modal::ThemeMenu { cursor, .. } => {
            let mut labels: Vec<String> = crate::theme::Preset::all().iter().map(|p| p.name().to_owned()).collect();
            labels.extend([format!("[ {} ]", t("button-accept")), format!("[ {} ]", t("button-cancel"))]);
            draw_menu(frame, &t("theme-menu-title"), &labels, *cursor)
        }
        Modal::SettingsInvalid { errors, cursor, .. } => {
            let labels = [t("settings-edit-again"), t("settings-discard")];
            draw_menu_with_intro(frame, &t("settings-invalid-title"), Some(&errors.join(" | ")), &labels, *cursor, None)
        }
        Modal::CleanMenu { cursor } => {
            let labels: Vec<String> = CLEAN_ENTRIES
                .iter()
                .map(|e| match e {
                    CleanEntry::Prune(kind) => t(prune_label_key(*kind)),
                    CleanEntry::Tool(tool) => t(tool.label_key()),
                })
                .collect();
            draw_menu(frame, &t("prune-menu-title"), &labels, *cursor)
        }
        Modal::PruneConfirm { kind, targets, bytes } => {
            let n = FluentValue::from(targets.len() as i64);
            let mut lines = vec![t_args(prune_confirm_key(*kind), &[("n", n.clone())])];
            lines.extend(names_lines(targets, PRUNE_NAMES_SHOWN, "prune-more"));
            if let Some(bytes) = bytes {
                lines.push(t_args("prune-size", &[("size", human_size(*bytes).into())]));
            }
            draw_confirm(frame, focus_yes, lines, theme::get().confirm_danger)
        }
        Modal::ToolConfirm { tool, host, bytes, armed } => draw_confirm(
            frame,
            focus_yes,
            tool_confirm_lines(*tool, host.as_deref(), *bytes, *armed),
            theme::get().confirm_danger,
        ),
        Modal::BulkMenu { groups, cursor } => {
            let labels: Vec<String> = groups.iter().map(bulk_group_label).collect();
            draw_menu_with_intro(frame, &t("bulk-menu-title"), Some(&t("bulk-menu-intro")), &labels, *cursor, None)
        }
        Modal::BulkActions { group, cursor } => {
            let labels: Vec<String> = BULK_ACTIONS.iter().map(|a| t(bulk_label_key(*a))).collect();
            draw_menu(frame, &bulk_group_label(group), &labels, *cursor)
        }
        Modal::BulkConfirm { group, action, targets } => {
            let lines = bulk_confirm_lines(group, *action, targets);
            draw_confirm(
                frame,
                focus_yes,
                lines,
                if action.destructive() { theme::get().confirm_danger } else { theme::get().confirm_warn },
            )
        }
        Modal::ComposeMenu { context, actions, cursor, .. } => {
            let title = t_args("compose-menu-title", &[("project", context.project.as_str().into())]);
            let labels: Vec<String> = actions.iter().map(|a| compose_label(*a, context.service.as_deref())).collect();
            draw_menu(frame, &title, &labels, *cursor)
        }
        Modal::ComposeFilePick { context, cursor, .. } => {
            // The paths are the labels' own text, shown as written.
            draw_menu(frame, &t("compose-edit-pick-title"), &context.config_files, *cursor)
        }
        Modal::ComposeConfirm { action, project, command, env, volumes, armed } => {
            let question = t_args(action.confirm_key(), &[("project", project.as_str().into())]);
            // The exact command, as it will be run.
            let mut lines = vec![question, t_args("compose-command", &[("command", display_command(command).into())])];
            // Which daemon it will act on (without any password the host may carry).
            let target =
                env.iter().find(|(name, _)| name == "DOCKER_HOST").and_then(|(_, h)| host::host_label(Some(h)));
            lines.extend(target.map(|host| t_args("compose-remote-target", &[("host", host.into())])));
            if action.reinforced() {
                lines.extend(volume_lines(volumes));
            }
            lines.extend(armed.then(|| t("tools-armed")));
            draw_confirm(
                frame,
                focus_yes,
                lines,
                if action.destructive() { theme::get().confirm_danger } else { theme::get().confirm_warn },
            )
        }
        Modal::CustomConfirm { name, command, attach } => {
            // The whole command, expanded, as it will be run: there is no way to skip this screen.
            let mut lines = vec![
                t_args("custom-confirm", &[("name", name.as_str().into())]),
                t_args("compose-command", &[("command", display_command(command).into())]),
            ];
            lines.extend(attach.then(|| t("custom-attach-note")));
            lines.extend(remote.then(|| t("custom-remote-note")));
            draw_confirm(frame, focus_yes, lines, theme::get().confirm_warn)
        }
        Modal::ComposeNote(why) => draw_note(frame, &t("compose-title"), &t(compose_note_key(*why))),
        Modal::ComposeOutput(output) => draw_compose_output(frame, output),
        Modal::Alert(text) => draw_alert(frame, text),
        Modal::BulkNote(note) => draw_note(frame, &t("bulk-menu-title"), &t(bulk_note_key(*note))),
        Modal::PruneEmpty { kind } => draw_note(frame, &t("prune-menu-title"), &t(prune_empty_key(*kind))),
    }
}

/// The entry of a Compose action; the ones for a service say which.
/// Which volumes a `down --volumes` removes, as far as the containers of the project say (at most
/// `PRUNE_NAMES_SHOWN` names, then «and N more»).
pub(super) fn volume_lines(volumes: &[String]) -> Vec<String> {
    if volumes.is_empty() {
        return vec![t("compose-volumes-none")];
    }
    let mut lines = vec![t_args("compose-volumes", &[("n", (volumes.len() as i64).into())])];
    lines.extend(volumes.iter().take(PRUNE_NAMES_SHOWN).map(|v| format!("  {v}")));
    if volumes.len() > PRUNE_NAMES_SHOWN {
        lines.push(t_args("prune-more", &[("n", ((volumes.len() - PRUNE_NAMES_SHOWN) as i64).into())]));
    }
    lines
}

pub(super) fn compose_label(action: ComposeAction, service: Option<&str>) -> String {
    t_args(action.label_key(), &[("name", service.unwrap_or_default().into())])
}

pub(super) fn compose_note_key(why: Unavailable) -> &'static str {
    match why {
        Unavailable::NoTool => "compose-note-no-tool",
        Unavailable::NoProject => "compose-note-no-project",
        Unavailable::NoDirectory => "compose-note-no-directory",
        Unavailable::NeedsFiles => "compose-note-needs-files",
        Unavailable::RemoteNeedsPlugin => "compose-note-remote-plugin",
        Unavailable::NoEditor => "compose-note-no-editor",
        Unavailable::Busy => "compose-note-busy",
    }
}

/// The last lines of the output of the command, under its title, with how it ended on the bottom border.
pub(super) fn draw_compose_output(frame: &mut Frame, output: &ComposeOutput) -> PopupAreas {
    let screen = frame.area();
    let outer = centered(screen, screen.width.saturating_sub(4), screen.height.saturating_sub(4).min(20));
    let status = match &output.status {
        ComposeStatus::Running => t("compose-running"),
        ComposeStatus::Exited(code) => t_args("compose-exited", &[("code", i64::from(*code).into())]),
        ComposeStatus::Failed(why) => t_args("compose-failed", &[("message", why.as_str().into())]),
    };
    let color = match output.status {
        ComposeStatus::Running => theme::get().warn,
        ComposeStatus::Exited(0) => theme::get().ok,
        _ => theme::get().error,
    };
    let block = theme::get()
        .block_colored(color)
        .title(format!(" {} ", output.title))
        .title_bottom(Line::from(format!(" {status} | {} ", t("compose-close"))));
    let inner = draw_box(frame, outer, block);
    let height = inner.height as usize;
    let start = output.lines.len().saturating_sub(height);
    let text: Vec<Line> = output.lines[start..].iter().map(|l| Line::from(l.as_str())).collect();
    frame.render_widget(Paragraph::new(text), inner);
    PopupAreas { outer, ..Default::default() }
}

/// A one-line message in a box, with nothing to confirm: any key or click closes it.
pub(super) fn draw_note(frame: &mut Frame, title: &str, text: &str) -> PopupAreas {
    draw_note_at(frame, title, text, None)
}

/// The note, at the pointer when there is one (a right click) and centered otherwise.
pub(super) fn draw_note_at(frame: &mut Frame, title: &str, text: &str, anchor: Option<(u16, u16)>) -> PopupAreas {
    let screen = frame.area();
    let size = ((text.chars().count() as u16 + 4).min(screen.width), 3);
    let outer = place(screen, anchor, size);
    let inner = draw_box(frame, outer, theme::get().block().title(format!(" {title} ")));
    // One column of margin on each side, like the menus.
    frame.render_widget(Line::from(format!(" {text}")), inner);
    PopupAreas { outer, ..Default::default() }
}

/// Clears `area` and draws `block` on it, returning the inside: how every popup starts.
fn draw_box(frame: &mut Frame, area: Rect, block: Block) -> Rect {
    let inner = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);
    inner
}

/// The names of what a confirmation touches, up to `shown` of them, then «and N more» (`more_key`).
fn names_lines(targets: &[Target], shown: usize, more_key: &'static str) -> Vec<String> {
    let names: Vec<&str> = targets.iter().take(shown).map(|t| t.name.as_str()).collect();
    let mut lines = vec![names.join(", ")];
    if targets.len() > shown {
        lines.push(t_args(more_key, &[("n", ((targets.len() - shown) as i64).into())]));
    }
    lines
}

/// The entry of a group in the bulk menu: the scope and its name.
pub(super) fn bulk_group_label(group: &BulkGroup) -> String {
    let key = match group.scope {
        BulkScope::Project => "bulk-group-project",
        BulkScope::Service => "bulk-group-service",
        BulkScope::Visible => "bulk-group-visible",
    };
    t_args(key, &[("name", group.name.as_str().into()), ("n", (group.members.len() as i64).into())])
}

/// How many names a group confirmation lists before saying «and N more».
pub(super) const BULK_NAMES_SHOWN: usize = 10;

/// The text of a group confirmation: the question, then the names of the containers (up to `BULK_NAMES_SHOWN`).
pub(super) fn bulk_confirm_lines(group: &BulkGroup, action: Action, targets: &[Target]) -> Vec<String> {
    let n = FluentValue::from(targets.len() as i64);
    let mut lines = vec![t_args(bulk_confirm_key(action), &[("n", n), ("group", bulk_group_label(group).into())])];
    lines.extend(names_lines(targets, BULK_NAMES_SHOWN, "bulk-more"));
    lines
}

pub(super) fn bulk_confirm_key(action: Action) -> &'static str {
    match action {
        Action::Stop => "bulk-confirm-stop",
        Action::Restart => "bulk-confirm-restart",
        Action::Pause => "bulk-confirm-pause",
        Action::Unpause => "bulk-confirm-unpause",
        _ => "bulk-confirm-remove",
    }
}

pub(super) fn bulk_note_key(note: BulkNote) -> &'static str {
    match note {
        BulkNote::NoGroup => "bulk-note-none",
        BulkNote::NothingToDo => "bulk-note-nothing",
    }
}

/// The text of a tool confirmation: what it removes, where, how much it frees (when known) and, once armed, the
/// last warning of the reinforced ones.
pub(super) fn tool_confirm_lines(tool: CleanTool, host: Option<&str>, bytes: Option<u64>, armed: bool) -> Vec<String> {
    let mut lines = vec![t(tool.confirm_key())];
    lines.push(match host {
        Some(host) => t_args("tools-host-remote", &[("host", host.into())]),
        None => t("tools-host-local"),
    });
    lines.push(match bytes {
        Some(bytes) => t_args("tools-size", &[("size", human_size(bytes).into())]),
        None => t("tools-size-unknown"),
    });
    lines.extend(armed.then(|| t("tools-armed")));
    lines
}

/// How many names a prune confirmation lists before saying «and N more».
pub(super) const PRUNE_NAMES_SHOWN: usize = 12;

pub(super) fn prune_label_key(kind: Kind) -> &'static str {
    match kind {
        Kind::Containers => "prune-containers",
        Kind::Images => "prune-images",
        Kind::Networks => "prune-networks",
        _ => "prune-volumes",
    }
}

pub(super) fn prune_confirm_key(kind: Kind) -> &'static str {
    match kind {
        Kind::Containers => "prune-confirm-containers",
        Kind::Images => "prune-confirm-images",
        Kind::Networks => "prune-confirm-networks",
        _ => "prune-confirm-volumes",
    }
}

pub(super) fn prune_empty_key(kind: Kind) -> &'static str {
    match kind {
        Kind::Containers => "prune-empty-containers",
        Kind::Images => "prune-empty-images",
        Kind::Networks => "prune-empty-networks",
        _ => "prune-empty-volumes",
    }
}

/// A menu of labels with the cursor on one of them.
pub(super) fn draw_menu(frame: &mut Frame, title: &str, labels: &[String], cursor: usize) -> PopupAreas {
    draw_menu_with_intro(frame, title, None, labels, cursor, None)
}

/// Where a popup of `size` goes: at the pointer, kept inside the screen, or centered without one.
pub(super) fn place(screen: Rect, anchor: Option<(u16, u16)>, size: (u16, u16)) -> Rect {
    match anchor {
        Some(at) => crate::menu::anchored(screen, at, size),
        None => centered(screen, size.0, size.1),
    }
}

/// The first entry shown of a menu of `len` entries with room for `visible` of them: 0 while the cursor fits, then
/// the one that puts the cursor on the last row.
pub(super) fn menu_first_row(cursor: usize, len: usize, visible: usize) -> usize {
    if visible == 0 {
        return cursor.min(len.saturating_sub(1));
    }
    cursor.min(len.saturating_sub(1)).saturating_sub(visible - 1)
}

/// A menu that may start with a sentence saying what the entries do; the entries come after it.
pub(super) fn draw_menu_with_intro(
    frame: &mut Frame,
    title: &str,
    intro: Option<&str>,
    labels: &[String],
    cursor: usize,
    anchor: Option<(u16, u16)>,
) -> PopupAreas {
    let intro_width = intro.map_or(0, |i| i.chars().count());
    let top = u16::from(intro.is_some());
    let inner_width =
        labels.iter().map(|l| l.chars().count()).max().unwrap_or(0).max(title.chars().count()).max(intro_width) as u16
            + 4;
    let outer = place(frame.area(), anchor, (inner_width + 2, labels.len() as u16 + top + 2));
    let inner = draw_box(frame, outer, theme::get().block().title(format!(" {title} ")));
    if let Some(intro) = intro {
        frame.render_widget(
            Line::styled(format!(" {intro}"), Style::new().add_modifier(Modifier::DIM)),
            Rect { height: 1, ..inner },
        );
    }
    // A menu taller than the screen scrolls: the window of entries keeps the cursor on its last row when it would
    // fall below. Entries out of the window get an empty zone, so a click never picks one that is not shown.
    let visible = usize::from(inner.height.saturating_sub(top));
    let first = menu_first_row(cursor, labels.len(), visible);
    let mut entries = Vec::new();
    for (i, label) in labels.iter().enumerate() {
        if i < first || i >= first + visible {
            entries.push(Rect::default());
            continue;
        }
        let row = Rect::new(inner.x, inner.y + top + (i - first) as u16, inner.width, 1);
        let style = if i == cursor { theme::get().selected() } else { Style::new() };
        frame.render_widget(Line::styled(format!(" {label}"), style), row);
        entries.push(row);
    }
    let bar_area = super::right_border(outer, inner.y + top, visible as u16);
    let bar = super::draw_scrollbar(frame, bar_area, labels.len(), visible, first);
    PopupAreas { outer, entries, bar, ..Default::default() }
}

/// A warning with a single «Confirm» button, which is always the focused one.
pub(super) fn draw_alert(frame: &mut Frame, text: &str) -> PopupAreas {
    let screen = frame.area();
    let width = screen.width.min(70);
    let body = wrapped_rows(text, width.saturating_sub(4));
    let outer = centered(screen, width, body + 4);
    let block = theme::get().block_colored(theme::get().alert).title(format!(" {} ", t("alert-title")));
    let inner = draw_box(frame, outer, block);
    let [body_area, buttons] = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(inner);
    frame.render_widget(Paragraph::new(text).wrap(Wrap { trim: true }), body_area);
    let label = format!("[ {} ]", t("confirm-yes"));
    let yes = Rect::new(buttons.x, buttons.y, label.chars().count() as u16, 1).intersection(buttons);
    frame.render_widget(
        Line::styled(label, Theme::fg(theme::get().alert).add_modifier(Modifier::BOLD | Modifier::REVERSED)),
        yes,
    );
    PopupAreas { outer, yes, ..Default::default() }
}

/// A confirmation: the first line in bold, the rest as text, and the yes/no buttons.
pub(super) fn draw_confirm(
    frame: &mut Frame,
    focus_yes: bool,
    lines: Vec<String>,
    color: ratatui::style::Color,
) -> PopupAreas {
    let screen = frame.area();
    let width = screen.width.min(70);
    let text_width = width.saturating_sub(4);
    let body: u16 = lines.iter().map(|l| wrapped_rows(l, text_width)).sum();
    let outer = centered(screen, width, body + 5);
    let block = theme::get().block_colored(color).title(format!(" {} ", t("confirm-title")));
    let inner = draw_box(frame, outer, block);
    let text: Vec<Line> = lines
        .into_iter()
        .enumerate()
        .map(|(i, l)| if i == 0 { Line::styled(l, Style::new().add_modifier(Modifier::BOLD)) } else { Line::from(l) })
        .collect();
    let [body_area, buttons] = Layout::vertical([Constraint::Min(1), Constraint::Length(1)]).areas(inner);
    frame.render_widget(Paragraph::new(text).wrap(Wrap { trim: true }), body_area);
    let (yes_text, no_text) = (format!("[ {} ]", t("confirm-yes")), format!("[ {} ]", t("confirm-no")));
    let yes = Rect::new(buttons.x, buttons.y, yes_text.chars().count() as u16, 1).intersection(buttons);
    let no = Rect::new(yes.right() + 2, buttons.y, no_text.chars().count() as u16, 1).intersection(buttons);
    // The focused button is the one Enter presses: reversed.
    let button = |focused: bool, bold: Style| if focused { bold.add_modifier(Modifier::REVERSED) } else { bold };
    let yes_style = button(focus_yes, Style::new().fg(color).add_modifier(Modifier::BOLD));
    frame.render_widget(Line::styled(yes_text, yes_style), yes);
    frame.render_widget(Line::styled(no_text, button(!focus_yes, Style::new())), no);
    PopupAreas { outer, yes, no, ..Default::default() }
}
