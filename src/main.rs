mod actions;
mod ansi;
mod app;
mod attach;
mod cli;
mod columns;
mod compose;
mod config;
mod custom;
mod detail;
mod docker;
mod editor;
mod events;
mod handover;
mod help;
mod host;
mod hosts;
mod i18n;
mod keys;
mod logfmt;
mod logsave;
mod menu;
mod model;
mod mouse;
mod selfid;
mod settings;
mod shell;
mod state;
mod stats;
mod status;
mod tasks;
mod terminal;
mod theme;
mod tools;
mod ui;
mod web;

use std::time::Instant;

use anyhow::{Context, Result};
use bollard::Docker;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{Event, KeyEventKind};
use tokio::sync::mpsc::{self, UnboundedReceiver, UnboundedSender};
use tokio::time::MissedTickBehavior;

use crate::actions::Action;
use crate::app::{App, DetailRequest, Effect};
use crate::i18n::{t, t_args};
use crate::settings::{Settings, apply_cli_overrides, edit_settings, finish_runtime, save_state};
use crate::tasks::{DetailTask, Msg, TableStats, VolumeSizes};

/// Does what the app asked for: in the background when it talks to Docker or to a command, here when it needs the
/// terminal (a shell, an editor), which it owns until it ends.
async fn run_effect(
    effect: Effect,
    terminal: &mut DefaultTerminal,
    app: &mut App,
    (docker, connection): (&Docker, tasks::Connection),
    tx: &UnboundedSender<Msg>,
    settings: &Settings<'_>,
) {
    match effect {
        Effect::Action(confirmed) if matches!(confirmed.action, Action::Shell | Action::Attach) => {
            // The session owns the terminal and the keyboard until it ends; the TUI comes back after it.
            let result = handover::open_session(terminal, docker, &confirmed.target.id, confirmed.action);
            app.action_error = result.err().map(|e| format!("{e:#}"));
        }
        Effect::Action(confirmed) => tasks::spawn_action(docker.clone(), connection, confirmed, tx.clone()),
        Effect::Prune(confirmed) => {
            let d = docker.clone();
            tasks::spawn_reporting(docker.clone(), connection, tx.clone(), async move {
                Msg::PruneDone(docker::run_prune(&d, &confirmed).await)
            });
        }
        Effect::Tool(confirmed) => {
            let d = docker.clone();
            tasks::spawn_reporting(docker.clone(), connection, tx.clone(), async move {
                Msg::ToolDone(docker::run_tool(&d, &confirmed).await)
            });
        }
        Effect::Bulk(confirmed) => {
            let d = docker.clone();
            tasks::spawn_reporting(docker.clone(), connection, tx.clone(), async move {
                Msg::BulkDone(docker::run_bulk(&d, &confirmed).await)
            });
        }
        Effect::Compose(confirmed) => tasks::spawn_compose(confirmed.command, confirmed.env, tx.clone()),
        // Custom commands always run on this machine, whatever daemon bitacle-node is looking at.
        Effect::Custom(confirmed) => tasks::spawn_compose(confirmed.command, Vec::new(), tx.clone()),
        Effect::Session(confirmed) => {
            // The command owns the terminal until it ends; the TUI comes back after it.
            let result = handover::run_in_terminal(terminal, &confirmed.command);
            app.on_session_done(result);
        }
        Effect::EditCompose(request) => {
            // The editor owns the terminal until it ends; then the file is validated and the TUI is back.
            let result = handover::edit_compose(terminal, &request).await;
            app.on_edit_done(&request, result);
        }
        Effect::EditSettings(edit) => edit_settings(terminal, app, edit, settings),
        // Opening a browser is quick: no need for a task.
        Effect::Open(url) => app.action_error = web::open(&url).err().map(|e| format!("{e:#}")),
        Effect::Copy(sequence) => {
            // OSC 52 goes straight to the terminal; one that does not know it ignores it.
            use std::io::Write;
            let mut out = std::io::stdout();
            let _ = out.write_all(sequence.as_bytes()).and_then(|()| out.flush());
        }
        Effect::SaveLogs(name, content) => {
            tasks::spawn_save_logs(app.config.logs.dir.clone(), name, content, tx.clone());
        }
        Effect::Terminal(command) => handover::set_mouse(command),
        // Swapping the connection needs the loop that owns it (see `run`).
        Effect::SwitchHost(_) => {}
    }
}

/// Connects to the server (checking the URL first): at start-up and when the user picks another one.
fn connect(chosen: &hosts::Resolved) -> Result<Docker> {
    let host = chosen.url.clone();
    if let Some(host) = &host
        && let Err(why) = host::check(host, chosen.tls_verify || std::env::var_os("DOCKER_TLS_VERIFY").is_some())
    {
        let shown = host::host_label(Some(host)).unwrap_or_else(|| host.clone());
        return Err(anyhow::anyhow!(t_args(why.key(), &[("host", shown.into())])).context(t("error-connect")));
    }
    match &host {
        Some(_) if chosen.from_env => Docker::connect_with_defaults(),
        Some(host) => Docker::connect_with_host(host),
        // This machine: its own socket, even when DOCKER_HOST points elsewhere (the servers menu chose it).
        None => Docker::connect_with_local_defaults(),
    }
    .map_err(|e| match docker::friendly_error(docker::Request::Other, &e) {
        Some(text) => anyhow::anyhow!(text).context(t("error-connect")),
        None => anyhow::Error::new(e).context(t("error-connect")),
    })
}

async fn run(
    terminal: &mut DefaultTerminal,
    app: &mut App,
    mut docker: Docker,
    mut sync: tokio::task::JoinHandle<()>,
    tx: &UnboundedSender<Msg>,
    mut rx: UnboundedReceiver<Msg>,
    settings: &Settings<'_>,
) -> Result<()> {
    let mut task = DetailTask::default();
    let mut table_stats = TableStats::default();
    // The number of the connection in use: messages from a server left behind are dropped (see `Connection`).
    let mut connection: tasks::Connection = 0;
    let mut volume_sizes = VolumeSizes::new(connection);
    let mut tracker = state::Tracker::new(app.state(), settings.saved_state.clone());
    // Wakes the scheduler even when no message arrives, so due queries are not tied to user input.
    let mut ticker = tokio::time::interval(stats::TICK);
    ticker.set_missed_tick_behavior(MissedTickBehavior::Delay);
    while !app.quit {
        let mut pending = false;
        // The panel is asked for only when the selection or the subview changed, never while drawing.
        match app.take_detail_request() {
            Some(DetailRequest::Start(key)) => {
                task.replace(Some(tasks::spawn_detail(
                    docker.clone(),
                    key,
                    app.config.logs.clone(),
                    app.config.stats.detail_interval,
                    tx.clone(),
                )));
                pending = true;
            }
            Some(DetailRequest::Cancel) => {
                task.replace(None);
                pending = true;
            }
            None => {}
        }
        for effect in app.take_effects() {
            pending = true;
            if let Effect::SwitchHost(choice) = effect {
                // Everything that talked to the old server stops; the new one is read from scratch.
                match connect(&choice) {
                    Ok(new) => {
                        sync.abort();
                        task.replace(None);
                        connection += 1;
                        table_stats = TableStats::default();
                        volume_sizes = VolumeSizes::new(connection);
                        docker = new;
                        sync = tasks::spawn_sync(docker.clone(), tx.clone(), connection);
                        app.switch_host(&choice);
                    }
                    Err(e) => app.action_error = Some(format!("{e:#}")),
                }
                continue;
            }
            run_effect(effect, terminal, app, (&docker, connection), tx, settings).await;
        }
        if pending {
            app.redraw = true;
        }
        // A tick only advances the scheduler: it must not redraw a table whose values did not change.
        if app.redraw {
            if std::mem::take(&mut app.clear_screen) {
                // Wipes what an outside process left on the screen: the next draw repaints every cell.
                terminal.clear()?;
            }
            terminal.draw(|frame| ui::draw(app, frame))?;
            app.redraw = false;
        }
        // What the user changed is saved after a second of quiet, never the selection or the filter text.
        if app.state_rebase {
            app.state_rebase = false;
            tracker.rebase(app.state());
        }
        tracker.observe(app.state(), Instant::now());
        if tracker.due(Instant::now()) {
            save_state(app, settings, &mut tracker);
        }
        // After drawing: what is on screen (columns, width) and the snapshot decide the queries.
        table_stats.sync(&docker, &app.wanted_table_stats(), app.config.stats.interval, tx);
        volume_sizes.sync(&docker, app.wants_volume_sizes(), app.config.stats.interval, tx);
        let msg = tokio::select! {
            msg = rx.recv() => msg,
            _ = ticker.tick() => continue,
        };
        match msg.with_context(|| t("error-event-sources"))? {
            Msg::Input(event) => {
                app.redraw = true;
                match event.with_context(|| t("error-read-events"))? {
                    Event::Key(key) if key.kind == KeyEventKind::Press => app.on_key(key.code, key.modifiers),
                    Event::Mouse(mouse) => app.on_mouse(mouse, Instant::now()),
                    // Any other event (a resize) only needs the redraw at the top of the loop.
                    _ => {}
                }
            }
            // What was already on its way from a server left behind is dropped.
            Msg::Snapshot(from, _) | Msg::Link(from, _) | Msg::VolumeSizes(from, _) if from != connection => {}
            Msg::Snapshot(_, result) => {
                app.on_snapshot(result);
                app.redraw = true;
            }
            Msg::Link(_, link) => {
                app.link = link;
                app.redraw = true;
            }
            Msg::Detail(key, event) => {
                if app.on_detail(&key, event) {
                    app.redraw = true;
                }
            }
            Msg::TableSample(id, sample, cpu) => {
                // A late answer for a tab or filter that no longer wants it is discarded.
                if table_stats.is_wanted(&id) {
                    table_stats.remember_cpu(&id, cpu);
                    if app.on_table_sample(&id, sample) {
                        app.redraw = true;
                    }
                }
            }
            Msg::VolumeSizes(_, sizes) => {
                if app.on_volume_sizes(&sizes) {
                    app.redraw = true;
                }
            }
            Msg::LogsSaved(result) => {
                app.on_logs_saved(result);
                app.redraw = true;
            }
            Msg::PruneDone(report) => {
                app.on_prune_done(&report);
                app.redraw = true;
            }
            Msg::ToolDone(report) => {
                app.on_tool_done(&report);
                app.redraw = true;
            }
            Msg::BulkDone(report) => {
                app.on_bulk_done(&report);
                app.redraw = true;
            }
            Msg::ComposeTool(tool) => {
                app.compose_tool = tool;
                app.redraw = true;
            }
            Msg::Compose(event) => {
                app.on_compose(event);
                app.redraw = true;
            }
            Msg::ActionDone(result) => {
                app.action_error = result.err().map(|e| format!("{e:#}"));
                app.redraw = true;
            }
        }
    }
    // On the way out: what changed less than a second ago is written too.
    tracker.observe(app.state(), Instant::now());
    if tracker.pending() {
        save_state(app, settings, &mut tracker);
    }
    Ok(())
}

#[tokio::main]
async fn main() -> Result<()> {
    // First of all, before the terminal or Docker: the arguments, and the language of the texts.
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cli = match cli::parse_args(&args) {
        Ok(cli) => cli,
        Err(error) => {
            eprintln!("{error}\n\n{}", t_args("cli-help", &[("version", env!("CARGO_PKG_VERSION").into())]));
            std::process::exit(2);
        }
    };
    // `--lang` is set first: the language can be set only once, so it wins over the configuration file.
    if let Some(lang) = &cli.lang {
        i18n::set_language(lang);
    }
    if cli.version {
        println!("bitacle-node {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if cli.list_languages {
        print!("{}", i18n::list_languages());
        return Ok(());
    }
    if cli.help {
        println!("{}", t_args("cli-help", &[("version", env!("CARGO_PKG_VERSION").into())]));
        return Ok(());
    }
    let mut parsed = config::load(cli.config.as_deref())?;
    // Priority: command line > what was saved inside the program > the file > defaults.
    let state_path =
        state::state_path(std::env::var("XDG_STATE_HOME").ok().as_deref(), std::env::var("HOME").ok().as_deref());
    if cli.reset_state
        && let Some(path) = &state_path
    {
        state::reset(path)?;
    }
    let (saved_state, state_problem) = match &state_path {
        Some(path) => state::load(path),
        None => (state::State::default(), None),
    };
    saved_state.apply(&mut parsed.config);
    apply_cli_overrides(&mut parsed.config, &cli)?;
    if let Some(language) = &parsed.config.language {
        i18n::set_language(language);
    }
    let (hosts_file, hosts_parsed) = hosts::load(cli.hosts_file.as_deref())?;
    if cli.list_hosts {
        print!("{}", hosts::list(&hosts_parsed.hosts));
        return Ok(());
    }
    // `--host` (a name from hosts.toml, or a URL) > DOCKER_HOST > `default` of hosts.toml > the local socket.
    let chosen = hosts::resolve(cli.host.as_deref(), std::env::var("DOCKER_HOST").ok().as_deref(), &hosts_parsed.hosts)
        .map_err(|e| {
            anyhow::anyhow!(t_args(
                "error-host-unknown",
                &[("name", e.name.into()), ("available", e.available.join(", ").into())]
            ))
        })?;
    if cli.print_config {
        let (file_keys, saved_keys, cli_keys) = (&parsed.set, saved_state.keys(), cli.keys());
        let origin = |key: &str| Some(t(config::origin(key, &cli_keys, &saved_keys, file_keys)));
        print!("{}", config::render_with_origins(&parsed.config, origin));
        let shown_state = state_path.as_ref().map_or_default(|p| p.display().to_string());
        println!("\n{}", t_args("print-state-file", &[("path", shown_state.into())]));
        let shown = hosts_file.as_ref().map_or_default(|p| p.display().to_string());
        println!("\n{}", t_args("print-hosts-file", &[("path", shown.into())]));
        let url = chosen.url.as_deref().map(|u| host::host_label(Some(u)).unwrap_or_else(|| u.to_owned()));
        let name = chosen.name.clone().unwrap_or_default();
        println!("{}", t_args("print-host", &[("name", name.into()), ("url", url.unwrap_or_default().into())]));
        return Ok(());
    }
    let host = chosen.url.clone();
    let docker = connect(&chosen)?;
    let (tx, rx) = mpsc::unbounded_channel();
    let sync = tasks::spawn_sync(docker.clone(), tx.clone(), 0);
    tasks::spawn_compose_detect(tx.clone());
    handover::init_mouse(parsed.config.mouse);
    finish_runtime(&mut parsed.config);
    let mut app = App::with_config(parsed.config);
    app.self_id = selfid::detect();
    let mut warnings: Vec<String> = app::unknown_options(&parsed.unknown).into_iter().collect();
    warnings.extend(hosts_parsed.unknown.iter().map(|k| t_args("hosts-unknown", &[("key", k.as_str().into())])));
    if let Some(file) = hosts_file.as_ref().filter(|f| f.exists()) {
        warnings.extend(hosts::permission_warnings(file, &hosts_parsed.hosts));
    }
    if let Some(why) = state_problem {
        let shown = state_path.as_ref().map_or_default(|p| p.display().to_string());
        warnings.push(t_args("state-corrupt", &[("path", shown.into()), ("message", why.into())]));
    }
    for warning in warnings {
        app.add_notice(warning);
    }
    app.apply_state(&saved_state);
    app.host_name = chosen.name.clone();
    app.host_url = chosen.url.clone();
    app.hosts.clone_from(&hosts_parsed.hosts.entries);
    app.web_host = web::remote_host(host.as_deref());
    app.remote_host = host.filter(|h| !host::is_local(Some(h)));
    let mut terminal = ratatui::init();
    // ratatui's panic hook restores the terminal but knows nothing of the mouse: release it first, always.
    let previous_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        handover::release_mouse();
        previous_hook(info);
    }));
    if let Err(e) = handover::enable_mouse() {
        // Do not leave the terminal in raw mode on the alternate screen because of an early error.
        handover::release_mouse();
        ratatui::restore();
        return Err(e).context(t("error-read-events"));
    }
    handover::spawn_input(tx.clone());
    let settings = Settings {
        cli: &cli,
        config_path: config::config_path(
            cli.config.clone().or_else(|| std::env::var("BITACLE_NODE_CONFIG").ok()).as_deref(),
            std::env::var("XDG_CONFIG_HOME").ok().as_deref(),
            std::env::var("HOME").ok().as_deref(),
        ),
        hosts_path: hosts_file,
        state_path,
        saved_state,
    };
    let result = run(&mut terminal, &mut app, docker, sync, &tx, rx, &settings).await;
    handover::release_mouse();
    ratatui::restore();
    result
}
