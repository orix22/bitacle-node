//! The detail panel: what it shows, how it scrolls, the search in the logs and the subviews.

use super::{
    App, Content, DataTable, DetailEvent, DetailKey, DetailRequest, Effect, History, Instant, Kind, LogBuffer,
    LogSearch, Match, Result, SAVED_NOTICE, Scroll, Subview, compose_config, find_matches, logsave, ratio_resized,
    step_match, t, t_args,
};

impl App {
    /// The subviews of the selected element.
    pub fn subviews(&self) -> &'static [Subview] {
        Subview::for_kind(self.view().kind)
    }

    /// Subview shown for the kind of the current view.
    pub fn subview(&self) -> Subview {
        let kind = self.view().kind;
        let all = self.subviews();
        self.subviews.get(&kind).copied().filter(|s| all.contains(s)).unwrap_or(all[0])
    }

    /// What the panel should show now: the selected element in the chosen subview.
    pub fn wanted_detail(&self) -> Option<DetailKey> {
        // Hidden panel: nothing is wanted, so the background task stops and costs nothing.
        if !self.detail_visible {
            return None;
        }
        let sub = self.subview();
        let (kind, id) = (self.view().kind, self.selected_id()?);
        Some(DetailKey {
            kind,
            containers: self.merged_sources(kind, &id, sub),
            id,
            sub,
            timestamps: self.timestamps && sub.is_logs(),
        })
    }

    /// The containers (id, name) whose logs or processes a service or project view merges; none for the other views.
    /// The processes only come from running containers: `top` of a stopped one is refused.
    fn merged_sources(&self, kind: Kind, id: &str, sub: Subview) -> Vec<(String, String)> {
        if kind != Kind::Services || !matches!(sub, Subview::Logs | Subview::Processes | Subview::ProjectLogs) {
            return Vec::new();
        }
        let project_prefix = format!("{}/", id.split('/').next().unwrap_or(id));
        self.snapshot
            .containers
            .iter()
            .filter(|c| match (sub, c.service.as_deref()) {
                (_, None) => false,
                (Subview::ProjectLogs, Some(service)) => service.starts_with(&project_prefix),
                (_, Some(service)) => service == id,
            })
            .filter(|c| sub != Subview::Processes || c.running)
            .map(|c| (c.id.clone(), c.name.clone()))
            .collect()
    }

    /// Why Docker would refuse the live data (processes, statistics) of the container of `key`: the message key.
    /// The logs of a stopped container are still readable, so they are not blocked.
    pub(super) fn live_block(&self, key: &DetailKey) -> Option<&'static str> {
        if key.kind != Kind::Containers || !matches!(key.sub, Subview::Processes | Subview::Stats) {
            return None;
        }
        let container = self.snapshot.containers.iter().find(|c| c.id == key.id)?;
        match (container.running, container.paused) {
            (_, true) => Some("error-paused"),
            (false, _) if key.sub == Subview::Stats => Some("error-stopped-stats"),
            (false, _) => Some("error-stopped"),
            _ => None,
        }
    }

    /// Compares what the panel should show with what it shows. On a change the panel is reset (scroll too) and
    /// the main loop is told to restart the background task.
    pub fn take_detail_request(&mut self) -> Option<DetailRequest> {
        let wanted = self.wanted_detail();
        let blocked = wanted.as_ref().and_then(|k| self.live_block(k));
        if wanted == self.detail.key && blocked == self.detail.blocked {
            return None;
        }
        self.detail.blocked = blocked;
        if let (Some(_), Some(message)) = (&wanted, blocked) {
            // Do not ask Docker for what it would refuse: say why. The same key is reset only when it changed.
            self.detail.key.clone_from(&wanted);
            self.detail.scroll = Scroll::new(false);
            self.search = None;
            self.detail.content = Content::Text(vec![t(message)]);
            return Some(DetailRequest::Cancel);
        }
        let tail = wanted.as_ref().is_some_and(|k| k.sub.is_logs());
        let docker = wanted.as_ref().is_some_and(|k| k.sub.needs_docker());
        self.detail.key.clone_from(&wanted);
        self.detail.scroll = Scroll::new(tail);
        self.search = None;
        self.detail.content = match (&wanted, docker) {
            (Some(_), true) if tail => Content::Logs(self.new_log_buffer()),
            (Some(key), true) if key.sub == Subview::Stats => {
                Content::Stats(History::with_window(self.config.stats.history))
            }
            (Some(_), true) => Content::Loading,
            _ => Content::Empty,
        };
        Some(match wanted {
            Some(key) if docker => DetailRequest::Start(key),
            _ => DetailRequest::Cancel,
        })
    }

    /// Takes what a background task found. An answer for an element no longer shown is dropped. Returns whether
    /// the panel changed and needs a redraw: a sample equal to the last one draws the same values.
    pub fn on_detail(&mut self, key: &DetailKey, event: DetailEvent) -> bool {
        if self.detail.key.as_ref() != Some(key) {
            return false;
        }
        match event {
            DetailEvent::Text(lines) => {
                self.detail.content = Content::Text(lines);
                true
            }
            DetailEvent::Table { titles, rows } => {
                // Every refresh keeps the order and the selected row the user chose.
                match &mut self.detail.content {
                    Content::Table(table) => table.replace(titles, rows),
                    content => *content = Content::Table(DataTable::new(titles, rows)),
                }
                self.keep_row_visible();
                true
            }
            DetailEvent::Error(message) => {
                self.detail.content = Content::Error(message);
                true
            }
            DetailEvent::Sample(sample) => {
                if let Content::Stats(history) = &mut self.detail.content {
                    let before = history.last().cloned();
                    history.push(sample);
                    before.as_ref() != history.last()
                } else {
                    false
                }
            }
            DetailEvent::SourceLog { source, stderr, bytes } => {
                if let Content::Logs(buffer) = &mut self.detail.content {
                    buffer.push_source(&source, stderr, &bytes, key.timestamps);
                }
                true
            }
            DetailEvent::Log { stderr, bytes } => {
                if let Content::Logs(buffer) = &mut self.detail.content {
                    buffer.push(stderr, &bytes);
                }
                true
            }
        }
    }

    /// Lines of the subviews that come from the snapshot, not from Docker.
    pub fn local_lines(&self) -> Vec<String> {
        let Some(key) = &self.detail.key else { return Vec::new() };
        let containers = self.snapshot.containers_of(key.kind, &key.id);
        match key.sub {
            Subview::Containers => {
                // Docker's status text is English: show the translated icon and duration instead.
                containers.iter().map(|c| format!("{:<30} {}", c.name, crate::status::cell_text(c).0)).collect()
            }
            Subview::Config => {
                let lines = containers.first().map_or_default(|c| compose_config(&c.labels));
                if lines.is_empty() { vec![t("config-none")] } else { lines }
            }
            _ => Vec::new(),
        }
    }

    /// Number of lines of the content of the panel.
    pub fn detail_total(&self) -> usize {
        match &self.detail.content {
            Content::Text(lines) => lines.len(),
            Content::Table(table) => table.len(),
            Content::Logs(buffer) => buffer.len(),
            Content::Empty => self.local_lines().len(),
            Content::Loading | Content::Stats(_) | Content::Error(_) => 0,
        }
    }

    /// The table of the panel, when that is what it shows.
    pub fn data_table(&self) -> Option<&DataTable> {
        match &self.detail.content {
            Content::Table(table) => Some(table),
            _ => None,
        }
    }

    /// Scrolls the panel just enough to show the selected row of its table.
    pub(super) fn keep_row_visible(&mut self) {
        let Some(selected) = self.data_table().map(|t| t.selected) else { return };
        let (total, height) = (self.detail_total(), self.detail_height);
        let start = self.detail.scroll.position(total, height);
        if selected < start {
            self.detail.scroll.up(start - selected, total, height);
        } else if height > 0 && selected >= start + height {
            self.detail.scroll.down(selected + 1 - start - height, total, height);
        }
    }

    /// The keys that move the row of the table in the panel; `false` when the panel shows no table.
    pub(super) fn move_row(&mut self, delta: isize) -> bool {
        let Content::Table(table) = &mut self.detail.content else { return false };
        table.move_by(delta);
        self.keep_row_visible();
        true
    }

    /// Sorts the table of the panel by a column (`None` removes the order). `false` when there is no such table.
    pub(super) fn press_detail_column(&mut self, column: Option<usize>) -> bool {
        let Content::Table(table) = &mut self.detail.content else { return false };
        match column {
            Some(column) => table.press(column),
            None => table.remove_sort(),
        }
        self.keep_row_visible();
        true
    }

    /// A click on a row of the table in the panel: `position` is the index in the order shown.
    pub(super) fn select_detail_row(&mut self, position: usize) {
        if let Content::Table(table) = &mut self.detail.content {
            table.select(position);
        }
    }

    pub(super) fn scroll_detail(&mut self, lines: isize) {
        let (total, height) = (self.detail_total(), self.detail_height);
        let amount = lines.unsigned_abs();
        if lines < 0 {
            self.detail.scroll.up(amount, total, height);
        } else {
            self.detail.scroll.down(amount, total, height);
        }
        self.keep_paused_while_searching();
    }

    /// While a search is active the view does not follow the end of the logs: it would run away from the match.
    pub(super) fn keep_paused_while_searching(&mut self) {
        if self.search.is_some() {
            let (total, height) = (self.detail_total(), self.detail_height);
            self.detail.scroll.pause(total, height);
        }
    }

    pub fn logs_visible(&self) -> bool {
        self.detail_visible && self.logs_shown()
    }

    pub(super) fn logs_shown(&self) -> bool {
        matches!(self.detail.content, Content::Logs(_)) && self.subview().is_logs()
    }

    /// The matches of the current search in the lines held now (none without a search).
    pub fn search_matches(&self) -> Vec<Match> {
        match (&self.search, &self.detail.content) {
            (Some(search), Content::Logs(buffer)) => find_matches(buffer, &search.query, search.case_sensitive),
            _ => Vec::new(),
        }
    }

    /// Index of the current match, clamped because the matches change while logs arrive.
    pub fn search_current(&self, count: usize) -> usize {
        self.search.as_ref().map_or(0, |s| s.current).min(count.saturating_sub(1))
    }

    /// Centers the view on the current match.
    pub(super) fn show_current_match(&mut self) {
        let matches = self.search_matches();
        let (total, height) = (self.detail_total(), self.detail_height);
        match matches.get(self.search_current(matches.len())) {
            Some(m) => self.detail.scroll.center(m.line, total, height),
            None => self.detail.scroll.pause(total, height),
        }
    }

    /// Opens the search of the logs, or goes back to typing in the one that is there.
    pub(super) fn start_search(&mut self) {
        let case_sensitive = self.config.logs.search_case_sensitive;
        self.search.get_or_insert_with(|| LogSearch { case_sensitive, ..LogSearch::default() }).editing = true;
        self.show_current_match();
    }

    /// Jumps to the next or previous match, wrapping around.
    pub(super) fn step_search(&mut self, forward: bool) {
        let count = self.search_matches().len();
        if count == 0 {
            return;
        }
        let current = self.search_current(count);
        if let Some(search) = &mut self.search {
            search.current = step_match(current, count, forward);
        }
        self.show_current_match();
    }

    /// A new text starts from its first match.
    pub(super) fn query_changed(&mut self) {
        if let Some(search) = &mut self.search {
            search.current = 0;
        }
        self.show_current_match();
    }

    /// An empty log buffer with the time stamps and the stderr setting of the configuration.
    fn new_log_buffer(&self) -> LogBuffer {
        let mut buffer = LogBuffer::default().with_time(self.config.logs.time_format().0);
        buffer.set_hide_stderr(!self.config.logs.stderr);
        buffer
    }

    /// Shows or hides the stderr lines of the logs.
    pub(super) fn toggle_stderr(&mut self) {
        self.config.logs.stderr = !self.config.logs.stderr;
        let hide = !self.config.logs.stderr;
        if let Content::Logs(buffer) = &mut self.detail.content {
            buffer.set_hide_stderr(hide);
        }
        self.query_changed_keeping_place();
    }

    /// The search tells capitals apart or not from now on.
    pub(super) fn toggle_search_case(&mut self) {
        if let Some(search) = &mut self.search {
            search.case_sensitive = !search.case_sensitive;
            self.query_changed();
        }
    }

    /// The matches changed under the search: the current one is clamped, the view stays where it is.
    fn query_changed_keeping_place(&mut self) {
        let (total, height) = (self.detail_total(), self.detail_height);
        self.detail.scroll.pause(total, height);
        if self.detail.scroll.position(total, height) == total.saturating_sub(height) {
            self.detail.scroll.bottom(total, height);
        }
    }

    /// Width in characters of the widest line of the panel, which bounds the sideways scrolling.
    pub fn detail_widest(&self) -> usize {
        match &self.detail.content {
            Content::Text(lines) => lines.iter().map(|l| l.chars().count()).max().unwrap_or(0),
            Content::Logs(buffer) => buffer.widest(),
            Content::Empty => self.local_lines().iter().map(|l| l.chars().count()).max().unwrap_or(0),
            _ => 0,
        }
    }

    /// Moves the text of the panel sideways (negative to the left) by `columns`.
    pub(super) fn scroll_across(&mut self, columns: isize) {
        let widest = self.detail_widest();
        // Content that already fits the width has nowhere to go.
        if widest <= self.detail_width {
            self.detail.scroll.left(usize::MAX, widest);
            return;
        }
        if columns < 0 {
            self.detail.scroll.left(columns.unsigned_abs(), widest);
        } else {
            self.detail.scroll.right(columns.unsigned_abs(), widest);
        }
    }

    pub(super) fn page(&self) -> isize {
        self.detail_height.saturating_sub(1).max(1) as isize
    }

    /// Asks to save the logs now held by the panel. This is what the panel has (the last lines kept by the
    /// buffer, with time stamps if they are on), not a second request to Docker: it is what the user sees.
    pub(super) fn save_logs(&mut self) {
        let (kind, Some(id)) = (self.view().kind, self.selected_id()) else { return };
        match &self.detail.content {
            Content::Logs(buffer) if self.logs_shown() => {
                let lines = buffer.window(0, buffer.len());
                self.effects.push(Effect::SaveLogs(self.snapshot.label(kind, &id), logsave::format_lines(&lines)));
            }
            _ => self.action_error = Some(t("save-logs-none")),
        }
    }

    /// Shows where the logs were saved, or why they were not.
    pub fn on_logs_saved(&mut self, result: Result<std::path::PathBuf, String>) {
        match result {
            Ok(path) => {
                self.notice = Some(t_args("save-logs-done", &[("path", path.display().to_string().into())]));
                // The full path is long: keep it on screen through the next keys, which would clear it at once.
                self.notice_until = Some(Instant::now() + SAVED_NOTICE);
            }
            Err(why) => self.action_error = Some(t_args("save-logs-failed", &[("message", why.into())])),
        }
    }

    /// Makes the panel bigger (positive) or smaller by rows, within the limits.
    pub(super) fn resize_detail(&mut self, rows: i16) {
        self.detail_ratio = ratio_resized(self.hits.body.height, self.detail_ratio, rows);
        // Resizing a hidden panel shows it, so the key always does something visible.
        self.detail_visible = true;
    }

    pub(super) fn toggle_detail(&mut self) {
        self.detail_visible = !self.detail_visible;
        if !self.detail_visible {
            // There is nothing to scroll or search in.
            self.focus = false;
            self.search = None;
        }
    }

    /// What the footer needs to know to show only the keys that do something now.
    pub fn footer_context(&self) -> crate::help::FooterContext {
        crate::help::FooterContext {
            selection: self.selected_id().is_some(),
            focus: self.focus,
            panel: self.detail_visible,
            logs: self.logs_visible(),
            search: self.search.is_some(),
            stoppable: matches!(self.view().kind, Kind::Containers | Kind::Services),
            subviews: self.neighbour_subviews(),
        }
    }

    /// Titles of the previous and next subviews, for the footer.
    pub fn neighbour_subviews(&self) -> Option<(String, String)> {
        let (all, current) = (self.subviews(), self.subview());
        (all.len() > 1).then(|| (t(current.prev_in(all).title_key()), t(current.next_in(all).title_key())))
    }

    /// Shows the `index`-th subview of the current kind (keys 6-9); past the last one it does nothing.
    pub(super) fn select_subview(&mut self, index: usize) {
        if let Some(sub) = self.subviews().get(index).copied() {
            let kind = self.view().kind;
            self.subviews.insert(kind, sub);
        }
    }

    /// Moves to the next (`1`) or previous (`-1`) subview of the selected element, wrapping around.
    pub(super) fn step_subview(&mut self, step: isize) {
        let kind = self.view().kind;
        let next =
            if step < 0 { self.subview().prev_in(self.subviews()) } else { self.subview().next_in(self.subviews()) };
        self.subviews.insert(kind, next);
    }
}
