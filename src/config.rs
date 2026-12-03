//! User configuration file (`config.toml`), in the spirit of lazydocker's. Everything has a default, so a missing
//! or empty file changes nothing. `parse` is pure; only `load` touches the disk.
//!
//! `confirm_destructive` is deliberately not an option: destructive actions always ask (a safety decision).

use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::ansi::ColorMode;
use crate::detail::LOG_CAPACITY;
use crate::i18n::t_args;
use crate::keys::{Action, Keys};
use crate::logfmt::{DEFAULT_FORMAT, TimeFormat};
use crate::model::Kind;
use crate::stats::WINDOW;
use crate::status::StatusStyle;

/// Bounds for `stats.history`: a sparkline needs two points, and an hour of one-second samples is plenty.
const HISTORY_RANGE: (usize, usize) = (2, 3600);
/// Bounds for `stats.interval` and `stats.detail_interval`: one second is the smallest useful interval, and an
/// hour is the longest wait worth configuring. `0` is not a special value that means "no limit".
const INTERVAL_RANGE: (f64, f64) = (1.0, 3600.0);
/// Default seconds between statistics reads, both for the table and for the detail panel.
pub const DEFAULT_INTERVAL: Duration = Duration::from_secs(5);
/// Option names we know, as dotted paths; anything else in the file is reported and ignored.
pub const KNOWN: &[&str] = &[
    "language",
    "hide_stopped",
    "show_self",
    "mouse",
    "color",
    "logs",
    "logs.timestamps",
    "logs.tail",
    "logs.since",
    "logs.dir",
    "logs.timezone",
    "logs.timestamp_format",
    "logs.stderr",
    "logs.search_case_sensitive",
    "stats",
    "stats.history",
    "stats.interval",
    "stats.detail_interval",
    "stats.table",
    "ui",
    "ui.status",
    "ui.color",
    "ui.autosave",
    "theme",
    "theme.name",
    "theme.border_type",
    "custom_commands",
    "keys",
];

/// The names `kinds` accepts in a custom command, as written in the file.
pub const KIND_NAMES: [(&str, Kind); 5] = [
    ("containers", Kind::Containers),
    ("images", Kind::Images),
    ("services", Kind::Services),
    ("volumes", Kind::Volumes),
    ("networks", Kind::Networks),
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    /// Language code; `None` means the locale variables decide.
    pub language: Option<String>,
    /// Whether the tables start with stopped elements hidden.
    pub hide_stopped: bool,
    /// Show the container bitacle-node runs in (`show_self`, `--show-self`); hidden by default.
    pub show_self: bool,
    /// Whether the mouse is captured.
    pub mouse: bool,
    /// What the user asked for (`[ui] color`, `--color`, `--no-color`).
    pub color_mode: ColorMode,
    /// Whether colors are drawn now (ANSI colors of the logs included): `color_mode` resolved against the environment
    /// at start-up, and flipped by the key while running.
    pub color: bool,
    pub logs: LogsConfig,
    pub stats: StatsConfig,
    pub ui: UiConfig,
    /// The colors and the border (`[theme]`, `--theme`).
    pub theme: crate::theme::Settings,
    /// Commands of the user for the action menu (`[[custom_commands]]`), in file order.
    pub custom_commands: Vec<CustomCommand>,
    /// The key of every remappable action (`[keys]`).
    pub keys: Keys,
}

/// A command the user defines. `command` is a list of arguments (never a shell line); `{{id}}`, `{{name}}`,
/// `{{image}}`, `{{project}}` and `{{service}}` in it are replaced by the fields of the selected element.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CustomCommand {
    pub name: String,
    pub kinds: Vec<Kind>,
    pub command: Vec<String>,
    /// Needs an interactive terminal: the TUI is left while it runs, like a shell.
    pub attach: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LogsConfig {
    /// Whether the logs start with timestamps.
    pub timestamps: bool,
    /// Lines asked first, before following.
    pub tail: usize,
    /// Only logs newer than this many seconds; `None` for all.
    pub since_secs: Option<u64>,
    /// Where the logs are saved; `None` for the default (`$XDG_DATA_HOME/bitacle-node/logs`).
    pub dir: Option<PathBuf>,
    /// IANA zone of the time stamps (`Europe/Madrid`); `None` for the one `TZ` names, else UTC.
    pub timezone: Option<String>,
    /// strftime format of the time stamps; an invalid one is replaced by the default with a warning.
    pub timestamp_format: String,
    /// Whether the stderr lines are shown.
    pub stderr: bool,
    /// Whether the search of the logs tells capitals from lowercase.
    pub search_case_sensitive: bool,
}

impl LogsConfig {
    /// The zone and format of the time stamps, and why the configured format was not used, if it was not.
    pub fn time_format(&self) -> (TimeFormat, Option<String>) {
        TimeFormat::resolve(self.timezone.as_deref(), &self.timestamp_format, std::env::var("TZ").ok().as_deref())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UiConfig {
    /// How the STATUS column of the containers is drawn.
    pub status: StatusStyle,
    /// Whether the changes made inside the program are saved to the state file (`--no-save` turns it off).
    pub autosave: bool,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self { status: StatusStyle::default(), autosave: true }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StatsConfig {
    /// Samples kept for the graphs. They cover `history` × `interval` seconds.
    pub history: usize,
    /// Seconds between the statistics reads of the table columns.
    pub interval: Duration,
    /// Seconds between the statistics reads of the detail panel.
    pub detail_interval: Duration,
    /// Whether the table columns are monitored at all. `false` leaves them hidden and asks Docker nothing.
    pub table: bool,
}

impl Default for StatsConfig {
    fn default() -> Self {
        Self { history: WINDOW, interval: DEFAULT_INTERVAL, detail_interval: DEFAULT_INTERVAL, table: true }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            language: None,
            hide_stopped: false,
            show_self: false,
            mouse: true,
            color_mode: ColorMode::Auto,
            color: true,
            logs: LogsConfig {
                timestamps: false,
                tail: 200,
                since_secs: None,
                dir: None,
                timezone: None,
                timestamp_format: DEFAULT_FORMAT.to_owned(),
                stderr: true,
                search_case_sensitive: false,
            },
            stats: StatsConfig::default(),
            ui: UiConfig::default(),
            theme: crate::theme::Settings::default(),
            custom_commands: Vec::new(),
            keys: Keys::default(),
        }
    }
}

/// The file as written: every field optional, unknown ones ignored by serde (they are reported separately).
#[derive(Deserialize, Default)]
struct Raw {
    language: Option<String>,
    hide_stopped: Option<bool>,
    show_self: Option<bool>,
    mouse: Option<bool>,
    color: Option<RawColor>,
    logs: Option<RawLogs>,
    stats: Option<RawStats>,
    ui: Option<RawUi>,
    theme: Option<std::collections::BTreeMap<String, toml::Value>>,
    custom_commands: Option<Vec<RawCustom>>,
    keys: Option<std::collections::BTreeMap<String, String>>,
}

/// `color` as written: the old `true`/`false` or the text `auto`, `always`, `never`.
#[derive(Deserialize)]
#[serde(untagged)]
enum RawColor {
    Flag(bool),
    Text(String),
}

impl RawColor {
    fn mode(&self) -> Result<ColorMode> {
        match self {
            Self::Flag(true) => Ok(ColorMode::Always),
            Self::Flag(false) => Ok(ColorMode::Never),
            Self::Text(text) => ColorMode::parse(text)
                .with_context(|| format!("color must be \"auto\", \"always\" or \"never\", not {text:?}")),
        }
    }
}

#[derive(Deserialize, Default)]
struct RawUi {
    status: Option<String>,
    color: Option<RawColor>,
    autosave: Option<bool>,
}

#[derive(Deserialize, Default)]
struct RawCustom {
    name: Option<String>,
    kinds: Option<Vec<String>>,
    command: Option<Vec<String>>,
    attach: Option<bool>,
}

/// Checks one `[[custom_commands]]` entry. Nothing is run here: a bad entry is an error, not a skipped command.
fn custom_command(raw: RawCustom) -> Result<CustomCommand> {
    let name = raw.name.filter(|n| !n.trim().is_empty()).context("missing `name`")?;
    let command = raw.command.filter(|c| !c.is_empty()).context("missing `command`")?;
    anyhow::ensure!(!command[0].is_empty(), "`command` starts with an empty program");
    let names = raw.kinds.filter(|k| !k.is_empty()).context("missing `kinds`")?;
    let mut kinds = Vec::new();
    for name in &names {
        let (_, kind) = KIND_NAMES
            .iter()
            .find(|(n, _)| n == name)
            .with_context(|| format!("unknown kind {name:?} (containers, images, services, volumes, networks)"))?;
        if !kinds.contains(kind) {
            kinds.push(*kind);
        }
    }
    Ok(CustomCommand { name, kinds, command, attach: raw.attach.unwrap_or(false) })
}

#[derive(Deserialize, Default)]
struct RawLogs {
    timestamps: Option<bool>,
    tail: Option<u64>,
    since: Option<String>,
    dir: Option<String>,
    timezone: Option<String>,
    timestamp_format: Option<String>,
    stderr: Option<bool>,
    search_case_sensitive: Option<bool>,
}

#[derive(Deserialize, Default)]
struct RawStats {
    history: Option<u64>,
    /// A TOML integer or float: both are seconds, and decimals are allowed (`2.5`).
    interval: Option<toml::Value>,
    detail_interval: Option<toml::Value>,
    table: Option<bool>,
}

/// A parsed file: the configuration and the options that were not recognized.
#[derive(Debug, PartialEq, Eq)]
pub struct Parsed {
    pub config: Config,
    pub unknown: Vec<String>,
    /// The options the text sets, as dotted paths (`ui.color` for the older top-level `color` too): where each
    /// value of `--print-config` comes from.
    pub set: Vec<String>,
}

impl Parsed {
    fn defaults() -> Self {
        Self { config: Config::default(), unknown: Vec::new(), set: Vec::new() }
    }
}

/// Dotted paths of the options a table sets. A list (`custom_commands`) counts as one option.
fn set_keys(table: &toml::Table, prefix: &str, out: &mut Vec<String>) {
    for (key, value) in table {
        let path = format!("{prefix}{key}");
        match value {
            toml::Value::Table(inner) => set_keys(inner, &format!("{path}."), out),
            _ => out.push(if path == "color" { "ui.color".to_owned() } else { path }),
        }
    }
}

/// Dotted paths of the keys of `table` that are not in `KNOWN`.
fn unknown_keys(table: &toml::Table, prefix: &str, out: &mut Vec<String>) {
    for (key, value) in table {
        let path = format!("{prefix}{key}");
        let action_key = path.strip_prefix("keys.").is_some_and(|name| Action::from_name(name).is_some());
        let theme_key = path.strip_prefix("theme.").is_some_and(crate::theme::is_key);
        if !KNOWN.contains(&path.as_str()) && !action_key && !theme_key {
            out.push(path);
        } else if let toml::Value::Table(inner) = value {
            unknown_keys(inner, &format!("{path}."), out);
        }
    }
}

/// The directory for saved logs: absolute and without `..`, so what is written cannot leave the place the user
/// chose by a relative path or a climb.
pub fn validate_logs_dir(text: &str) -> Result<PathBuf> {
    let path = Path::new(text);
    anyhow::ensure!(path.is_absolute(), "logs.dir must be an absolute path: {text:?}");
    anyhow::ensure!(
        !path.components().any(|c| matches!(c, std::path::Component::ParentDir)),
        "logs.dir must not contain `..`: {text:?}"
    );
    Ok(path.to_path_buf())
}

/// Checks a number of seconds for `stats.interval` and `stats.detail_interval`. Out-of-range values are errors,
/// not a silent "unlimited": to stop monitoring the table, use `[stats] table = false`.
fn checked_interval(secs: f64) -> Result<Duration> {
    anyhow::ensure!(secs.is_finite(), "the interval must be a finite number of seconds");
    anyhow::ensure!(
        (INTERVAL_RANGE.0..=INTERVAL_RANGE.1).contains(&secs),
        "the interval must be between 1 and 3600 seconds, not {secs}"
    );
    Ok(Duration::from_secs_f64(secs))
}

/// A number of seconds given on the command line, with the same bounds as the configuration file.
pub fn parse_interval(text: &str) -> Result<Duration> {
    let secs: f64 = text.trim().parse().with_context(|| format!("invalid number of seconds: {text:?}"))?;
    checked_interval(secs)
}

/// A number of seconds read from TOML: an integer or a float, never a string.
fn toml_interval(value: &toml::Value, name: &str) -> Result<Duration> {
    let secs = match value {
        toml::Value::Integer(n) => *n as f64,
        toml::Value::Float(f) => *f,
        _ => anyhow::bail!("{name} must be a number of seconds"),
    };
    checked_interval(secs).with_context(|| name.to_owned())
}

/// The shortest text that parses back to the same interval, for `--print-config`.
fn interval_text(interval: Duration) -> String {
    format!("{}", interval.as_secs_f64())
}

/// `30s`, `10m`, `2h` or `1d` in seconds. A bare number counts as seconds.
fn parse_duration(text: &str) -> Result<u64> {
    let text = text.trim();
    let (digits, unit) = match text.char_indices().find(|(_, c)| !c.is_ascii_digit()) {
        Some((i, _)) => text.split_at(i),
        None => (text, "s"),
    };
    let n: u64 = digits.parse().with_context(|| format!("invalid duration {text:?}"))?;
    let factor = match unit {
        "s" => 1,
        "m" => 60,
        "h" => 3600,
        "d" => 86400,
        _ => anyhow::bail!("invalid duration {text:?}: unit must be s, m, h or d"),
    };
    Ok(n.saturating_mul(factor))
}

/// Parses the text of a configuration file. The errors carry the line and column from the TOML parser.
pub fn parse(source: &str) -> Result<Parsed> {
    let mut config = Config::default();
    let (unknown, set) = apply_toml(&mut config, source)?;
    Ok(Parsed { config, unknown, set })
}

/// Applies the options a text sets over `config`, leaving the rest as it is: the file over the defaults, and the
/// same function for every later source, so each one is validated exactly like the file. Returns the options that
/// were not recognized and the ones that were set.
pub fn apply_toml(config: &mut Config, source: &str) -> Result<(Vec<String>, Vec<String>)> {
    let table: toml::Table = source.parse().context("invalid TOML")?;
    // From the text, not from the table, so a wrong type reports its line too.
    let raw: Raw = toml::from_str(source).context("invalid value")?;
    let mut unknown = Vec::new();
    unknown_keys(&table, "", &mut unknown);
    let mut set = Vec::new();
    set_keys(&table, "", &mut set);
    // Work on a copy: a bad value must not leave `config` half changed.
    let mut next = config.clone();
    apply_raw(&mut next, raw, &mut unknown)?;
    *config = next;
    Ok((unknown, set))
}

/// `unknown` also gets the entries of `[theme]` whose value is not valid (they keep the default).
fn apply_raw(config: &mut Config, raw: Raw, unknown: &mut Vec<String>) -> Result<()> {
    if let Some(language) = raw.language {
        config.language = Some(language).filter(|l| !l.is_empty());
    }
    config.hide_stopped = raw.hide_stopped.unwrap_or(config.hide_stopped);
    config.show_self = raw.show_self.unwrap_or(config.show_self);
    config.mouse = raw.mouse.unwrap_or(config.mouse);
    // `[ui] color` wins over the older top-level `color`.
    let raw_ui_color = raw.ui.as_ref().and_then(|u| u.color.as_ref());
    if let Some(color) = raw_ui_color.or(raw.color.as_ref()) {
        config.color_mode = color.mode()?;
        // Before the environment is asked (`main::finish_runtime`): only `never` is certain.
        config.color = config.color_mode != ColorMode::Never;
    }
    if let Some(logs) = raw.logs {
        config.logs.timestamps = logs.timestamps.unwrap_or(config.logs.timestamps);
        // More lines than the buffer holds would only be thrown away.
        config.logs.tail = logs.tail.map_or(config.logs.tail, |n| n.min(LOG_CAPACITY as u64) as usize);
        if let Some(since) = logs.since.as_deref() {
            config.logs.since_secs = Some(parse_duration(since).context("logs.since")?);
        }
        if let Some(dir) = logs.dir.as_deref() {
            config.logs.dir = Some(validate_logs_dir(dir)?);
        }
        if let Some(zone) = logs.timezone.as_deref() {
            // Empty means "the default zone"; a wrong name is an error, unlike a wrong format (see `time_format`).
            config.logs.timezone = if zone.is_empty() {
                None
            } else {
                crate::logfmt::parse_timezone(zone).context("logs.timezone")?;
                Some(zone.trim().to_owned())
            };
        }
        if let Some(format) = logs.timestamp_format {
            config.logs.timestamp_format = format;
        }
        config.logs.stderr = logs.stderr.unwrap_or(config.logs.stderr);
        config.logs.search_case_sensitive = logs.search_case_sensitive.unwrap_or(config.logs.search_case_sensitive);
    }
    if let Some(stats) = raw.stats {
        if let Some(history) = stats.history {
            config.stats.history = history.clamp(HISTORY_RANGE.0 as u64, HISTORY_RANGE.1 as u64) as usize;
        }
        if let Some(interval) = &stats.interval {
            config.stats.interval = toml_interval(interval, "stats.interval")?;
        }
        if let Some(interval) = &stats.detail_interval {
            config.stats.detail_interval = toml_interval(interval, "stats.detail_interval")?;
        }
        config.stats.table = stats.table.unwrap_or(config.stats.table);
    }
    if let Some(ui) = raw.ui {
        if let Some(status) = ui.status {
            config.ui.status = StatusStyle::parse(&status)
                .with_context(|| format!("ui.status must be \"icon\" or \"text\", not {status:?}"))?;
        }
        config.ui.autosave = ui.autosave.unwrap_or(config.ui.autosave);
    }
    for (key, value) in raw.theme.into_iter().flatten() {
        if !crate::theme::is_key(&key) {
            continue;
        }
        // A value that is not valid falls back to the default and is reported like an unknown option.
        if value.as_str().is_none_or(|text| config.theme.set(&key, text).is_err()) {
            unknown.push(format!("theme.{key}"));
        }
    }
    for (i, raw) in raw.custom_commands.into_iter().flatten().enumerate() {
        let command = custom_command(raw).with_context(|| format!("custom_commands #{}", i + 1))?;
        config.custom_commands.push(command);
    }
    if let Some(keys) = &raw.keys {
        config.keys = config.keys.overridden(keys.iter().map(|(name, text)| (name.as_str(), text.as_str())))?;
    }
    Ok(())
}

/// Sets one option given as `key` and `value` text (`--set key=value`, `--key action=key`, and every other
/// option of the command line that has no field of its own). It goes through the same code as the file, so the
/// validation is the same: the text is read as a TOML value (`5`, `true`, `["a"]`) and, when that is not valid or
/// not the right type, as a plain string (`10m`, `/var/log`, `ctrl+x`).
pub fn set_option(config: &mut Config, key: &str, value: &str) -> Result<()> {
    let known = KNOWN.contains(&key)
        || key.strip_prefix("keys.").is_some_and(|n| Action::from_name(n).is_some())
        || key.strip_prefix("theme.").is_some_and(crate::theme::is_key);
    anyhow::ensure!(known && !matches!(key, "logs" | "stats" | "ui" | "keys" | "theme"), "unknown option {key:?}");
    let snippet = |value: &str| match key.rsplit_once('.') {
        Some((table, name)) => format!("[{table}]\n{name} = {value}\n"),
        None => format!("{key} = {value}\n"),
    };
    // In the file a bad theme value falls back to the default; given on the command line it is an error.
    let checked = |result: Result<(Vec<String>, Vec<String>)>| {
        let (unknown, _) = result?;
        anyhow::ensure!(!unknown.iter().any(|k| k == key), "invalid value {value:?}");
        Ok(())
    };
    let first = apply_toml(config, &snippet(value));
    if first.is_err() || key.starts_with("theme.") && checked(first).is_err() {
        let quoted = toml::Value::String(value.to_owned()).to_string();
        return checked(apply_toml(config, &snippet(&quoted))).map_err(|e| e.context(key.to_owned()));
    }
    Ok(())
}

/// The configuration as a TOML file with every option written out, for `--print-config`.
#[cfg(test)]
pub fn render(config: &Config) -> String {
    render_with_origins(config, |_| None)
}

/// Which source gave the value of `key` (the text key of the name shown by `--print-config`): the command line, then
/// what was saved inside the program, then the file, else the default.
pub fn origin(key: &str, cli: &[String], saved: &[&str], file: &[String]) -> &'static str {
    if cli.iter().any(|k| k == key) {
        "origin-cli"
    } else if saved.contains(&key) {
        "origin-saved"
    } else if file.iter().any(|k| k == key) {
        "origin-file"
    } else {
        "origin-default"
    }
}

/// Like `render`, with a comment after each option that says where its value comes from (`origin` is given the
/// dotted path of the option).
pub fn render_with_origins(config: &Config, origin: impl Fn(&str) -> Option<String>) -> String {
    let quote = |s: &str| toml::Value::String(s.to_owned()).to_string();
    let mut out = String::new();
    let line = |out: &mut String, key: &str, name: &str, value: String| match origin(key) {
        Some(from) => out.push_str(&format!("{name} = {value}  # {from}\n")),
        None => out.push_str(&format!("{name} = {value}\n")),
    };
    if let Some(language) = &config.language {
        line(&mut out, "language", "language", quote(language));
    }
    line(&mut out, "hide_stopped", "hide_stopped", config.hide_stopped.to_string());
    line(&mut out, "show_self", "show_self", config.show_self.to_string());
    line(&mut out, "mouse", "mouse", config.mouse.to_string());
    out.push_str("\n[logs]\n");
    line(&mut out, "logs.timestamps", "timestamps", config.logs.timestamps.to_string());
    line(&mut out, "logs.tail", "tail", config.logs.tail.to_string());
    if let Some(secs) = config.logs.since_secs {
        line(&mut out, "logs.since", "since", format!("\"{secs}s\""));
    }
    if let Some(dir) = &config.logs.dir {
        line(&mut out, "logs.dir", "dir", quote(&dir.to_string_lossy()));
    }
    if let Some(zone) = &config.logs.timezone {
        line(&mut out, "logs.timezone", "timezone", quote(zone));
    }
    line(&mut out, "logs.timestamp_format", "timestamp_format", quote(&config.logs.timestamp_format));
    line(&mut out, "logs.stderr", "stderr", config.logs.stderr.to_string());
    line(
        &mut out,
        "logs.search_case_sensitive",
        "search_case_sensitive",
        config.logs.search_case_sensitive.to_string(),
    );
    out.push_str("\n[stats]\n");
    line(&mut out, "stats.history", "history", config.stats.history.to_string());
    line(&mut out, "stats.interval", "interval", interval_text(config.stats.interval));
    line(&mut out, "stats.detail_interval", "detail_interval", interval_text(config.stats.detail_interval));
    line(&mut out, "stats.table", "table", config.stats.table.to_string());
    out.push_str("\n[ui]\n");
    line(&mut out, "ui.status", "status", format!("\"{}\"", config.ui.status.name()));
    line(&mut out, "ui.color", "color", format!("\"{}\"", config.color_mode.name()));
    line(&mut out, "ui.autosave", "autosave", config.ui.autosave.to_string());
    out.push_str("\n[theme]\n");
    let theme = config.theme.theme();
    line(&mut out, "theme.name", "name", quote(config.theme.preset.name()));
    line(&mut out, "theme.border_type", "border_type", quote(crate::theme::border_name(theme.border_type)));
    for key in crate::theme::KEYS {
        let color = theme.color(key).unwrap_or_default();
        line(&mut out, &format!("theme.{key}"), key, quote(&crate::theme::color_text(color)));
    }
    out.push_str("\n[keys]\n");
    for action in Action::ALL {
        let key = format!("keys.{}", action.name());
        line(&mut out, &key, action.name(), quote(&config.keys.text(*action)));
    }
    for custom in &config.custom_commands {
        let kinds: Vec<String> = custom
            .kinds
            .iter()
            .filter_map(|k| KIND_NAMES.iter().find(|(_, kind)| kind == k))
            .map(|(name, _)| quote(name))
            .collect();
        let command: Vec<String> = custom.command.iter().map(|a| quote(a)).collect();
        out.push_str(&format!(
            "\n[[custom_commands]]\nname = {}\nkinds = [{}]\ncommand = [{}]\nattach = {}\n",
            quote(&custom.name),
            kinds.join(", "),
            command.join(", "),
            custom.attach
        ));
    }
    out
}

/// bitacle-node's directory under an XDG base directory: `$XDG_…_HOME/bitacle-node`, else `$HOME/<fallback>/bitacle-node`. As the
/// XDG specification says, an empty or relative variable is ignored; `None` without a usable home.
pub fn xdg_dir(xdg: Option<&str>, home: Option<&str>, fallback: &str) -> Option<PathBuf> {
    fn absolute(v: Option<&str>) -> Option<PathBuf> {
        v.map(PathBuf::from).filter(|p| p.is_absolute())
    }
    let base = absolute(xdg).or_else(|| Some(absolute(home)?.join(fallback)))?;
    Some(base.join("bitacle-node"))
}

/// Where the file is: the explicit path, else `$XDG_CONFIG_HOME/bitacle-node/config.toml`, else
/// `~/.config/bitacle-node/config.toml`.
pub fn config_path(explicit: Option<&str>, xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    if let Some(path) = explicit.filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(path));
    }
    Some(xdg_dir(xdg, home, ".config")?.join("config.toml"))
}

/// Reads the file. A missing file gives the defaults (unless it was asked for explicitly); an invalid one is an
/// error that names the path.
pub fn load(explicit: Option<&str>) -> Result<Parsed> {
    let var = |name| std::env::var(name).ok();
    let from_env = var("BITACLE_NODE_CONFIG");
    let explicit = explicit.or(from_env.as_deref());
    let Some(path) = config_path(explicit, var("XDG_CONFIG_HOME").as_deref(), var("HOME").as_deref()) else {
        return Ok(Parsed::defaults());
    };
    read(&path, explicit.is_some())
}

fn read(path: &Path, required: bool) -> Result<Parsed> {
    let shown = path.display().to_string();
    let source = match std::fs::read_to_string(path) {
        Ok(source) => source,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && !required => {
            return Ok(Parsed::defaults());
        }
        Err(e) => return Err(e).with_context(|| t_args("error-config-read", &[("path", shown.as_str().into())])),
    };
    parse(&source).with_context(|| t_args("error-config", &[("path", shown.as_str().into())]))
}

#[cfg(test)]
mod tests;
