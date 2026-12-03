//! Detail panel of the selected element: which subviews each kind has, the log buffer and the scrolling.
//! No Docker client and no terminal here, so it is all testable.

use std::collections::{HashMap, VecDeque};

use crate::logfmt::TimeFormat;
use crate::model::{Kind, Sort};

/// Lines kept from a log stream; the oldest are dropped, so a chatty container cannot eat the memory.
pub const LOG_CAPACITY: usize = 5000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Subview {
    Inspect,
    Logs,
    /// CPU, memory, network and disk of a container, live.
    Stats,
    /// Processes running inside a container.
    Processes,
    History,
    Usage,
    /// Containers of a Compose service or attached to a network.
    Containers,
    /// Compose labels of a Compose service.
    Config,
    /// Logs of every container of a Compose project (all its services), merged by time.
    ProjectLogs,
}

impl Subview {
    /// The subviews of a kind; the first is the default one.
    pub fn for_kind(kind: Kind) -> &'static [Subview] {
        match kind {
            Kind::Containers => &[Subview::Inspect, Subview::Logs, Subview::Stats, Subview::Processes],
            Kind::Images => &[Subview::Inspect, Subview::History],
            Kind::Volumes => &[Subview::Inspect, Subview::Usage],
            Kind::Services => {
                &[Subview::Containers, Subview::Config, Subview::Logs, Subview::Processes, Subview::ProjectLogs]
            }
            Kind::Networks => &[Subview::Inspect, Subview::Containers],
        }
    }

    /// The next subview among `all`, wrapping around.
    pub fn next_in(self, all: &[Subview]) -> Subview {
        let index = all.iter().position(|s| *s == self).map_or(0, |i| i + 1);
        all[index % all.len()]
    }

    /// The previous subview among `all`, wrapping around.
    pub fn prev_in(self, all: &[Subview]) -> Subview {
        let index = all.iter().position(|s| *s == self).map_or(0, |i| i + all.len() - 1);
        all[index % all.len()]
    }

    pub fn title_key(self) -> &'static str {
        match self {
            Subview::Inspect => "sub-inspect",
            Subview::Logs => "sub-logs",
            Subview::Stats => "sub-stats",
            Subview::Processes => "sub-processes",
            Subview::History => "sub-history",
            Subview::Usage => "sub-usage",
            Subview::Containers => "sub-containers",
            Subview::Config => "sub-config",
            Subview::ProjectLogs => "sub-project-logs",
        }
    }

    /// Whether the content is a log stream (of a container, a service or a whole project).
    pub fn is_logs(self) -> bool {
        matches!(self, Subview::Logs | Subview::ProjectLogs)
    }

    /// Whether the content has to be asked to Docker (the others come from the snapshot).
    pub fn needs_docker(self) -> bool {
        !matches!(self, Subview::Containers | Subview::Config)
    }
}

/// What the panel shows: the same key means the same content, so a different key means restarting.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DetailKey {
    pub kind: Kind,
    pub id: String,
    pub sub: Subview,
    /// Only meaningful for logs.
    pub timestamps: bool,
    /// Id and name of the containers a service or project view reads (empty for the other kinds). They are part of
    /// the key, so a container that appears or goes away restarts the streams.
    pub containers: Vec<(String, String)>,
}

/// Cuts a byte stream into lines. A line can arrive split between chunks and a chunk can carry several
/// lines, so the unfinished tail is kept until its newline arrives. It works on bytes, so a UTF-8 character
/// split between two chunks is decoded whole once the line is complete.
#[derive(Debug, Default)]
pub struct LineSplitter {
    pending: Vec<u8>,
}

impl LineSplitter {
    pub fn push(&mut self, chunk: &[u8]) -> Vec<String> {
        let mut lines = Vec::new();
        for byte in chunk {
            if *byte == b'\n' {
                lines.push(decode(&std::mem::take(&mut self.pending)));
            } else {
                self.pending.push(*byte);
            }
        }
        lines
    }
}

fn decode(line: &[u8]) -> String {
    let line = line.strip_suffix(b"\r").unwrap_or(line);
    String::from_utf8_lossy(line).into_owned()
}

/// Where the `Z` of a Docker timestamp prefix (`2026-12-02T10:11:12.123456789Z `) is, when `text` starts with exactly
/// that shape (followed by a space or by nothing).
fn timestamp_end(text: &str) -> Option<usize> {
    let b = text.as_bytes();
    let digit = |i: usize| b.get(i).is_some_and(u8::is_ascii_digit);
    let fixed = [(4, b'-'), (7, b'-'), (10, b'T'), (13, b':'), (16, b':')];
    let shaped = (0..19).all(|i| fixed.iter().find(|f| f.0 == i).map_or(digit(i), |f| b[i] == f.1));
    if b.len() < 20 || !shaped {
        return None;
    }
    let mut end = 19;
    if b[end] == b'.' {
        end += 1;
        while digit(end) {
            end += 1;
        }
    }
    (b.get(end) == Some(&b'Z') && b.get(end + 1).is_none_or(|c| *c == b' ')).then_some(end)
}

/// Docker prefixes lines with `2026-12-02T10:11:12.123456789Z `; shows it in the zone and format of `time` (by default
/// `2026-12-02 10:11:12 `: no fraction, no zone). Lines that do not start with exactly that shape are left alone.
pub fn short_timestamp(text: String, time: &TimeFormat) -> String {
    let Some(end) = timestamp_end(&text) else { return text };
    match time.render(&text[..end]) {
        Some(shown) => format!("{shown}{}", &text[end + 1..]),
        None => text,
    }
}

/// The sortable key of the Docker timestamp that starts a line (always nine fraction digits, since Docker drops the
/// trailing zeros) and the rest of the line after it; `None` when the line has no timestamp.
pub fn timestamp_key(text: &str) -> Option<(String, &str)> {
    let end = timestamp_end(text)?;
    let fraction = text.get(20..end).unwrap_or("");
    let key = format!("{}.{:0<9}", &text[..19], &fraction[..fraction.len().min(9)]);
    Some((key, text[end + 1..].strip_prefix(' ').unwrap_or(&text[end + 1..])))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogLine {
    pub stderr: bool,
    pub text: String,
}

/// The last `capacity` complete lines of a container, with stdout and stderr told apart.
#[derive(Debug)]
pub struct LogBuffer {
    lines: VecDeque<LogLine>,
    capacity: usize,
    stdout: LineSplitter,
    stderr: LineSplitter,
    /// Sort key of each line, in step with `lines`; only kept by `push_source` (merged logs).
    keys: VecDeque<String>,
    sources: HashMap<String, SourceState>,
    /// Zone and format of the time stamps shown.
    time: TimeFormat,
    /// Whether the stderr lines are left out of what is shown, counted and searched (they are still kept).
    hide_stderr: bool,
}

/// What a merged log remembers of each of its sources (containers).
#[derive(Debug, Default)]
struct SourceState {
    stdout: LineSplitter,
    stderr: LineSplitter,
    /// The key of its last line: a line without a timestamp stays right after the one before it.
    last_key: String,
}

impl Default for LogBuffer {
    fn default() -> Self {
        Self::with_capacity(LOG_CAPACITY)
    }
}

impl LogBuffer {
    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            lines: VecDeque::new(),
            capacity,
            stdout: LineSplitter::default(),
            stderr: LineSplitter::default(),
            keys: VecDeque::new(),
            sources: HashMap::new(),
            time: TimeFormat::default(),
            hide_stderr: false,
        }
    }

    /// The buffer with the time stamps shown in this zone and format.
    pub fn with_time(mut self, time: TimeFormat) -> Self {
        self.time = time;
        self
    }

    /// Hides or shows the stderr lines; the ones already held come back when shown again.
    pub fn set_hide_stderr(&mut self, hide: bool) {
        self.hide_stderr = hide;
    }

    /// The lines that are shown: all of them, or only stdout without stderr.
    fn visible(&self) -> impl Iterator<Item = &LogLine> {
        self.lines.iter().filter(|l| !(self.hide_stderr && l.stderr))
    }

    /// The width in characters of the longest line shown.
    pub fn widest(&self) -> usize {
        self.visible().map(|l| l.text.chars().count()).max().unwrap_or(0)
    }

    /// Adds a chunk of one of the two streams. Each stream has its own unfinished line.
    pub fn push(&mut self, stderr: bool, chunk: &[u8]) {
        let splitter = if stderr { &mut self.stderr } else { &mut self.stdout };
        for text in splitter.push(chunk) {
            if self.lines.len() == self.capacity {
                self.lines.pop_front();
            }
            self.lines.push_back(LogLine { stderr, text: short_timestamp(text, &self.time) });
        }
    }

    /// Adds a chunk of one container to a merged log: each complete line goes to its place by time (after the lines
    /// with the same time, so equal times keep their arrival order) and is shown as `name | line`. A source that
    /// stops sending (the container is gone) leaves its lines where they are and blocks nobody. Without
    /// `show_timestamps` the Docker time is used for the order but not shown. Use it for a buffer of its own: it
    /// does not mix with `push`.
    pub fn push_source(&mut self, source: &str, stderr: bool, chunk: &[u8], show_timestamps: bool) {
        let state = self.sources.entry(source.to_owned()).or_default();
        let splitter = if stderr { &mut state.stderr } else { &mut state.stdout };
        for text in splitter.push(chunk) {
            let (key, shown) = match timestamp_key(&text) {
                Some((key, rest)) => {
                    let shown =
                        if show_timestamps { short_timestamp(text.clone(), &self.time) } else { rest.to_owned() };
                    (key, shown)
                }
                None => (state.last_key.clone(), text),
            };
            state.last_key.clone_from(&key);
            let at = self.keys.partition_point(|k| *k <= key);
            self.keys.insert(at, key);
            self.lines.insert(at, LogLine { stderr, text: format!("{source} | {shown}") });
            if self.lines.len() > self.capacity {
                self.lines.pop_front();
                self.keys.pop_front();
            }
        }
    }

    /// Number of lines shown.
    pub fn len(&self) -> usize {
        self.visible().count()
    }

    /// The lines shown from `start`, at most `count` of them.
    pub fn window(&self, start: usize, count: usize) -> Vec<LogLine> {
        self.visible().skip(start).take(count).cloned().collect()
    }
}

/// Vertical scrolling. With `tail` (logs) it can follow the end: it is switched off by scrolling up and on
/// again by reaching the bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scroll {
    offset: usize,
    tail: bool,
    pub follow: bool,
    /// First visible column (characters skipped at the left of every line).
    across: usize,
}

impl Scroll {
    pub fn new(tail: bool) -> Self {
        Self { offset: 0, tail, follow: tail, across: 0 }
    }

    fn max(total: usize, height: usize) -> usize {
        total.saturating_sub(height)
    }

    /// First visible line.
    pub fn position(&self, total: usize, height: usize) -> usize {
        let max = Self::max(total, height);
        if self.follow { max } else { self.offset.min(max) }
    }

    pub fn up(&mut self, lines: usize, total: usize, height: usize) {
        self.offset = self.position(total, height).saturating_sub(lines);
        self.follow = false;
    }

    pub fn down(&mut self, lines: usize, total: usize, height: usize) {
        let max = Self::max(total, height);
        self.offset = (self.position(total, height) + lines).min(max);
        self.follow = self.tail && self.offset == max;
    }

    pub fn top(&mut self) {
        self.offset = 0;
        self.follow = false;
    }

    pub fn bottom(&mut self, total: usize, height: usize) {
        self.offset = Self::max(total, height);
        self.follow = self.tail;
    }

    /// Columns skipped at the left, never past the last character of the widest line.
    pub fn column(&self, widest: usize) -> usize {
        self.across.min(widest.saturating_sub(1))
    }

    /// Moves the view `columns` to the left, down to the first column.
    pub fn left(&mut self, columns: usize, widest: usize) {
        self.across = self.column(widest).saturating_sub(columns);
    }

    /// Moves the view `columns` to the right, up to the last character of the widest line.
    pub fn right(&mut self, columns: usize, widest: usize) {
        self.across = (self.column(widest) + columns).min(widest.saturating_sub(1));
    }

    /// Puts `line` in the middle of the view and stops following, so new lines do not move it away.
    pub fn center(&mut self, line: usize, total: usize, height: usize) {
        self.offset = line.saturating_sub(height / 2).min(Self::max(total, height));
        self.follow = false;
    }

    /// Stops following but stays where the view is now.
    pub fn pause(&mut self, total: usize, height: usize) {
        self.offset = self.position(total, height);
        self.follow = false;
    }
}

/// A match of a search: the line and the byte range inside its text (always on character boundaries).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Match {
    pub line: usize,
    pub start: usize,
    pub end: usize,
}

/// Every non-overlapping occurrence of `query` in the lines shown by the buffer. An empty query finds nothing.
/// Without `case_sensitive` it compares character by character after lowercasing, and the ranges are still
/// the ones of the original text, even when lowercasing changes the byte length of a character.
pub fn find_matches(buffer: &LogBuffer, query: &str, case_sensitive: bool) -> Vec<Match> {
    if query.is_empty() {
        return Vec::new();
    }
    let fold = |c: char| -> Vec<char> { if case_sensitive { vec![c] } else { c.to_lowercase().collect() } };
    let needle: Vec<char> = query.chars().flat_map(fold).collect();
    let mut found = Vec::new();
    for (line, entry) in buffer.visible().enumerate() {
        // Each folded character remembers the original character it came from.
        let mut hay: Vec<(char, usize, usize)> = Vec::new();
        for (start, c) in entry.text.char_indices() {
            let end = start + c.len_utf8();
            hay.extend(fold(c).into_iter().map(|f| (f, start, end)));
        }
        let mut i = 0;
        while i + needle.len() <= hay.len() {
            let window = &hay[i..i + needle.len()];
            let starts_whole = i == 0 || hay[i - 1].1 != hay[i].1;
            let ends_whole = i + needle.len() == hay.len() || hay[i + needle.len()].1 != window[needle.len() - 1].1;
            if starts_whole && ends_whole && window.iter().map(|h| h.0).eq(needle.iter().copied()) {
                found.push(Match { line, start: window[0].1, end: window[needle.len() - 1].2 });
                i += needle.len();
            } else {
                i += 1;
            }
        }
    }
    found
}

/// The next or previous match index, wrapping around. `count` must not be zero.
pub fn step_match(current: usize, count: usize, forward: bool) -> usize {
    if forward { (current + 1) % count } else { (current + count - 1) % count }
}

/// A search typed over the logs. `current` is the index in the matches, which are recomputed from the buffer.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogSearch {
    pub query: String,
    /// Whether the keys are being typed into the query.
    pub editing: bool,
    pub current: usize,
    /// Whether capitals must match too.
    pub case_sensitive: bool,
}

/// A table in the detail panel (processes, image layers): the rows as Docker gave them, shown in the order the user
/// chose, with a selected row. Pure, so the sorting and the selection are tested without a terminal.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DataTable {
    pub titles: Vec<String>,
    rows: Vec<Vec<String>>,
    /// Indexes into `rows`, in display order.
    order: Vec<usize>,
    pub sort: Option<Sort>,
    /// Position in `order`.
    pub selected: usize,
}

/// A cell read as a number: `12`, `0.5` or a size such as `142MB`, so 9 sorts before 10 and 2 kB before 1 MB.
fn parse_number(cell: &str) -> Option<f64> {
    let cell = cell.trim();
    let end = cell.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(cell.len());
    let (number, unit) = (&cell[..end], cell[end..].trim());
    let factor = match unit {
        "" | "B" => 1.0,
        "kB" => 1e3,
        "MB" => 1e6,
        "GB" => 1e9,
        "TB" => 1e12,
        "PB" => 1e15,
        _ => return None,
    };
    number.parse::<f64>().ok().map(|n| n * factor)
}

impl DataTable {
    pub fn new(titles: Vec<String>, rows: Vec<Vec<String>>) -> Self {
        let mut table = Self { titles, rows, ..Self::default() };
        table.reorder();
        table
    }

    /// Takes fresh data (the processes are asked again every few seconds) keeping the sort, and the selected row if
    /// it is still there (told by its first cell, the PID), else the same position.
    pub fn replace(&mut self, titles: Vec<String>, rows: Vec<Vec<String>>) {
        let key = self.selected_row().and_then(|r| r.first().cloned());
        self.titles = titles;
        self.rows = rows;
        self.reorder();
        let found = key.and_then(|k| self.rows().position(|r| r.first() == Some(&k)));
        self.selected = found.unwrap_or(self.selected).min(self.len().saturating_sub(1));
    }

    fn reorder(&mut self) {
        self.order = (0..self.rows.len()).collect();
        let Some(sort) = self.sort.filter(|s| s.column < self.titles.len()) else { return };
        let cell = |i: usize| self.rows[i].get(sort.column).map_or("", String::as_str);
        // A column is numeric only when every cell is, so the order stays consistent.
        let numeric = self.order.iter().all(|&i| parse_number(cell(i)).is_some());
        self.order.sort_by(|&a, &b| {
            let ordering = if numeric {
                let (a, b) = (parse_number(cell(a)).unwrap_or(0.0), parse_number(cell(b)).unwrap_or(0.0));
                a.total_cmp(&b)
            } else {
                cell(a).to_lowercase().cmp(&cell(b).to_lowercase())
            };
            if sort.descending { ordering.reverse() } else { ordering }
        });
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    /// The rows in display order.
    pub fn rows(&self) -> impl Iterator<Item = &[String]> {
        self.order.iter().map(|&i| self.rows[i].as_slice())
    }

    pub fn selected_row(&self) -> Option<&[String]> {
        self.order.get(self.selected).map(|&i| self.rows[i].as_slice())
    }

    /// Pressing a header: ascending, then descending, then the order Docker gave. The selected row stays selected.
    pub fn press(&mut self, column: usize) {
        if column >= self.titles.len() {
            return;
        }
        let key = self.order.get(self.selected).copied();
        self.sort = Sort::press(self.sort, column);
        self.reorder();
        if let Some(key) = key {
            self.selected = self.order.iter().position(|&i| i == key).unwrap_or(0);
        }
    }

    pub fn remove_sort(&mut self) {
        let key = self.order.get(self.selected).copied();
        self.sort = None;
        self.reorder();
        if let Some(key) = key {
            self.selected = self.order.iter().position(|&i| i == key).unwrap_or(0);
        }
    }

    pub fn select(&mut self, position: usize) {
        self.selected = position.min(self.len().saturating_sub(1));
    }

    pub fn move_by(&mut self, delta: isize) {
        self.select(self.selected.saturating_add_signed(delta));
    }
}

/// The Compose labels of a service, `key=value` and sorted, hiding the ones that are not about them.
pub fn compose_config(labels: &std::collections::BTreeMap<String, String>) -> Vec<String> {
    labels.iter().filter(|(k, _)| k.starts_with("com.docker.compose.")).map(|(k, v)| format!("{k}={v}")).collect()
}

/// Column titles and rows of a process table.
pub type ProcessGrid = (Vec<String>, Vec<Vec<String>>);

/// The processes of several containers as one table: the container first, then the columns of the first container
/// that has any (they are the same `ps` columns for all). Containers without processes add no rows.
pub fn group_processes(container_title: String, parts: Vec<(String, ProcessGrid)>) -> ProcessGrid {
    let Some(titles) = parts.iter().map(|(_, (titles, _))| titles).find(|t| !t.is_empty()) else {
        return (Vec::new(), Vec::new());
    };
    let titles = std::iter::once(container_title).chain(titles.iter().cloned()).collect();
    let rows = parts
        .into_iter()
        .flat_map(|(name, (_, rows))| {
            rows.into_iter().map(move |row| std::iter::once(name.clone()).chain(row).collect())
        })
        .collect();
    (titles, rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(buffer: &LogBuffer) -> Vec<String> {
        buffer.window(0, usize::MAX).into_iter().map(|l| l.text).collect()
    }

    #[test]
    fn a_line_split_between_chunks_is_joined() {
        let mut splitter = LineSplitter::default();
        assert!(splitter.push(b"hel").is_empty());
        assert_eq!(splitter.push(b"lo\nwor"), ["hello"]);
        assert_eq!(splitter.push(b"ld\n"), ["world"]);
    }

    #[test]
    fn a_chunk_with_several_lines_gives_all_of_them() {
        let mut splitter = LineSplitter::default();
        assert_eq!(splitter.push(b"a\r\nb\n\nc"), ["a", "b", ""]);
        assert_eq!(splitter.push(b"\n"), ["c"]);
    }

    #[test]
    fn a_chunk_without_final_newline_waits() {
        let mut splitter = LineSplitter::default();
        assert!(splitter.push(b"no newline yet").is_empty());
    }

    #[test]
    fn utf8_split_between_chunks_is_decoded_whole() {
        let bytes = "cafè ☕\n".as_bytes();
        // Cut inside the three bytes of the coffee cup.
        let cut = bytes.len() - 3;
        let mut splitter = LineSplitter::default();
        assert!(splitter.push(&bytes[..cut]).is_empty());
        assert_eq!(splitter.push(&bytes[cut..]), ["cafè ☕"]);
    }

    #[test]
    fn stdout_and_stderr_keep_their_own_unfinished_line() {
        let mut buffer = LogBuffer::with_capacity(10);
        buffer.push(false, b"out ");
        buffer.push(true, b"err\n");
        buffer.push(false, b"line\n");
        assert_eq!(
            buffer.window(0, 10),
            [LogLine { stderr: true, text: "err".into() }, LogLine { stderr: false, text: "out line".into() },]
        );
    }

    #[test]
    fn the_buffer_drops_the_oldest_lines() {
        let mut buffer = LogBuffer::with_capacity(3);
        buffer.push(false, b"1\n2\n3\n4\n5\n");
        assert_eq!(texts(&buffer), ["3", "4", "5"]);
        assert_eq!(buffer.len(), 3);
        assert_eq!(buffer.window(1, 1)[0].text, "4");
    }

    #[test]
    fn scrolling_up_stops_following_and_reaching_the_bottom_resumes() {
        let mut scroll = Scroll::new(true);
        assert_eq!(scroll.position(100, 10), 90);
        scroll.up(5, 100, 10);
        assert!(!scroll.follow);
        assert_eq!(scroll.position(120, 10), 85); // new lines do not move the view
        scroll.down(10, 120, 10);
        assert_eq!(scroll.position(120, 10), 95);
        assert!(!scroll.follow);
        scroll.down(1000, 120, 10);
        assert!(scroll.follow);
        assert_eq!(scroll.position(130, 10), 120);
    }

    #[test]
    fn scroll_is_clamped_and_inspect_never_follows() {
        let mut scroll = Scroll::new(false);
        assert_eq!(scroll.position(5, 10), 0);
        scroll.down(50, 30, 10);
        assert_eq!(scroll.position(30, 10), 20);
        assert!(!scroll.follow);
        scroll.up(3, 30, 10);
        assert_eq!(scroll.position(30, 10), 17);
        scroll.top();
        assert_eq!(scroll.position(30, 10), 0);
        scroll.bottom(30, 10);
        assert_eq!(scroll.position(30, 10), 20);
        assert!(!scroll.follow);
        assert_eq!(scroll.position(8, 10), 0); // the content shrank
    }

    #[test]
    fn timestamps_are_shortened() {
        let s = |t: &str| short_timestamp(t.to_owned(), &TimeFormat::default());
        assert_eq!(s("2026-12-02T10:11:12.123456789Z hello"), "2026-12-02 10:11:12 hello");
        assert_eq!(s("2026-12-02T10:11:12Z hello"), "2026-12-02 10:11:12 hello");
        assert_eq!(s("2026-12-02T10:11:12.5Z"), "2026-12-02 10:11:12");
        assert_eq!(s("plain line"), "plain line");
        assert_eq!(s("2026-12-02T10:11:12+01:00 x"), "2026-12-02T10:11:12+01:00 x");
        let mut buffer = LogBuffer::with_capacity(5);
        buffer.push(false, b"2026-12-02T10:11:12.123Z hi\n");
        assert_eq!(buffer.window(0, 1)[0].text, "2026-12-02 10:11:12 hi");
    }

    #[test]
    fn timestamps_use_the_zone_and_the_format() {
        let time = TimeFormat::resolve(Some("Europe/Madrid"), "%d/%m %H:%M", None).0;
        assert_eq!(short_timestamp("2026-07-01T10:00:00.5Z hi".into(), &time), "01/07 12:00 hi");
        assert_eq!(short_timestamp("2026-12-02T10:00:00Z".into(), &time), "02/12 11:00");
        let mut buffer = LogBuffer::with_capacity(5).with_time(time);
        buffer.push(false, b"2026-12-02T10:00:00Z x\n");
        assert_eq!(buffer.window(0, 1)[0].text, "02/12 11:00 x");
    }

    #[test]
    fn stderr_lines_can_be_left_out_and_come_back() {
        let mut buffer = LogBuffer::with_capacity(10);
        buffer.push(false, b"a\n");
        buffer.push(true, b"b\n");
        buffer.push(false, b"c\n");
        buffer.set_hide_stderr(true);
        assert_eq!((buffer.len(), texts_of(&buffer)), (2, vec!["a".to_owned(), "c".to_owned()]));
        // Matches are numbered over the lines shown, like the window.
        assert_eq!(find_matches(&buffer, "c", false), [at(1, 0, 1)]);
        assert!(find_matches(&buffer, "b", false).is_empty());
        buffer.set_hide_stderr(false);
        assert_eq!(buffer.len(), 3);
        assert_eq!(find_matches(&buffer, "c", false), [at(2, 0, 1)]);
    }

    fn texts_of(buffer: &LogBuffer) -> Vec<String> {
        buffer.window(0, 99).into_iter().map(|l| l.text).collect()
    }

    #[test]
    fn case_sensitive_search_tells_capitals_apart() {
        let buffer = buffer_of(&["Error error"]);
        assert_eq!(find_matches(&buffer, "error", false).len(), 2);
        assert_eq!(find_matches(&buffer, "error", true), [at(0, 6, 11)]);
        assert_eq!(find_matches(&buffer, "Error", true), [at(0, 0, 5)]);
    }

    #[test]
    fn sideways_scrolling_is_bounded_by_the_widest_line() {
        let mut scroll = Scroll::new(true);
        assert_eq!(scroll.column(30), 0);
        scroll.right(10, 30);
        assert_eq!(scroll.column(30), 10);
        scroll.right(100, 30);
        assert_eq!(scroll.column(30), 29);
        scroll.left(5, 30);
        assert_eq!(scroll.column(30), 24);
        scroll.left(100, 30);
        assert_eq!(scroll.column(30), 0);
        // The content got narrower: the view comes back with it, and nothing is wider than nothing.
        scroll.right(20, 30);
        assert_eq!(scroll.column(10), 9);
        scroll.right(5, 0);
        assert_eq!(scroll.column(0), 0);
        // Scrolling sideways does not touch the vertical position.
        assert!(scroll.follow);
    }

    #[test]
    fn bottom_resumes_following_logs() {
        let mut scroll = Scroll::new(true);
        scroll.top();
        scroll.bottom(50, 10);
        assert!(scroll.follow);
    }

    fn buffer_of(lines: &[&str]) -> LogBuffer {
        let mut buffer = LogBuffer::with_capacity(100);
        for line in lines {
            buffer.push(false, format!("{line}\n").as_bytes());
        }
        buffer
    }

    fn at(line: usize, start: usize, end: usize) -> Match {
        Match { line, start, end }
    }

    #[test]
    fn an_empty_query_or_no_hits_find_nothing() {
        let buffer = buffer_of(&["all fine", "still fine"]);
        assert!(find_matches(&buffer, "", false).is_empty());
        assert!(find_matches(&buffer, "error", false).is_empty());
        assert!(find_matches(&LogBuffer::default(), "x", false).is_empty());
    }

    #[test]
    fn several_matches_per_line_do_not_overlap() {
        let buffer = buffer_of(&["Error: error ERROR", "none", "aaaa"]);
        assert_eq!(find_matches(&buffer, "error", false), [at(0, 0, 5), at(0, 7, 12), at(0, 13, 18)]);
        assert_eq!(find_matches(&buffer, "error", true), [at(0, 7, 12)]);
        assert_eq!(find_matches(&buffer, "aa", false), [at(2, 0, 2), at(2, 2, 4)]);
    }

    #[test]
    fn ranges_are_on_utf8_character_boundaries() {
        let buffer = buffer_of(&["cafè ☕ CAFÈ"]);
        let line = &buffer.lines[0].text;
        let found = find_matches(&buffer, "è", false);
        assert_eq!(found, [at(0, 3, 5), at(0, 13, 15)]);
        assert!(found.iter().all(|m| line.is_char_boundary(m.start) && line.is_char_boundary(m.end)));
        assert_eq!(&line[found[1].start..found[1].end], "È");
        assert_eq!(find_matches(&buffer, "☕", true), [at(0, 6, 9)]);
        // Lowercasing İ gives two characters; a match cannot start or end in the middle of the original one.
        let odd = buffer_of(&["İx"]);
        assert_eq!(find_matches(&odd, "i̇x", false), [at(0, 0, 3)]);
        assert!(find_matches(&odd, "\u{307}x", false).is_empty());
    }

    #[test]
    fn matches_are_recomputed_when_the_buffer_rotates() {
        let mut buffer = LogBuffer::with_capacity(2);
        buffer.push(false, b"err 1\nok\n");
        assert_eq!(find_matches(&buffer, "err", false), [at(0, 0, 3)]);
        buffer.push(false, b"err 2\n");
        assert_eq!(find_matches(&buffer, "err", false), [at(1, 0, 3)]);
        buffer.push(false, b"fine\nfine\n");
        assert!(find_matches(&buffer, "err", false).is_empty());
    }

    #[test]
    fn stepping_is_circular() {
        assert_eq!(step_match(0, 3, true), 1);
        assert_eq!(step_match(2, 3, true), 0);
        assert_eq!(step_match(0, 3, false), 2);
        assert_eq!(step_match(1, 3, false), 0);
        assert_eq!(step_match(0, 1, true), 0);
        assert_eq!(step_match(0, 1, false), 0);
    }

    #[test]
    fn scroll_centers_a_line_and_stops_following() {
        let mut scroll = Scroll::new(true);
        scroll.center(50, 100, 10);
        assert_eq!(scroll.position(100, 10), 45);
        assert!(!scroll.follow);
        scroll.center(1, 100, 10);
        assert_eq!(scroll.position(100, 10), 0);
        scroll.center(99, 100, 10);
        assert_eq!(scroll.position(100, 10), 90);
        assert!(!scroll.follow);
        assert_eq!(scroll.position(130, 10), 90); // new lines do not move it
    }

    #[test]
    fn pausing_keeps_the_view_where_it_is() {
        let mut scroll = Scroll::new(true);
        scroll.pause(100, 10);
        assert!(!scroll.follow);
        assert_eq!(scroll.position(120, 10), 90);
    }

    #[test]
    fn subviews_depend_on_the_kind_and_cycle() {
        use Subview::*;
        assert_eq!(Subview::for_kind(Kind::Containers), [Inspect, Logs, Stats, Processes]);
        assert_eq!(Subview::for_kind(Kind::Images), [Inspect, History]);
        assert_eq!(Subview::for_kind(Kind::Volumes), [Inspect, Usage]);
        assert_eq!(Subview::for_kind(Kind::Services), [Containers, Config, Logs, Processes, ProjectLogs]);
        assert_eq!(Subview::for_kind(Kind::Networks), [Inspect, Containers]);
        assert_eq!(Inspect.next_in(Subview::for_kind(Kind::Containers)), Logs);
        assert_eq!(Logs.next_in(Subview::for_kind(Kind::Containers)), Stats);
        assert_eq!(Processes.next_in(Subview::for_kind(Kind::Containers)), Inspect);
        assert_eq!(Config.next_in(Subview::for_kind(Kind::Services)), Logs);
        assert_eq!(ProjectLogs.next_in(Subview::for_kind(Kind::Services)), Containers);
        assert_eq!(Containers.prev_in(Subview::for_kind(Kind::Services)), ProjectLogs);
        assert!(Logs.is_logs() && ProjectLogs.is_logs() && !Processes.is_logs());
        assert!(ProjectLogs.needs_docker());
        // A subview that does not belong to the kind restarts from the first one.
        assert_eq!(Logs.next_in(Subview::for_kind(Kind::Images)), Inspect);
        assert!(Logs.needs_docker() && !Config.needs_docker());
    }

    fn grid(rows: &[&[&str]]) -> DataTable {
        let cells = |r: &[&str]| r.iter().map(|c| (*c).to_owned()).collect::<Vec<_>>();
        DataTable::new(cells(&["PID", "USER", "SIZE"]), rows.iter().map(|r| cells(r)).collect())
    }

    fn column(table: &DataTable, i: usize) -> Vec<String> {
        table.rows().map(|r| r[i].clone()).collect()
    }

    #[test]
    fn a_table_sorts_numbers_as_numbers_and_flips_then_resets() {
        let mut table = grid(&[&["10", "b", "2MB"], &["9", "A", "900kB"], &["100", "c", "1.5GB"]]);
        assert_eq!(column(&table, 0), ["10", "9", "100"]);
        table.press(0);
        assert_eq!(column(&table, 0), ["9", "10", "100"]);
        table.press(0);
        assert_eq!(column(&table, 0), ["100", "10", "9"]);
        table.press(0);
        assert_eq!(column(&table, 0), ["10", "9", "100"]);
        table.press(1); // text, without case
        assert_eq!(column(&table, 1), ["A", "b", "c"]);
        table.press(2); // sizes with units
        assert_eq!(column(&table, 2), ["900kB", "2MB", "1.5GB"]);
        table.press(9); // a column that does not exist does nothing
        assert_eq!(table.sort, Some(Sort { column: 2, descending: false }));
        table.remove_sort();
        assert_eq!(column(&table, 0), ["10", "9", "100"]);
    }

    #[test]
    fn sorting_keeps_the_selected_row_and_refreshing_keeps_sort_and_selection() {
        let mut table = grid(&[&["10", "b", "1"], &["9", "a", "2"], &["100", "c", "3"]]);
        table.select(1); // pid 9
        table.press(0);
        assert_eq!(table.selected_row().map(|r| r[0].as_str()), Some("9"));
        assert_eq!(table.selected, 0);
        let titles = table.titles.clone();
        let row = |p: &str| vec![p.to_owned(), "x".into(), "1".into()];
        table.replace(titles.clone(), vec![row("100"), row("7"), row("9")]);
        assert_eq!(column(&table, 0), ["7", "9", "100"]);
        assert_eq!(table.selected_row().map(|r| r[0].as_str()), Some("9"));
        // The selected process is gone: the position stays, clamped.
        table.replace(titles, vec![row("5")]);
        assert_eq!(table.selected, 0);
        table.replace(vec![], vec![]);
        assert!(table.selected_row().is_none());
    }

    #[test]
    fn the_selection_moves_within_the_rows() {
        let mut table = grid(&[&["1", "a", "1"], &["2", "b", "2"]]);
        table.move_by(-1);
        assert_eq!(table.selected, 0);
        table.move_by(5);
        assert_eq!(table.selected, 1);
        table.select(9);
        assert_eq!(table.selected, 1);
        let mut empty = DataTable::default();
        empty.move_by(1);
        assert_eq!(empty.selected, 0);
    }

    #[test]
    fn config_only_keeps_compose_labels() {
        let labels = [("b.other", "x"), ("com.docker.compose.service", "web"), ("com.docker.compose.project", "shop")]
            .into_iter()
            .map(|(k, v)| (k.to_owned(), v.to_owned()))
            .collect();
        assert_eq!(compose_config(&labels), ["com.docker.compose.project=shop", "com.docker.compose.service=web"]);
    }

    fn merged(show: bool, parts: &[(&str, &str)]) -> Vec<String> {
        let mut buffer = LogBuffer::with_capacity(100);
        for (source, chunk) in parts {
            buffer.push_source(source, false, chunk.as_bytes(), show);
        }
        texts(&buffer)
    }

    #[test]
    fn timestamp_keys_sort_by_time_whatever_the_fraction_length() {
        let key = |t: &str| timestamp_key(t).map(|(k, _)| k);
        assert_eq!(key("2026-12-02T10:11:12Z x").as_deref(), Some("2026-12-02T10:11:12.000000000"));
        assert_eq!(key("2026-12-02T10:11:12.5Z x").as_deref(), Some("2026-12-02T10:11:12.500000000"));
        assert!(key("2026-12-02T10:11:12.5Z x") < key("2026-12-02T10:11:12.51Z x"));
        assert!(key("2026-12-02T10:11:12.9Z") < key("2026-12-02T10:11:13Z"));
        assert_eq!(timestamp_key("2026-12-02T10:11:12.5Z the rest").map(|(_, r)| r), Some("the rest"));
        assert!(timestamp_key("plain").is_none() && timestamp_key("2026-12-02T10:11:12+01:00 x").is_none());
    }

    #[test]
    fn merged_lines_are_ordered_by_time_with_the_container_name() {
        let lines = merged(
            true,
            &[
                ("web", "2026-12-02T10:00:03Z third\n2026-12-02T10:00:01Z first\n"),
                ("db", "2026-12-02T10:00:02.5Z second\n"),
                ("db", "2026-12-02T10:00:04Z fourth\n"),
            ],
        );
        assert_eq!(
            lines,
            [
                "web | 2026-12-02 10:00:01 first",
                "db | 2026-12-02 10:00:02 second",
                "web | 2026-12-02 10:00:03 third",
                "db | 2026-12-02 10:00:04 fourth",
            ]
        );
    }

    #[test]
    fn merged_lines_can_hide_the_time_and_equal_times_keep_arrival_order() {
        let lines = merged(false, &[("a", "2026-12-02T10:00:00Z one\n"), ("b", "2026-12-02T10:00:00Z two\n")]);
        assert_eq!(lines, ["a | one", "b | two"]);
    }

    #[test]
    fn a_merged_line_without_time_stays_after_the_line_before_it() {
        let lines = merged(
            true,
            &[
                ("a", "2026-12-02T10:00:01Z boom\n  at trace\n"),
                ("b", "2026-12-02T10:00:02Z other\n"),
                ("a", "no time at all\n"),
            ],
        );
        assert_eq!(
            lines,
            ["a | 2026-12-02 10:00:01 boom", "a |   at trace", "a | no time at all", "b | 2026-12-02 10:00:02 other"]
        );
        // A line that has no time and no line before it goes first.
        assert_eq!(
            merged(true, &[("a", "x\n"), ("b", "2026-12-02T10:00:00Z y\n")]),
            ["a | x", "b | 2026-12-02 10:00:00 y"]
        );
    }

    #[test]
    fn a_container_that_disappears_blocks_nobody() {
        let mut buffer = LogBuffer::with_capacity(100);
        buffer.push_source("gone", false, b"2026-12-02T10:00:01Z last words\n2026-12-02T10:00:02Z unfin", false);
        buffer.push_source("web", false, b"2026-12-02T10:00:03Z still here\n", false);
        buffer.push_source("web", true, b"2026-12-02T10:00:04Z oops\n", false);
        assert_eq!(texts(&buffer), ["gone | last words", "web | still here", "web | oops"]);
        assert!(buffer.window(2, 1)[0].stderr);
        // The unfinished line of the one that left is never shown, and nothing else is lost.
        assert_eq!(buffer.len(), 3);
    }

    #[test]
    fn a_merged_buffer_drops_the_oldest_lines_by_time() {
        let mut buffer = LogBuffer::with_capacity(2);
        buffer.push_source("a", false, b"2026-12-02T10:00:02Z two\n2026-12-02T10:00:03Z three\n", false);
        buffer.push_source("b", false, b"2026-12-02T10:00:01Z one\n", false); // older than everything: dropped
        assert_eq!(texts(&buffer), ["a | two", "a | three"]);
        buffer.push_source("b", false, b"2026-12-02T10:00:04Z four\n", false);
        assert_eq!(texts(&buffer), ["a | three", "b | four"]);
    }

    #[test]
    fn processes_of_several_containers_are_grouped() {
        let cells = |c: &[&str]| c.iter().map(|x| (*x).to_owned()).collect::<Vec<_>>();
        let grid = |rows: &[&[&str]]| (cells(&["PID", "CMD"]), rows.iter().map(|r| cells(r)).collect::<Vec<_>>());
        let (titles, rows) = group_processes(
            "CONTAINER".into(),
            vec![
                ("web".into(), grid(&[&["1", "nginx"], &["7", "worker"]])),
                ("idle".into(), (Vec::new(), Vec::new())),
                ("db".into(), grid(&[&["1", "postgres"]])),
            ],
        );
        assert_eq!(titles, ["CONTAINER", "PID", "CMD"]);
        assert_eq!(rows, [["web", "1", "nginx"], ["web", "7", "worker"], ["db", "1", "postgres"]]);
        assert_eq!(group_processes("C".into(), vec![("x".into(), (Vec::new(), Vec::new()))]), (Vec::new(), Vec::new()));
        assert_eq!(group_processes("C".into(), Vec::new()), (Vec::new(), Vec::new()));
    }
}
