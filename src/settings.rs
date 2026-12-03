//! How the configuration is put together (file, saved state, command line, environment) and changed while running:
//! editing the settings files from inside the program and saving what the user changed.

use anyhow::{Context, Result};
use ratatui::DefaultTerminal;

use crate::app::App;
use crate::editor::{self, SettingsFile, SettingsResult};
use crate::i18n::{t, t_args};
use crate::{ansi, cli, config, handover, hosts, state};

/// What editing the settings from inside the program needs to know about how bitacle-node was started.
pub struct Settings<'a> {
    pub cli: &'a cli::Cli,
    pub config_path: Option<std::path::PathBuf>,
    pub hosts_path: Option<std::path::PathBuf>,
    /// Where the changes made inside the program are saved (`None` when there is no home), and what was saved.
    pub state_path: Option<std::path::PathBuf>,
    pub saved_state: state::State,
}

/// The command line wins over the file: applied after reading it, at start-up and after every edit.
pub fn apply_cli_overrides(config: &mut config::Config, cli: &cli::Cli) -> Result<()> {
    if cli.lang.is_some() {
        config.language.clone_from(&cli.lang);
    }
    if let Some(mode) = cli.color {
        config.color_mode = mode;
    }
    if let Some(status) = cli.status {
        config.ui.status = status;
    }
    if let Some(interval) = cli.stats_interval {
        config.stats.interval = interval;
    }
    if let Some(interval) = cli.stats_detail_interval {
        config.stats.detail_interval = interval;
    }
    if let Some(table) = cli.stats_table {
        config.stats.table = table;
    }
    if let Some(dir) = &cli.logs_dir {
        config.logs.dir = Some(config::validate_logs_dir(dir).context("--logs-dir")?);
    }
    // The options without a field of their own, in the order given.
    for (key, value) in &cli.sets {
        config::set_option(config, key, value).with_context(|| key.clone())?;
    }
    Ok(())
}

/// What depends on the environment and not on the file: whether there are colors. Also puts the theme in use.
pub fn finish_runtime(config: &mut config::Config) {
    use std::io::IsTerminal;
    let (no_color, term) = (std::env::var("NO_COLOR").ok(), std::env::var("TERM").ok());
    let env =
        ansi::ColorEnv { no_color: no_color.as_deref(), term: term.as_deref(), tty: std::io::stdout().is_terminal() };
    config.color = ansi::resolve_color(config.color_mode, env);
    crate::theme::set(config.theme.theme());
}

/// Opens `hosts.toml` or the configuration in the editor; a valid result is applied at once, an invalid one is
/// shown with the choice to edit again or discard (the file is never left invalid).
pub fn edit_settings(
    terminal: &mut DefaultTerminal,
    app: &mut App,
    mut edit: editor::SettingsEdit,
    settings: &Settings<'_>,
) {
    let path = match edit.file {
        SettingsFile::Hosts => settings.hosts_path.as_deref(),
        SettingsFile::Config => settings.config_path.as_deref(),
    };
    let Some(path) = path else {
        return app.on_settings_done(edit, SettingsResult::NotEditable(t("settings-no-path")));
    };
    let Some(command) = handover::editor_for(&path.display().to_string()) else {
        return app.on_settings_done(edit, SettingsResult::NoEditor);
    };
    let result = editor::edit_cycle(path, &mut edit, |_| {
        // The terminal stays cooked and the mouse is released while the editor runs, then both come back.
        handover::suspended(terminal, false, || editor::run_editor(&command))
    });
    match (&result, edit.file) {
        (SettingsResult::Applied(text, unknown), SettingsFile::Config) => match config::parse(text) {
            Ok(parsed) => {
                let mut config = parsed.config;
                // The file, then what was saved, then the command line: the same order as at start-up.
                settings.saved_state.apply(&mut config);
                if let Err(e) = apply_cli_overrides(&mut config, settings.cli) {
                    app.action_error = Some(format!("{e:#}"));
                    return;
                }
                finish_runtime(&mut config);
                app.apply_config(config, unknown);
            }
            Err(e) => app.action_error = Some(format!("{e:#}")),
        },
        (SettingsResult::Applied(text, _), SettingsFile::Hosts) => {
            if let Ok(parsed) = hosts::parse(text) {
                let entry = app.host_name.as_deref().and_then(|n| parsed.hosts.entries.iter().find(|e| e.name == n));
                let restart = app.host_name.is_some() && entry.map(|e| &e.url) != app.host_url.as_ref();
                app.hosts.clone_from(&parsed.hosts.entries);
                app.on_hosts_applied(parsed.hosts.entries.len(), restart);
            }
        }
        _ => app.on_settings_done(edit, result),
    }
}

/// Writes the state file if saving is on. A failure is a quiet notice in the footer, never a panic or an error.
pub fn save_state(app: &mut App, settings: &Settings<'_>, tracker: &mut state::Tracker) {
    let saved = tracker.take();
    let (true, Some(path)) = (app.config.ui.autosave, &settings.state_path) else { return };
    if let Err(e) = state::save(path, saved) {
        app.notice = Some(t_args("state-save-failed", &[("message", format!("{e:#}").into())]));
        app.redraw = true;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    #[test]
    fn the_command_line_wins_over_the_saved_state_and_is_never_saved() {
        let mut config = config::parse("mouse = true\n").unwrap().config;
        let saved = state::State { mouse: Some(false), color: Some(ansi::ColorMode::Never), ..Default::default() };
        saved.apply(&mut config);
        let cli = cli::parse_args(&["--mouse".to_owned(), "--color=always".to_owned()]).unwrap();
        apply_cli_overrides(&mut config, &cli).unwrap();
        assert!(config.mouse);
        assert_eq!(config.color_mode, ansi::ColorMode::Always);
        // `always` is not asked of the environment, whatever the terminal is.
        finish_runtime(&mut config);
        assert!(config.color);
        // What the program shows at the start is the starting point of the tracker: nothing is dirty, so the
        // forced values are not written.
        let mut app = App::with_config(config);
        let start = app.state();
        let mut tracker = state::Tracker::new(start.clone(), saved.clone());
        tracker.observe(app.state(), Instant::now());
        assert!(!tracker.pending());
        // Toggling the color inside the program is saved, and only that.
        app.config.color = !app.config.color;
        tracker.observe(app.state(), Instant::now());
        assert_eq!(
            tracker.take(),
            &state::State { mouse: Some(false), color: Some(ansi::ColorMode::Never), ..Default::default() }
        );
    }
}
