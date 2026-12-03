use super::*;

#[test]
fn defaults_match_the_behavior_before_the_file_existed() {
    let config = Config::default();
    assert_eq!(config.language, None);
    assert!(!config.hide_stopped && config.mouse && !config.logs.timestamps);
    assert_eq!((config.logs.tail, config.logs.since_secs, config.stats.history), (200, None, 60));
    assert_eq!((config.stats.interval, config.stats.detail_interval), (Duration::from_secs(5), Duration::from_secs(5)));
    assert!(config.stats.table);
}

#[test]
fn logs_dir_must_be_absolute_and_without_parent_components() {
    let ok = parse("[logs]\ndir = \"/var/log/bitacle-node\"\n").unwrap();
    assert_eq!(ok.config.logs.dir, Some(PathBuf::from("/var/log/bitacle-node")));
    assert!(ok.unknown.is_empty());
    for bad in ["relative/dir", "", "/a/../b", "/.."] {
        let source = format!("[logs]\ndir = {bad:?}\n");
        assert!(parse(&source).is_err(), "{bad}");
        assert!(validate_logs_dir(bad).is_err(), "{bad}");
    }
    // It round-trips through --print-config.
    assert_eq!(parse(&render(&ok.config)).unwrap().config, ok.config);
}

#[test]
fn the_status_style_is_icon_unless_the_file_says_text() {
    assert_eq!(parse("").unwrap().config.ui.status, StatusStyle::Icon);
    assert_eq!(parse("[ui]\nstatus = \"text\"\n").unwrap().config.ui.status, StatusStyle::Text);
    assert!(parse("[ui]\nstatus = \"big\"\n").is_err());
    assert!(parse("[ui]\nstatus = \"icon\"\n").unwrap().unknown.is_empty());
    assert!(render(&Config::default()).contains("[ui]\nstatus = \"icon\""));
}

#[test]
fn color_accepts_the_old_flag_and_the_three_words() {
    let mode = |source: &str| parse(source).unwrap().config.color_mode;
    assert_eq!(mode(""), ColorMode::Auto);
    assert_eq!(mode("color = true"), ColorMode::Always);
    assert_eq!(mode("color = false"), ColorMode::Never);
    assert_eq!(mode("[ui]\ncolor = \"always\""), ColorMode::Always);
    assert_eq!(mode("[ui]\ncolor = \"never\""), ColorMode::Never);
    assert_eq!(mode("color = false\n[ui]\ncolor = \"auto\""), ColorMode::Auto);
    assert!(parse("[ui]\ncolor = \"purple\"").is_err());
    assert!(parse("[ui]\ncolor = 3").is_err());
    assert!(parse("[ui]\ncolor = \"auto\"").unwrap().unknown.is_empty());
    let never = parse("color = false").unwrap().config;
    assert!(!never.color);
    assert_eq!(parse(&render(&never)).unwrap().config.color_mode, ColorMode::Never);
    assert!(render(&Config::default()).contains("color = \"auto\""));
}

#[test]
fn set_option_validates_like_the_file_and_changes_only_its_key() {
    let mut config = parse("hide_stopped = true\n[logs]\ntail = 50\n").unwrap().config;
    let before = config.clone();
    set_option(&mut config, "logs.since", "10m").unwrap();
    set_option(&mut config, "stats.interval", "2.5").unwrap();
    set_option(&mut config, "language", "ca").unwrap();
    set_option(&mut config, "ui.color", "never").unwrap();
    set_option(&mut config, "keys.quit", "ctrl+x").unwrap();
    assert_eq!((config.logs.since_secs, config.logs.tail, config.hide_stopped), (Some(600), 50, true));
    assert_eq!(config.stats.interval, Duration::from_secs_f64(2.5));
    assert_eq!((config.language.as_deref(), config.color_mode), (Some("ca"), ColorMode::Never));
    assert_eq!(config.keys.text(Action::Quit), "Ctrl+x");
    // A later `--key` keeps the earlier ones.
    set_option(&mut config, "keys.actions", "F2").unwrap();
    assert_eq!((config.keys.text(Action::Quit).as_str(), config.keys.text(Action::Actions).as_str()), ("Ctrl+x", "F2"));
    set_option(&mut config, "custom_commands", "[{name=\"x\",kinds=[\"images\"],command=[\"ls\"]}]").unwrap();
    assert_eq!(config.custom_commands.len(), 1);
    // Invalid values and unknown keys are refused, and leave the configuration as it was.
    let mut same = before.clone();
    for (key, value) in [
        ("logs.since", "soon"),
        ("stats.interval", "0"),
        ("ui.status", "big"),
        ("logs.dir", "relative"),
        ("keys.quit", "q q"),
        ("bogus", "1"),
        ("keys.bogus", "x"),
        ("logs", "1"),
    ] {
        assert!(set_option(&mut same, key, value).is_err(), "{key}={value}");
    }
    assert_eq!(same, before);
}

#[test]
fn the_four_sources_apply_in_priority_order_and_the_origin_says_which_won() {
    // file < saved < command line, key by key.
    let file = parse("mouse = false\nhide_stopped = true\n[logs]\ntail = 50\ntimestamps = true\n").unwrap();
    assert_eq!(file.set, ["hide_stopped", "logs.tail", "logs.timestamps", "mouse"]);
    let mut config = file.config.clone();
    let saved = crate::state::State { mouse: Some(true), timestamps: Some(false), ..Default::default() };
    saved.apply(&mut config);
    set_option(&mut config, "logs.timestamps", "true").unwrap(); // the command line
    assert!(config.mouse && config.hide_stopped && config.logs.timestamps);
    assert_eq!(config.logs.tail, 50);
    let (cli, saved_keys) = (vec!["logs.timestamps".to_owned()], saved.keys());
    let from = |key: &str| origin(key, &cli, &saved_keys, &file.set);
    assert_eq!(from("logs.timestamps"), "origin-cli");
    assert_eq!(from("mouse"), "origin-saved");
    assert_eq!(from("hide_stopped"), "origin-file");
    assert_eq!(from("stats.history"), "origin-default");
    // The older top-level `color` counts as `ui.color`.
    assert_eq!(parse("color = false").unwrap().set, ["ui.color"]);
    let shown = render_with_origins(&config, |key| Some(from(key).to_owned()));
    assert!(shown.contains("mouse = true  # origin-saved"), "{shown}");
    assert!(shown.contains("tail = 50  # origin-file") && shown.contains("history = 60  # origin-default"), "{shown}");
    // The comments do not break reading it back.
    assert_eq!(parse(&shown).unwrap().config, config);
}

#[test]
fn autosave_is_on_unless_the_file_says_otherwise() {
    assert!(parse("").unwrap().config.ui.autosave);
    assert!(!parse("[ui]\nautosave = false\n").unwrap().config.ui.autosave);
    assert!(parse("[ui]\nautosave = false\n").unwrap().unknown.is_empty());
    assert!(parse("[ui]\nautosave = 3\n").is_err());
}

#[test]
fn an_empty_file_is_the_defaults() {
    assert_eq!(parse("").unwrap(), Parsed::defaults());
}

#[test]
fn a_partial_file_changes_only_what_it_says() {
    let parsed = parse("hide_stopped = true\n[logs]\ntail = 50\n").unwrap();
    let expected =
        Config { hide_stopped: true, logs: LogsConfig { tail: 50, ..Config::default().logs }, ..Config::default() };
    assert_eq!(parsed.config, expected);
}

#[test]
fn a_full_file_sets_everything() {
    let source = "language = \"ca\"\nhide_stopped = true\nmouse = false\ncolor = false\n\
                  [logs]\ntimestamps = true\ntail = 1000\nsince = \"10m\"\n[stats]\nhistory = 120\n\
                  interval = 2.5\ndetail_interval = 30\ntable = false\n[ui]\nstatus = \"text\"\n";
    let parsed = parse(source).unwrap();
    assert_eq!(
        parsed.config,
        Config {
            language: Some("ca".into()),
            hide_stopped: true,
            show_self: false,
            mouse: false,
            color_mode: ColorMode::Never,
            color: false,
            logs: LogsConfig { timestamps: true, tail: 1000, since_secs: Some(600), ..Config::default().logs },
            stats: StatsConfig {
                history: 120,
                interval: Duration::from_secs_f64(2.5),
                detail_interval: Duration::from_secs(30),
                table: false,
            },
            ui: UiConfig { status: StatusStyle::Text, autosave: true },
            theme: crate::theme::Settings::default(),
            custom_commands: Vec::new(),
            keys: Keys::default(),
        }
    );
    assert!(parsed.unknown.is_empty());
}

#[test]
fn wrong_types_are_errors_with_the_line() {
    let error = format!("{:#}", parse("hide_stopped = true\n[logs]\ntail = \"many\"\n").unwrap_err());
    assert!(error.contains("line 3"), "{error}");
    let error = format!("{:#}", parse("mouse = [").unwrap_err());
    assert!(error.contains("invalid TOML"), "{error}");
    assert!(parse("[logs]\ntail = -1\n").is_err());
    assert!(parse("[logs]\nsince = \"soon\"\n").is_err());
}

#[test]
fn unknown_options_are_reported_not_fatal() {
    let parsed = parse("colour = \"red\"\n[logs]\ntail = 5\nwrap = true\n[extra]\nx = 1\n").unwrap();
    assert_eq!(parsed.config.logs.tail, 5);
    assert_eq!(parsed.unknown, ["colour", "extra", "logs.wrap"]);
}

#[test]
fn extreme_values_are_clamped() {
    let parsed = parse("[logs]\ntail = 9223372036854775807\n[stats]\nhistory = 0\n").unwrap();
    assert_eq!(parsed.config.logs.tail, LOG_CAPACITY);
    assert_eq!(parsed.config.stats.history, 2);
    assert_eq!(parse("[stats]\nhistory = 99999999\n").unwrap().config.stats.history, 3600);
    assert_eq!(parse("[logs]\ntail = 0\n").unwrap().config.logs.tail, 0);
}

#[test]
fn the_stats_intervals_are_seconds_with_bounds_and_the_table_can_be_turned_off() {
    let parsed = parse("[stats]\ninterval = 2.5\ndetail_interval = 10\ntable = false\n").unwrap();
    assert_eq!(parsed.config.stats.interval, Duration::from_secs_f64(2.5));
    assert_eq!(parsed.config.stats.detail_interval, Duration::from_secs(10));
    assert!(!parsed.config.stats.table);
    assert!(parsed.unknown.is_empty());
    // Zero is not "unlimited": it is out of range, and the file is rejected.
    for value in ["0", "-1", "0.5", "3600.5", "99999"] {
        let source = format!("[stats]\ninterval = {value}\n");
        assert!(parse(&source).is_err(), "{value}");
    }
    // Text is an error too, not silently ignored.
    assert!(parse("[stats]\ninterval = \"fast\"\n").is_err());
    assert!(parse("[stats]\ndetail_interval = true\n").is_err());
    // Decimals and the extremes are accepted, and `--print-config` round-trips.
    let parsed = parse("[stats]\ninterval = 1\ndetail_interval = 3600\n").unwrap();
    assert_eq!(
        (parsed.config.stats.interval, parsed.config.stats.detail_interval),
        (Duration::from_secs(1), Duration::from_secs(3600))
    );
    assert_eq!(parse(&render(&parsed.config)).unwrap().config, parsed.config);
}

#[test]
fn command_line_intervals_use_the_same_bounds_and_accept_decimals() {
    assert_eq!(parse_interval("5").unwrap(), Duration::from_secs(5));
    assert_eq!(parse_interval("2.5").unwrap(), Duration::from_secs_f64(2.5));
    assert_eq!(parse_interval("3600").unwrap(), Duration::from_secs(3600));
    for bad in ["", "0", "0.5", "3601", "fast", "5s"] {
        assert!(parse_interval(bad).is_err(), "{bad}");
    }
}

#[test]
fn a_rendered_configuration_parses_back_to_itself() {
    let source = "language = \"ca\"\nhide_stopped = true\n[logs]\ntail = 7\nsince = \"2h\"\n\
                  [[custom_commands]]\nname = \"A \\\"q\\\"\"\nkinds = [\"images\", \"volumes\"]\n\
                  command = [\"echo\", \"{{id}}\"]\nattach = true\n";
    let config = parse(source).unwrap().config;
    let again = parse(&render(&config)).unwrap();
    assert_eq!(again.config, config);
    assert!(again.unknown.is_empty());
    assert_eq!(parse(&render(&Config::default())).unwrap().config, Config::default());
}

#[test]
fn the_keys_section_remaps_actions() {
    let parsed = parse("[keys]\nquit = \"ctrl+x\"\nactions = \"F2\"\nbogus = \"z\"\n").unwrap();
    assert_eq!(parsed.unknown, ["keys.bogus"]);
    assert_eq!(parsed.config.keys.text(Action::Quit), "Ctrl+x");
    assert_eq!(parsed.config.keys.text(Action::Actions), "F2");
    assert_eq!(parsed.config.keys.text(Action::Help), "h");
    // Rendered keys parse back to the same configuration.
    assert_eq!(parse(&render(&parsed.config)).unwrap().config, parsed.config);
    let error = format!("{:#}", parse("[keys]\nquit = \"x\"\n").unwrap_err());
    assert!(error.contains("both use"), "{error}");
    assert!(parse("[keys]\nquit = \"nope\"\n").is_err());
    assert!(parse("[keys]\nquit = 3\n").is_err());
}

#[test]
fn confirm_destructive_cannot_be_turned_off() {
    let parsed = parse("confirm_destructive = false\n").unwrap();
    assert_eq!(parsed.config, Config::default());
    assert_eq!(parsed.unknown, ["confirm_destructive"]);
}

#[test]
fn custom_commands_are_read_in_order() {
    let source = "[[custom_commands]]\nname = \"Echo\"\nkinds = [\"containers\", \"images\", \"images\"]\n\
                  command = [\"echo\", \"{{name}}\"]\n\
                  [[custom_commands]]\nname = \"Top\"\nkinds = [\"volumes\"]\ncommand = [\"top\"]\nattach = true\n";
    let parsed = parse(source).unwrap();
    assert!(parsed.unknown.is_empty());
    let [echo, top] = parsed.config.custom_commands.as_slice() else { panic!("two commands expected") };
    assert_eq!(
        (echo.name.as_str(), echo.kinds.as_slice(), echo.attach),
        ("Echo", &[Kind::Containers, Kind::Images][..], false)
    );
    assert_eq!(echo.command, ["echo", "{{name}}"]);
    assert!(top.attach && top.kinds == [Kind::Volumes]);
}

#[test]
fn an_invalid_custom_command_is_an_error_with_context() {
    let bad = |body: &str| format!("{:#}", parse(&format!("[[custom_commands]]\n{body}")).unwrap_err());
    let error = bad("name = \"x\"\nkinds = [\"images\"]\n");
    assert!(error.contains("custom_commands #1") && error.contains("missing `command`"), "{error}");
    assert!(bad("name = \"x\"\nkinds = [\"images\"]\ncommand = []\n").contains("missing `command`"));
    assert!(bad("name = \"x\"\nkinds = [\"images\"]\ncommand = [\"\"]\n").contains("empty program"));
    assert!(bad("kinds = [\"images\"]\ncommand = [\"a\"]\n").contains("missing `name`"));
    assert!(bad("name = \"x\"\ncommand = [\"a\"]\n").contains("missing `kinds`"));
    assert!(bad("name = \"x\"\nkinds = [\"pods\"]\ncommand = [\"a\"]\n").contains("unknown kind"));
    // A command given as one string would need a shell: refused by the type.
    assert!(bad("name = \"x\"\nkinds = [\"images\"]\ncommand = \"ls -l\"\n").contains("invalid value"));
}

#[test]
fn durations_have_units() {
    assert_eq!(parse_duration("30").unwrap(), 30);
    assert_eq!(parse_duration("30s").unwrap(), 30);
    assert_eq!(parse_duration("2h").unwrap(), 7200);
    assert_eq!(parse_duration("1d").unwrap(), 86400);
    assert!(parse_duration("").is_err());
    assert!(parse_duration("5w").is_err());
}

#[test]
fn the_path_follows_xdg_then_home() {
    let p = |e, x, h| config_path(e, x, h);
    assert_eq!(p(Some("/x.toml"), Some("/xdg"), Some("/h")), Some("/x.toml".into()));
    assert_eq!(p(None, Some("/xdg"), Some("/h")), Some("/xdg/bitacle-node/config.toml".into()));
    assert_eq!(p(None, Some(""), Some("/h")), Some("/h/.config/bitacle-node/config.toml".into()));
    assert_eq!(p(None, None, None), None);
    // Relative values are ignored, as the XDG specification says.
    assert_eq!(p(None, Some("rel"), Some("/h")), Some("/h/.config/bitacle-node/config.toml".into()));
    assert_eq!(p(None, None, Some("rel")), None);
}

#[test]
fn a_missing_file_is_the_defaults_and_an_invalid_one_names_the_path() {
    let dir = std::env::temp_dir().join(format!("bitacle-node-config-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let missing = dir.join("none.toml");
    assert_eq!(read(&missing, false).unwrap().config, Config::default());
    assert!(read(&missing, true).is_err());
    let bad = dir.join("bad.toml");
    std::fs::write(&bad, "mouse = [").unwrap();
    let error = format!("{:#}", read(&bad, false).unwrap_err());
    assert!(error.contains("bad.toml"), "{error}");
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn the_theme_table_sets_the_preset_the_colors_and_the_border() {
    use ratatui::style::Color;
    let parsed =
        parse("[theme]\nname = \"Light\"\nborder_type = \"Rounded\"\nwarn = \"#102030\"\nheader = \"RED\"\n").unwrap();
    assert!(parsed.unknown.is_empty(), "{:?}", parsed.unknown);
    let theme = parsed.config.theme.theme();
    assert_eq!(theme.warn, Color::Rgb(0x10, 0x20, 0x30));
    assert_eq!(theme.header, Color::Red);
    assert_eq!(theme.border_type, ratatui::widgets::BorderType::Rounded);
    assert_eq!(theme.ok, crate::theme::Theme::light().ok);
    assert_eq!(parsed.set, ["theme.border_type", "theme.header", "theme.name", "theme.warn"]);
    assert_eq!(parse("").unwrap().config.theme.theme(), crate::theme::Theme::default());
}

#[test]
fn an_invalid_theme_value_keeps_the_default_and_is_reported_as_unknown() {
    let parsed =
        parse("[theme]\nwarn = \"mauve\"\nname = \"sepia\"\nborder_type = 3\naccent = \"red\"\nnothing = \"red\"\n")
            .unwrap();
    assert_eq!(parsed.unknown, ["theme.nothing", "theme.border_type", "theme.name", "theme.warn"]);
    let theme = parsed.config.theme.theme();
    let default = crate::theme::Theme::default();
    assert_eq!((theme.warn, theme.border_type, theme.ok), (default.warn, default.border_type, default.ok));
    assert_eq!(theme.accent, ratatui::style::Color::Red);
}

#[test]
fn the_command_line_theme_wins_over_the_file_and_bad_values_are_errors() {
    let mut config = parse("[theme]\nname = \"light\"\naccent = \"red\"\n").unwrap().config;
    set_option(&mut config, "theme.name", "dark").unwrap();
    set_option(&mut config, "theme.accent", "#00ff00").unwrap();
    assert_eq!(config.theme.preset, crate::theme::Preset::Dark);
    assert_eq!(config.theme.theme().accent, ratatui::style::Color::Rgb(0, 255, 0));
    let before = config.clone();
    for (key, value) in [("theme.accent", "mauve"), ("theme.name", "sepia"), ("theme.border_type", "wavy")] {
        assert!(set_option(&mut config, key, value).is_err(), "{key}");
    }
    assert_eq!(config, before);
}

#[test]
fn print_config_writes_the_theme_and_reads_back_the_same() {
    let mut config = Config::default();
    set_option(&mut config, "theme.name", "light").unwrap();
    set_option(&mut config, "theme.border_type", "thick").unwrap();
    set_option(&mut config, "theme.dim", "#808080").unwrap();
    let text = render(&config);
    assert!(text.contains("[theme]\nname = \"light\"\nborder_type = \"thick\"\n"), "{text}");
    let back = parse(&text).unwrap();
    assert!(back.unknown.is_empty(), "{:?}", back.unknown);
    assert_eq!(back.config.theme.theme(), config.theme.theme());
}
