//! Command-line parameters. `parse_args` is pure so it can be tested; nothing here touches the terminal or Docker.

use std::fmt;
use std::time::Duration;

use crate::ansi::ColorMode;
use crate::i18n::{self, t_args};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Cli {
    pub help: bool,
    pub version: bool,
    pub config: Option<String>,
    pub print_config: bool,
    /// `--color[=auto|always|never]` and `--no-color`.
    pub color: Option<crate::ansi::ColorMode>,
    pub host: Option<String>,
    /// `--hosts FILE`: the file of named servers.
    pub hosts_file: Option<String>,
    /// `--list-hosts`.
    pub list_hosts: bool,
    /// `--list-languages`.
    pub list_languages: bool,
    pub lang: Option<String>,
    pub logs_dir: Option<String>,
    /// `--status icon|text`.
    pub status: Option<crate::status::StatusStyle>,
    /// `--stats-interval` in seconds.
    pub stats_interval: Option<Duration>,
    /// `--stats-detail-interval` in seconds.
    pub stats_detail_interval: Option<Duration>,
    /// `--stats-table` / `--no-stats-table`.
    pub stats_table: Option<bool>,
    /// The other options as `(key, value)` of the configuration, in the order given: `--mouse`, `--logs-tail 1000`,
    /// `--set key=value`, `--key action=key`... Applied with `config::set_option`.
    pub sets: Vec<(String, String)>,
    /// `--reset-state`: delete the state file first.
    pub reset_state: bool,
}

/// Every option of the configuration file and the command-line option that sets it, with a value to try (`None`
/// for a flag). The positive flag of a pair; `--no-<name>` is its opposite. A test checks that every key of
/// `config::KNOWN` is here, so an option added to the file without one on the command line fails the build.
pub const OPTIONS: &[(&str, &str, Option<&str>)] = &[
    ("language", "--lang", Some("ca")),
    ("hide_stopped", "--hide-stopped", None),
    ("show_self", "--show-self", None),
    ("mouse", "--mouse", None),
    ("color", "--color", Some("auto")),
    ("logs.timestamps", "--logs-timestamps", None),
    ("logs.tail", "--logs-tail", Some("1000")),
    ("logs.since", "--logs-since", Some("10m")),
    ("logs.dir", "--logs-dir", Some("/tmp")),
    ("logs.timezone", "--logs-timezone", Some("Europe/Madrid")),
    ("logs.timestamp_format", "--logs-timestamp-format", Some("%H:%M:%S")),
    ("logs.stderr", "--logs-stderr", None),
    ("logs.search_case_sensitive", "--logs-search-case-sensitive", None),
    ("stats.history", "--stats-history", Some("120")),
    ("stats.interval", "--stats-interval", Some("5")),
    ("stats.detail_interval", "--stats-detail-interval", Some("5")),
    ("stats.table", "--stats-table", None),
    ("ui.status", "--status", Some("text")),
    ("ui.color", "--color", Some("never")),
    ("ui.autosave", "--save", None),
    ("theme.name", "--theme", Some("light")),
    ("theme.border_type", "--theme-border-type", Some("rounded")),
    ("custom_commands", "--set", Some("custom_commands=[{name=\"x\",kinds=[\"images\"],command=[\"ls\"]}]")),
    ("keys", "--key", Some("quit=ctrl+x")),
];

/// The flags that take the opposite meaning with `--no-` in front.
const SWITCHES: &[(&str, &str)] = &[
    ("hide-stopped", "hide_stopped"),
    ("show-self", "show_self"),
    ("mouse", "mouse"),
    ("logs-timestamps", "logs.timestamps"),
    ("logs-stderr", "logs.stderr"),
    ("logs-search-case-sensitive", "logs.search_case_sensitive"),
    ("save", "ui.autosave"),
];

impl Cli {
    /// The options of the configuration this command line sets, as dotted paths (`ui.color` for `--color`).
    pub fn keys(&self) -> Vec<String> {
        let mut keys: Vec<&str> = Vec::new();
        let typed = [
            (self.lang.is_some(), "language"),
            (self.color.is_some(), "ui.color"),
            (self.status.is_some(), "ui.status"),
            (self.stats_interval.is_some(), "stats.interval"),
            (self.stats_detail_interval.is_some(), "stats.detail_interval"),
            (self.stats_table.is_some(), "stats.table"),
            (self.logs_dir.is_some(), "logs.dir"),
        ];
        keys.extend(typed.iter().filter(|(set, _)| *set).map(|(_, key)| *key));
        keys.extend(self.sets.iter().map(|(key, _)| if key == "color" { "ui.color" } else { key.as_str() }));
        keys.into_iter().map(str::to_owned).collect()
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum CliError {
    Unknown(String),
    MissingValue(&'static str),
    UnsupportedLang(String),
    BadStatus(String),
    BadColor(String),
    BadInterval(String),
    /// A value of `--set`, `--key` or another option that the configuration refuses: the option and why.
    BadValue(String, String),
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let text = match self {
            Self::Unknown(option) => t_args("cli-error-unknown", &[("option", option.as_str().into())]),
            Self::MissingValue(option) => t_args("cli-error-missing", &[("option", (*option).into())]),
            Self::UnsupportedLang(lang) => t_args(
                "cli-error-lang",
                &[("lang", lang.as_str().into()), ("supported", i18n::supported_languages().join(", ").into())],
            ),
            Self::BadStatus(value) => t_args("cli-error-status", &[("value", value.as_str().into())]),
            Self::BadColor(value) => t_args("cli-error-color", &[("value", value.as_str().into())]),
            Self::BadInterval(value) => t_args("cli-error-interval", &[("value", value.as_str().into())]),
            Self::BadValue(option, why) => {
                t_args("cli-error-value", &[("option", option.as_str().into()), ("why", why.as_str().into())])
            }
        };
        f.write_str(&text)
    }
}

impl std::error::Error for CliError {}

/// `--mouse` / `--no-mouse` and the like: the option of the configuration and the value the flag gives it.
fn switch(flag: &str) -> Option<(&'static str, bool)> {
    let (name, on) = match flag.strip_prefix("--no-") {
        Some(name) => (name, false),
        None => (flag.strip_prefix("--")?, true),
    };
    SWITCHES.iter().find(|(n, _)| *n == name).map(|(_, key)| (*key, on))
}

impl Cli {
    /// Records an option of the configuration after checking its value the way the file is checked.
    fn set(&mut self, option: &str, key: &str, value: &str) -> Result<(), CliError> {
        crate::config::set_option(&mut crate::config::Config::default(), key, value)
            .map_err(|e| CliError::BadValue(option.to_owned(), format!("{e:#}")))?;
        self.sets.push((key.to_owned(), value.to_owned()));
        Ok(())
    }
}

/// The entry of `[theme]` that `--theme-<name>` sets (`--theme-border-active` is `border_active`).
fn theme_flag_key(flag: &str) -> Option<String> {
    let key = flag.strip_prefix("--theme-")?.replace('-', "_");
    (key != "name" && crate::theme::is_key(&key)).then_some(key)
}

/// Parses the arguments after the program name. `--opt value` and `--opt=value` are both accepted; an unknown
/// option or a missing value is an error, and so is a language we have no texts for.
pub fn parse_args(args: &[String]) -> Result<Cli, CliError> {
    let mut cli = Cli::default();
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let (name, inline) = match arg.split_once('=') {
            Some((name, value)) if arg.starts_with("--") => (name, Some(value.to_owned())),
            _ => (arg.as_str(), None),
        };
        let mut value = |option: &'static str| {
            inline.clone().or_else(|| args.next().cloned()).ok_or(CliError::MissingValue(option))
        };
        match name {
            "-h" | "--help" if inline.is_none() => cli.help = true,
            "-V" | "--version" if inline.is_none() => cli.version = true,
            "--print-config" if inline.is_none() => cli.print_config = true,
            "--no-color" if inline.is_none() => cli.color = Some(ColorMode::Never),
            "--color" => {
                cli.color = Some(match inline.as_deref() {
                    // `--color auto|always|never` too; a bare `--color` is `always`.
                    None => match args.as_slice().first().and_then(|next| ColorMode::parse(next)) {
                        Some(mode) => {
                            args.next();
                            mode
                        }
                        None => ColorMode::Always,
                    },
                    Some(text) => ColorMode::parse(text).ok_or_else(|| CliError::BadColor(text.to_owned()))?,
                });
            }
            "--logs-tail" | "--logs-since" | "--stats-history" | "--logs-timezone" | "--logs-timestamp-format" => {
                let option = match name {
                    "--logs-tail" => "--logs-tail",
                    "--logs-since" => "--logs-since",
                    "--logs-timezone" => "--logs-timezone",
                    "--logs-timestamp-format" => "--logs-timestamp-format",
                    _ => "--stats-history",
                };
                let text = value(option)?;
                let key = OPTIONS.iter().find(|(_, flag, _)| *flag == option).map_or("", |(key, ..)| key);
                cli.set(option, key, &text)?;
            }
            "--set" => {
                let text = value("--set")?;
                let (key, text) = text.split_once('=').ok_or(CliError::MissingValue("--set key=value"))?;
                cli.set("--set", key.trim(), text)?;
            }
            "--key" => {
                let text = value("--key")?;
                let (action, text) = text.split_once('=').ok_or(CliError::MissingValue("--key action=key"))?;
                cli.set("--key", &format!("keys.{}", action.trim()), text)?;
            }
            "--theme" => {
                let text = value("--theme")?;
                cli.set("--theme", "theme.name", &text)?;
            }
            // `--theme-<color>` for each color of the theme (`--theme-border-active red`), and `--theme-border-type`.
            _ if theme_flag_key(name).is_some() => {
                let text = value("--theme-<name>")?;
                cli.set(name, &format!("theme.{}", theme_flag_key(name).unwrap_or_default()), &text)?;
            }
            "--reset-state" if inline.is_none() => cli.reset_state = true,
            _ if inline.is_none() && switch(name).is_some() => {
                #[allow(clippy::expect_used, reason = "the match guard checked it")]
                let (key, on) = switch(name).expect("guarded by the condition");
                cli.sets.push((key.to_owned(), on.to_string()));
            }
            "--config" => cli.config = Some(value("--config")?),
            "--logs-dir" => cli.logs_dir = Some(value("--logs-dir")?),
            "--status" => {
                let text = value("--status")?;
                cli.status = Some(crate::status::StatusStyle::parse(&text).ok_or(CliError::BadStatus(text))?);
            }
            "--stats-interval" => {
                let text = value("--stats-interval")?;
                cli.stats_interval =
                    Some(crate::config::parse_interval(&text).map_err(|_| CliError::BadInterval(text))?);
            }
            "--stats-detail-interval" => {
                let text = value("--stats-detail-interval")?;
                cli.stats_detail_interval =
                    Some(crate::config::parse_interval(&text).map_err(|_| CliError::BadInterval(text))?);
            }
            "--stats-table" if inline.is_none() => cli.stats_table = Some(true),
            "--no-stats-table" if inline.is_none() => cli.stats_table = Some(false),
            "--hosts" => cli.hosts_file = Some(value("--hosts")?),
            "--list-hosts" if inline.is_none() => cli.list_hosts = true,
            "--list-languages" if inline.is_none() => cli.list_languages = true,
            "--host" => cli.host = Some(value("--host")?),
            "--lang" => {
                let lang = value("--lang")?;
                if !i18n::supported_languages().contains(&lang.as_str()) {
                    return Err(CliError::UnsupportedLang(lang));
                }
                cli.lang = Some(lang);
            }
            _ => return Err(CliError::Unknown(arg.clone())),
        }
    }
    Ok(cli)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(v: &[&str]) -> Result<Cli, CliError> {
        parse_args(&v.iter().map(std::string::ToString::to_string).collect::<Vec<_>>())
    }

    #[test]
    fn no_arguments_is_the_default() {
        assert_eq!(parse(&[]), Ok(Cli::default()));
    }

    #[test]
    fn each_option_alone() {
        assert!(parse(&["--help"]).unwrap().help);
        assert!(parse(&["-h"]).unwrap().help);
        assert!(parse(&["--version"]).unwrap().version);
        assert!(parse(&["-V"]).unwrap().version);
        assert!(parse(&["--print-config"]).unwrap().print_config);
        assert_eq!(parse(&["--no-color"]).unwrap().color, Some(ColorMode::Never));
        assert_eq!(parse(&[]).unwrap().color, None);
        assert_eq!(parse(&["--color"]).unwrap().color, Some(ColorMode::Always));
        assert_eq!(parse(&["--color=auto"]).unwrap().color, Some(ColorMode::Auto));
        assert_eq!(parse(&["--color=never"]).unwrap().color, Some(ColorMode::Never));
        assert_eq!(parse(&["--color=red"]), Err(CliError::BadColor("red".into())));
        assert_eq!(parse(&["--no-color=1"]), Err(CliError::Unknown("--no-color=1".into())));
        assert_eq!(parse(&["--config", "a.toml"]).unwrap().config.as_deref(), Some("a.toml"));
        assert_eq!(parse(&["--config=a.toml"]).unwrap().config.as_deref(), Some("a.toml"));
        assert_eq!(parse(&["--host", "tcp://h:2375"]).unwrap().host.as_deref(), Some("tcp://h:2375"));
        assert_eq!(parse(&["--host=unix:///x.sock"]).unwrap().host.as_deref(), Some("unix:///x.sock"));
        assert_eq!(parse(&["--hosts", "h.toml"]).unwrap().hosts_file.as_deref(), Some("h.toml"));
        assert!(parse(&["--list-hosts"]).unwrap().list_hosts);
        assert!(parse(&["--list-languages"]).unwrap().list_languages);
        assert_eq!(parse(&["--hosts"]), Err(CliError::MissingValue("--hosts")));
        assert_eq!(parse(&["--logs-dir", "/x"]).unwrap().logs_dir.as_deref(), Some("/x"));
        assert_eq!(parse(&["--logs-dir=/y"]).unwrap().logs_dir.as_deref(), Some("/y"));
        assert_eq!(parse(&["--lang", "ca"]).unwrap().lang.as_deref(), Some("ca"));
        assert_eq!(parse(&["--lang=en"]).unwrap().lang.as_deref(), Some("en"));
    }

    #[test]
    fn the_status_style_option() {
        use crate::status::StatusStyle;
        assert_eq!(parse(&["--status", "text"]).unwrap().status, Some(StatusStyle::Text));
        assert_eq!(parse(&["--status=icon"]).unwrap().status, Some(StatusStyle::Icon));
        assert_eq!(parse(&["--status=big"]), Err(CliError::BadStatus("big".into())));
        assert_eq!(parse(&["--status"]), Err(CliError::MissingValue("--status")));
    }

    #[test]
    fn the_stats_options() {
        assert_eq!(parse(&["--stats-interval", "2.5"]).unwrap().stats_interval, Some(Duration::from_secs_f64(2.5)));
        assert_eq!(parse(&["--stats-interval=10"]).unwrap().stats_interval, Some(Duration::from_secs(10)));
        assert_eq!(
            parse(&["--stats-detail-interval", "30"]).unwrap().stats_detail_interval,
            Some(Duration::from_secs(30))
        );
        assert_eq!(parse(&["--stats-table"]).unwrap().stats_table, Some(true));
        assert_eq!(parse(&["--no-stats-table"]).unwrap().stats_table, Some(false));
        assert_eq!(parse(&["--stats-table=1"]), Err(CliError::Unknown("--stats-table=1".into())));
        // The same bounds as the file: zero is not "unlimited", and text is not a number.
        for bad in ["0", "0.5", "3601", "fast", ""] {
            assert_eq!(parse(&["--stats-interval", bad]), Err(CliError::BadInterval(bad.into())), "{bad}");
            assert_eq!(parse(&["--stats-detail-interval", bad]), Err(CliError::BadInterval(bad.into())), "{bad}");
        }
        assert_eq!(parse(&["--stats-interval"]), Err(CliError::MissingValue("--stats-interval")));
        assert_eq!(parse(&["--stats-detail-interval"]), Err(CliError::MissingValue("--stats-detail-interval")));
    }

    #[test]
    fn theme_options_set_the_theme_and_are_checked_like_the_file() {
        let cli =
            parse(&["--theme", "light", "--theme-border-active=#ff0000", "--theme-border-type", "double"]).unwrap();
        let sets: Vec<(&str, &str)> = cli.sets.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        assert_eq!(
            sets,
            [("theme.name", "light"), ("theme.border_active", "#ff0000"), ("theme.border_type", "double")]
        );
        assert_eq!(cli.keys(), ["theme.name", "theme.border_active", "theme.border_type"]);
        for bad in [["--theme", "sepia"], ["--theme-accent", "mauve"], ["--theme-border-type", "wavy"]] {
            assert!(matches!(parse(&bad), Err(CliError::BadValue(..))), "{bad:?}");
        }
        assert_eq!(parse(&["--theme"]), Err(CliError::MissingValue("--theme")));
        assert!(matches!(parse(&["--theme-nothing", "red"]), Err(CliError::Unknown(_))));
        // Every color has its flag.
        for key in crate::theme::KEYS {
            let flag = format!("--theme-{}", key.replace('_', "-"));
            assert_eq!(parse(&[&flag, "red"]).unwrap().sets, [(format!("theme.{key}"), "red".to_owned())], "{flag}");
        }
    }

    #[test]
    fn every_option_of_the_file_has_a_command_line_option() {
        use crate::config::KNOWN;
        for key in KNOWN {
            // A section is not an option: its entries are.
            if KNOWN.iter().any(|other| other.starts_with(&format!("{key}."))) {
                continue;
            }
            assert!(OPTIONS.iter().any(|(k, ..)| k == key), "`{key}` has no command-line option: add it to OPTIONS");
        }
        // And each one is really accepted, in the long form that the table says.
        for (key, flag, sample) in OPTIONS {
            let mut args = vec![*flag];
            args.extend(sample);
            let cli = parse(&args).unwrap_or_else(|e| panic!("{flag} for `{key}`: {e:?}"));
            assert_ne!(cli, Cli::default(), "{flag} for `{key}` changed nothing");
        }
        // The switches have both forms.
        for (name, key) in SWITCHES {
            for (flag, on) in [(format!("--{name}"), "true"), (format!("--no-{name}"), "false")] {
                assert_eq!(parse(&[&flag]).unwrap().sets, [(key.to_string(), on.to_string())], "{flag}");
            }
        }
    }

    #[test]
    fn the_new_options_set_configuration_keys_and_are_validated_like_the_file() {
        let cli = parse(&["--logs-tail", "1000", "--logs-since=10m", "--stats-history", "90", "--no-mouse"]).unwrap();
        let sets: Vec<(&str, &str)> = cli.sets.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        assert_eq!(sets, [("logs.tail", "1000"), ("logs.since", "10m"), ("stats.history", "90"), ("mouse", "false")]);
        assert_eq!(cli.keys(), ["logs.tail", "logs.since", "stats.history", "mouse"]);
        let key = parse(&["--key", "quit=ctrl+x", "--set", "logs.timestamps=true"]).unwrap();
        assert_eq!(key.sets[0], ("keys.quit".to_owned(), "ctrl+x".to_owned()));
        for bad in [
            ["--logs-tail", "many"],
            ["--logs-since", "soon"],
            ["--key", "quit=nope"],
            ["--key", "bogus=x"],
            ["--set", "bogus=1"],
            ["--set", "stats.interval=0"],
        ] {
            assert!(matches!(parse(&bad), Err(CliError::BadValue(..))), "{bad:?}");
        }
        assert_eq!(parse(&["--set", "mouse"]), Err(CliError::MissingValue("--set key=value")));
        assert_eq!(parse(&["--mouse=1"]), Err(CliError::Unknown("--mouse=1".into())));
        assert_eq!(parse(&["--no-save"]).unwrap().sets, [("ui.autosave".to_owned(), "false".to_owned())]);
        assert!(parse(&["--reset-state"]).unwrap().reset_state);
        // `--color` also takes its value as the next argument.
        let cli = parse(&["--color", "never", "--no-mouse"]).unwrap();
        assert_eq!((cli.color, cli.sets.len()), (Some(ColorMode::Never), 1));
        assert_eq!(parse(&["--color", "--no-mouse"]).unwrap().color, Some(ColorMode::Always));
    }

    #[test]
    fn options_combine() {
        let cli = parse(&["--config", "c.toml", "--print-config", "--host=tcp://h:1", "--lang", "ca"]).unwrap();
        assert_eq!(
            cli,
            Cli {
                help: false,
                version: false,
                config: Some("c.toml".into()),
                print_config: true,
                color: None,
                host: Some("tcp://h:1".into()),
                hosts_file: None,
                list_hosts: false,
                list_languages: false,
                lang: Some("ca".into()),
                logs_dir: None,
                status: None,
                stats_interval: None,
                stats_detail_interval: None,
                stats_table: None,
                sets: Vec::new(),
                reset_state: false,
            }
        );
    }

    #[test]
    fn a_missing_value_is_an_error() {
        assert_eq!(parse(&["--config"]), Err(CliError::MissingValue("--config")));
        assert_eq!(parse(&["--print-config", "--host"]), Err(CliError::MissingValue("--host")));
        assert_eq!(parse(&["--lang"]), Err(CliError::MissingValue("--lang")));
    }

    #[test]
    fn an_unknown_option_is_an_error() {
        assert_eq!(parse(&["--nope"]), Err(CliError::Unknown("--nope".into())));
        assert_eq!(parse(&["extra"]), Err(CliError::Unknown("extra".into())));
        assert_eq!(parse(&["--help=1"]), Err(CliError::Unknown("--help=1".into())));
        assert_eq!(parse(&["--help", "-x"]), Err(CliError::Unknown("-x".into())));
    }

    #[test]
    fn an_unsupported_language_is_an_error() {
        assert_eq!(parse(&["--lang", "xx"]), Err(CliError::UnsupportedLang("xx".into())));
        assert_eq!(parse(&["--lang="]), Err(CliError::UnsupportedLang(String::new())));
    }

    #[test]
    fn help_and_version_need_neither_docker_nor_a_terminal() {
        // They are plain flags: nothing in parsing connects or draws, and the help text exists in every language.
        for lang in i18n::supported_languages() {
            let text = i18n::Translator::new(lang).get_args("cli-help", &[("version", "1".into())]);
            assert!(text.contains("--print-config"), "{lang}: {text}");
        }
    }
}
