//! The work that runs in the background, outside the drawing loop: keeping the lists up to date, feeding the detail
//! panel and the statistics of the table, and running what the user confirmed. Each task reports with a `Msg`.

use std::collections::{HashMap, HashSet};
use std::io;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};
use bollard::Docker;
use bollard::container::LogOutput;
use bollard::models::{ContainerCpuStats, ContainerStatsResponse};
use bollard::query_parameters::EventsOptionsBuilder;
use futures_util::StreamExt;
use ratatui::crossterm::event::Event;
use tokio::sync::mpsc::UnboundedSender;
use tokio::task::JoinHandle;
use tokio::time::MissedTickBehavior;
use tokio::time::error::Elapsed;

use crate::actions::Confirmed;
use crate::app::DetailEvent;
use crate::compose::{self, ComposeEvent, Tool};
use crate::config::LogsConfig;
use crate::detail::{self, DetailKey, Subview};
use crate::events::{Backoff, DEBOUNCE, Debouncer, Link, SAFETY_REFRESH};
use crate::i18n::{t, t_args};
use crate::model::{Kind, Snapshot, VolumeSize};
use crate::stats::{self, Sample};
use crate::{docker, logsave, tools};

/// How often the process list is asked again.
const PROCESSES_REFRESH: Duration = Duration::from_secs(2);
/// A Docker call slower than this is reported as an error instead of waiting for it.
const DOCKER_TIMEOUT: Duration = Duration::from_secs(10);
/// Stopping waits for the container's own grace period (10 s by default), so an action gets longer than a read.
const ACTION_TIMEOUT: Duration = Duration::from_secs(60);

/// What wakes up the main loop.
pub enum Msg {
    Input(io::Result<Event>),
    /// The lists, for the connection with this number (see `Connection`): one to a server left behind is dropped.
    Snapshot(Connection, Result<Snapshot>),
    /// State of the link with the daemon events, for the connection with this number.
    Link(Connection, Link),
    /// From the task of the detail panel, with the key it was started for.
    Detail(DetailKey, DetailEvent),
    /// How a confirmed action ended; the lists were reloaded before this arrives.
    ActionDone(Result<()>),
    /// How a confirmed prune ended.
    PruneDone(docker::PruneReport),
    /// How a confirmed cleaning tool ended.
    ToolDone(tools::ToolReport),
    /// How a confirmed bulk action ended.
    BulkDone(docker::BulkReport),
    /// Whether and how Compose can be run here.
    ComposeTool(Option<Tool>),
    /// Output or end of a confirmed Compose command.
    Compose(ComposeEvent),
    /// A one-shot statistics answer of a container of the table, with the raw CPU counters it carries.
    TableSample(String, Sample, ContainerCpuStats),
    /// The sizes of the volumes, from a background `system df`.
    VolumeSizes(Connection, HashMap<String, VolumeSize>),
    /// Where the logs were saved, or why not.
    LogsSaved(Result<std::path::PathBuf, String>),
}

/// The number of a connection to a daemon: it grows each time the user switches server, so what was already on its
/// way from the old one can be told apart and dropped.
pub type Connection = u64;

fn timeout_message(limit: Duration) -> String {
    t_args("error-docker-timeout", &[("secs", (limit.as_secs() as i64).into())])
}

/// The table of a read cut after `DOCKER_TIMEOUT`, or what went wrong, for the panel.
fn table_event(result: Result<Result<docker::Grid>, Elapsed>) -> DetailEvent {
    match result {
        Ok(Ok((titles, rows))) => DetailEvent::Table { titles, rows },
        Ok(Err(e)) => DetailEvent::Error(format!("{e:#}")),
        Err(_) => DetailEvent::Error(timeout_message(DOCKER_TIMEOUT)),
    }
}

/// The lines of a read cut after `DOCKER_TIMEOUT`, or what went wrong, for the panel.
fn text_event(result: Result<Result<Vec<String>>, Elapsed>) -> DetailEvent {
    match result {
        Ok(Ok(lines)) => DetailEvent::Text(lines),
        Ok(Err(e)) => DetailEvent::Error(format!("{e:#}")),
        Err(_) => DetailEvent::Error(timeout_message(DOCKER_TIMEOUT)),
    }
}

/// One statistics answer of a container (not a stream), cut after `DOCKER_TIMEOUT`. `Ok(None)` when Docker closed
/// the stream without an answer.
async fn stats_once(
    docker: &Docker,
    id: &str,
) -> Result<Option<Result<ContainerStatsResponse, bollard::errors::Error>>, Elapsed> {
    tokio::time::timeout(DOCKER_TIMEOUT, async {
        std::pin::pin!(docker.stats(id, Some(docker::stats_one_shot_options()))).next().await
    })
    .await
}

/// An interval for polling that does not try to catch up after a slow answer. Its first tick is immediate.
fn poll_interval(period: Duration) -> tokio::time::Interval {
    let mut interval = tokio::time::interval(period);
    interval.set_missed_tick_behavior(MissedTickBehavior::Delay);
    interval
}

/// Reloads the lists and sends them; false when the app has quit. A slow daemon is reported, not waited for.
async fn reload(docker: &Docker, tx: &UnboundedSender<Msg>, connection: Connection) -> bool {
    let result = tokio::time::timeout(DOCKER_TIMEOUT, docker::fetch(docker))
        .await
        .unwrap_or_else(|_| Err(anyhow!(timeout_message(DOCKER_TIMEOUT))));
    tx.send(Msg::Snapshot(connection, result)).is_ok()
}

/// Follows the events of the daemon until the stream breaks; false when the app has quit. The lists are reloaded
/// once per burst of events, and every `SAFETY_REFRESH` anyway in case one was lost.
async fn watch(docker: &Docker, tx: &UnboundedSender<Msg>, connection: Connection) -> bool {
    let filters = HashMap::from([("type", vec!["container", "image", "volume", "network", "service"])]);
    let mut stream = std::pin::pin!(docker.events(Some(EventsOptionsBuilder::new().filters(&filters).build())));
    let mut debouncer = Debouncer::new(DEBOUNCE);
    let mut safety = tokio::time::interval_at(tokio::time::Instant::now() + SAFETY_REFRESH, SAFETY_REFRESH);
    safety.set_missed_tick_behavior(MissedTickBehavior::Delay);
    loop {
        let due = debouncer.deadline().map(tokio::time::Instant::from_std);
        tokio::select! {
            item = stream.next() => match item {
                Some(Ok(event)) => { debouncer.observe(&event, Instant::now()); }
                // An error or the end of the stream: the caller reconnects.
                _ => return true,
            },
            () = async { match due { Some(at) => tokio::time::sleep_until(at).await, None => std::future::pending().await } }, if due.is_some() => {
                if debouncer.take_due(Instant::now()) && !reload(docker, tx, connection).await {
                    return false;
                }
            }
            _ = safety.tick() => {
                if !reload(docker, tx, connection).await {
                    return false;
                }
            }
        }
    }
}

/// The innermost cause of an error: bollard wraps the real reason (a refused ssh login, a closed port) in several
/// generic layers («Error in the hyper legacy client: client error (Connect)») that only fill the footer.
fn root_cause(error: &(dyn std::error::Error + 'static)) -> String {
    let mut last = error;
    while let Some(next) = last.source() {
        last = next;
    }
    last.to_string()
}

/// Keeps the lists up to date in the background: it loads them, then reloads when the daemon says something
/// changed. If the connection is lost it retries with a growing wait and reports the state to the footer.
pub fn spawn_sync(docker: Docker, tx: UnboundedSender<Msg>, connection: Connection) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut backoff = Backoff::default();
        loop {
            let ping = tokio::time::timeout(DOCKER_TIMEOUT, docker.ping()).await;
            let reachable = matches!(ping, Ok(Ok(_)));
            // Why the daemon cannot be reached (a refused ssh login, a closed port...) goes to the footer: «reconnecting»
            // alone does not tell what to fix.
            let failure = match ping {
                Ok(Ok(_)) => None,
                Ok(Err(e)) => Some(anyhow!(root_cause(&e))),
                Err(_) => Some(anyhow!(timeout_message(DOCKER_TIMEOUT))),
            };
            if let Some(failure) = failure
                && tx.send(Msg::Snapshot(connection, Err(failure))).is_err()
            {
                return;
            }
            if reachable {
                backoff.reset();
                // Events that happened while disconnected are lost: reload from scratch.
                if tx.send(Msg::Link(connection, Link::Live)).is_err()
                    || !reload(&docker, &tx, connection).await
                    || !watch(&docker, &tx, connection).await
                {
                    return;
                }
            }
            let wait = backoff.next_delay();
            if tx.send(Msg::Link(connection, Link::Reconnecting(wait))).is_err() {
                return;
            }
            tokio::time::sleep(wait).await;
        }
    })
}

/// The background task that feeds the detail panel: at most one, aborted when the panel changes or the app quits.
#[derive(Default)]
pub struct DetailTask(Option<JoinHandle<()>>);

impl DetailTask {
    pub fn replace(&mut self, task: Option<JoinHandle<()>>) {
        if let Some(old) = std::mem::replace(&mut self.0, task) {
            old.abort();
        }
    }
}

impl Drop for DetailTask {
    fn drop(&mut self) {
        self.replace(None);
    }
}

/// The earliest log time as a UNIX timestamp for "the last `secs` seconds"; 0 (no limit) when there is none.
fn since_unix(secs: Option<u64>) -> i32 {
    let Some(secs) = secs else { return 0 };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    i32::try_from(now.saturating_sub(secs)).unwrap_or(i32::MAX)
}

/// Reads or follows what the panel shows, outside the drawing loop. A read is cut after `DOCKER_TIMEOUT`;
/// the log stream has no limit, it lives until the task is aborted.
pub fn spawn_detail(
    docker: Docker,
    key: DetailKey,
    logs: LogsConfig,
    stats_interval: Duration,
    tx: UnboundedSender<Msg>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let send = |event| tx.send(Msg::Detail(key.clone(), event)).is_ok();
        match (key.kind, key.sub) {
            // A service or a project has several containers: their logs and processes are merged.
            (_, Subview::ProjectLogs) | (Kind::Services, Subview::Logs) => {
                follow_merged_logs(&docker, &key, &logs, &tx).await;
            }
            (Kind::Services, Subview::Processes) => poll_service_processes(&docker, &key, send).await,
            (_, Subview::Logs) => follow_logs(&docker, &key, &logs, send).await,
            (_, Subview::Stats) => poll_stats(&docker, &key.id, stats_interval, send).await,
            (_, Subview::Processes) => poll_processes(&docker, &key.id, send).await,
            (_, Subview::History) => {
                send(table_event(tokio::time::timeout(DOCKER_TIMEOUT, docker::fetch_history(&docker, &key.id)).await));
            }
            _ => {
                send(text_event(tokio::time::timeout(DOCKER_TIMEOUT, docker::fetch_detail(&docker, &key)).await));
            }
        }
    })
}

/// Sends the log lines as they come, until the stream ends, fails or nobody listens.
async fn follow_logs(docker: &Docker, key: &DetailKey, logs: &LogsConfig, send: impl Fn(DetailEvent) -> bool) {
    let options = docker::log_options(key.timestamps, logs.tail, since_unix(logs.since_secs));
    let mut stream = std::pin::pin!(docker.logs(&key.id, Some(options)));
    while let Some(item) = stream.next().await {
        let event = match item {
            Ok(LogOutput::StdOut { message } | LogOutput::Console { message }) => {
                DetailEvent::Log { stderr: false, bytes: message.to_vec() }
            }
            Ok(LogOutput::StdErr { message }) => DetailEvent::Log { stderr: true, bytes: message.to_vec() },
            Ok(LogOutput::StdIn { .. }) => continue,
            Err(e) => {
                send(DetailEvent::Error(format!("{:#}", docker::explain(docker::Request::Other, "error-logs", e))));
                return;
            }
        };
        if !send(event) {
            return;
        }
    }
}

/// Follows the logs of several containers at once, one task each, and sends every chunk with the name of its
/// container: the panel puts the lines in order by time. A container that goes away (its stream ends or fails)
/// stops being followed and nothing else is affected. Aborting this task aborts all of them.
async fn follow_merged_logs(docker: &Docker, key: &DetailKey, logs: &LogsConfig, tx: &UnboundedSender<Msg>) {
    // The time is always asked for: it is what the lines are ordered by (the panel hides it if the user wants).
    let (tail, since) = (logs.tail, since_unix(logs.since_secs));
    let mut followers = tokio::task::JoinSet::new();
    for (id, name) in key.containers.clone() {
        let (docker, tx, key) = (docker.clone(), tx.clone(), key.clone());
        followers.spawn(async move {
            let mut stream = std::pin::pin!(docker.logs(&id, Some(docker::log_options(true, tail, since))));
            while let Some(Ok(item)) = stream.next().await {
                let (stderr, message) = match item {
                    LogOutput::StdOut { message } | LogOutput::Console { message } => (false, message),
                    LogOutput::StdErr { message } => (true, message),
                    LogOutput::StdIn { .. } => continue,
                };
                let event = DetailEvent::SourceLog { source: name.clone(), stderr, bytes: message.to_vec() };
                if tx.send(Msg::Detail(key.clone(), event)).is_err() {
                    return;
                }
            }
        });
    }
    while followers.join_next().await.is_some() {}
}

/// `top` of every container of a service, asked again every few seconds and shown as one table. A container that
/// cannot answer (stopped, gone) just has no rows; only the failure of every one of them is an error.
async fn poll_service_processes(docker: &Docker, key: &DetailKey, send: impl Fn(DetailEvent) -> bool) {
    let mut interval = poll_interval(PROCESSES_REFRESH);
    loop {
        interval.tick().await;
        let asks = key.containers.iter().map(|(id, name)| async move {
            let answer = tokio::time::timeout(DOCKER_TIMEOUT, docker::fetch_processes(docker, id)).await;
            (name.clone(), answer)
        });
        let answers = futures_util::future::join_all(asks).await;
        let failures = answers.iter().filter(|(_, a)| !matches!(a, Ok(Ok(_)))).count();
        let event = if !answers.is_empty() && failures == answers.len() {
            match answers.into_iter().next() {
                Some((_, answer)) => table_event(answer),
                None => DetailEvent::Table { titles: Vec::new(), rows: Vec::new() },
            }
        } else {
            let parts = answers.into_iter().filter_map(|(name, a)| Some((name, a.ok()?.ok()?))).collect();
            let (titles, rows) = detail::group_processes(t("processes-container"), parts);
            DetailEvent::Table { titles, rows }
        };
        let failed = matches!(event, DetailEvent::Error(_));
        if !send(event) || failed {
            return;
        }
    }
}

/// One-shot reads: the first tick of the interval is immediate, so the panel gets a sample as soon as it opens.
/// Keeping a one-per-second stream just to throw samples away would waste the daemon.
async fn poll_stats(docker: &Docker, id: &str, period: Duration, send: impl Fn(DetailEvent) -> bool) {
    let mut previous: Option<ContainerCpuStats> = None;
    let mut interval = poll_interval(period);
    loop {
        interval.tick().await;
        let response = match stats_once(docker, id).await {
            Ok(Some(Ok(response))) => response,
            Ok(Some(Err(e))) => {
                send(DetailEvent::Error(format!("{:#}", docker::explain(docker::Request::Stats, "error-stats", e))));
                return;
            }
            Ok(None) => {
                send(DetailEvent::Error(t("error-stats")));
                return;
            }
            Err(_) => {
                send(DetailEvent::Error(timeout_message(DOCKER_TIMEOUT)));
                return;
            }
        };
        let sample = Sample::from_one_shot(&response, previous.as_ref());
        previous = response.cpu_stats;
        if !send(DetailEvent::Sample(sample)) {
            return;
        }
    }
}

/// `top` has no stream: ask again, so the list follows the container. The first failure ends it.
async fn poll_processes(docker: &Docker, id: &str, send: impl Fn(DetailEvent) -> bool) {
    let mut interval = poll_interval(PROCESSES_REFRESH);
    loop {
        interval.tick().await;
        let event = table_event(tokio::time::timeout(DOCKER_TIMEOUT, docker::fetch_processes(docker, id)).await);
        let failed = matches!(event, DetailEvent::Error(_));
        if !send(event) || failed {
            return;
        }
    }
}

/// The one-shot statistics of every running container of the table. Each container is asked once per interval;
/// the queries are spread over the interval (see `stats::due_batch`) so hundreds of containers do not hit the
/// daemon at the same instant. A container that is no longer wanted (another tab, a filter, stopped, gone) has
/// its query aborted and its state forgotten: coming back asks again immediately.
#[derive(Default)]
pub struct TableStats {
    /// Queries still running, by container id.
    tasks: HashMap<String, JoinHandle<()>>,
    /// When each wanted container was last asked (the moment the query started).
    last: HashMap<String, Instant>,
    /// The raw CPU counters of the last answer, to compute the next CPU percentage without `precpu_stats`.
    cpu: HashMap<String, ContainerCpuStats>,
}

impl TableStats {
    pub fn sync(&mut self, docker: &Docker, wanted: &[String], interval: Duration, tx: &UnboundedSender<Msg>) {
        let wanted_ids: HashSet<&str> = wanted.iter().map(String::as_str).collect();
        self.tasks.retain(|id, task| {
            if !wanted_ids.contains(id.as_str()) {
                task.abort();
                return false;
            }
            !task.is_finished()
        });
        self.last.retain(|id, _| wanted_ids.contains(id.as_str()));
        self.cpu.retain(|id, _| wanted_ids.contains(id.as_str()));
        let in_flight: HashSet<String> = self.tasks.keys().cloned().collect();
        let now = Instant::now();
        for id in stats::due_batch(now, &self.last, wanted, &in_flight, interval) {
            self.last.insert(id.clone(), now);
            let previous = self.cpu.get(&id).cloned();
            let task = spawn_table_stats(docker.clone(), id.clone(), previous, tx.clone());
            self.tasks.insert(id, task);
        }
    }

    /// Whether an id is still wanted. A late answer from a query that was already on its way when the tab changed
    /// is dropped instead of bringing statistics back.
    pub fn is_wanted(&self, id: &str) -> bool {
        self.last.contains_key(id)
    }

    pub fn remember_cpu(&mut self, id: &str, cpu: ContainerCpuStats) {
        if self.last.contains_key(id) {
            self.cpu.insert(id.to_owned(), cpu);
        }
    }
}

impl Drop for TableStats {
    fn drop(&mut self) {
        self.tasks.values().for_each(JoinHandle::abort);
    }
}

/// The background read of the volume sizes: one `system df` per interval while the table shows the column, never
/// two at once (it can take long with many volumes). Leaving the table forgets the clock: coming back asks again.
#[derive(Default)]
pub struct VolumeSizes {
    task: Option<JoinHandle<()>>,
    last: Option<Instant>,
    /// The connection the sizes are read from (see `Msg::VolumeSizes`).
    connection: Connection,
}

impl VolumeSizes {
    pub fn new(connection: Connection) -> Self {
        Self { task: None, last: None, connection }
    }

    pub fn sync(&mut self, docker: &Docker, wanted: bool, interval: Duration, tx: &UnboundedSender<Msg>) {
        if !wanted {
            self.task.take().inspect(JoinHandle::abort);
            self.last = None;
            return;
        }
        if self.task.as_ref().is_some_and(|task| !task.is_finished()) {
            return;
        }
        let now = Instant::now();
        if stats::due(now, self.last, interval) {
            self.last = Some(now);
            let (docker, tx, connection) = (docker.clone(), tx.clone(), self.connection);
            self.task = Some(tokio::spawn(async move {
                // A failed or slow read leaves "..." or the previous sizes; the next interval tries again.
                if let Ok(Ok(sizes)) = tokio::time::timeout(ACTION_TIMEOUT, docker::fetch_volume_sizes(&docker)).await {
                    let _ = tx.send(Msg::VolumeSizes(connection, sizes));
                }
            }));
        }
    }
}

impl Drop for VolumeSizes {
    fn drop(&mut self) {
        self.task.iter().for_each(JoinHandle::abort);
    }
}

/// Asks one container for a single statistics answer. A stopped or vanished container ends silently: no sample and
/// no visible error, and the next snapshot stops asking for it.
fn spawn_table_stats(
    docker: Docker,
    id: String,
    previous: Option<ContainerCpuStats>,
    tx: UnboundedSender<Msg>,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        if let Ok(Some(Ok(response))) = stats_once(&docker, &id).await {
            let sample = Sample::from_one_shot(&response, previous.as_ref());
            let cpu = response.cpu_stats.unwrap_or_default();
            let _ = tx.send(Msg::TableSample(id, sample, cpu));
        }
    })
}

/// Runs a confirmed action in the background, then reloads the lists and reports how it ended.
pub fn spawn_action(docker: Docker, connection: Connection, confirmed: Confirmed, tx: UnboundedSender<Msg>) {
    tokio::spawn(async move {
        let result = tokio::time::timeout(ACTION_TIMEOUT, docker::run_action(&docker, &confirmed))
            .await
            .unwrap_or_else(|_| Err(anyhow!(timeout_message(ACTION_TIMEOUT))));
        reload(&docker, &tx, connection).await;
        let _ = tx.send(Msg::ActionDone(result));
    });
}

/// Runs a confirmed prune, tool or bulk action in the background (one element at a time, see `docker::run_prune`
/// and the like), then reloads the lists and sends the report.
pub fn spawn_reporting(
    docker: Docker,
    connection: Connection,
    tx: UnboundedSender<Msg>,
    work: impl Future<Output = Msg> + Send + 'static,
) {
    tokio::spawn(async move {
        let report = work.await;
        reload(&docker, &tx, connection).await;
        let _ = tx.send(report);
    });
}

/// Looks for the Compose binary once, in the background.
pub fn spawn_compose_detect(tx: UnboundedSender<Msg>) {
    tokio::spawn(async move {
        let _ = tx.send(Msg::ComposeTool(compose::detect().await));
    });
}

/// Runs a confirmed command (Compose or custom) in the background, streaming its output to the panel.
pub fn spawn_compose(command: Vec<String>, env: Vec<(String, String)>, tx: UnboundedSender<Msg>) {
    tokio::spawn(async move {
        let emit = std::sync::Arc::new(move |event| {
            let _ = tx.send(Msg::Compose(event));
        });
        compose::run(command, env, emit).await;
    });
}

/// Writes the logs to a new file in a task, so the TUI is never blocked by the disk.
pub fn spawn_save_logs(dir: Option<std::path::PathBuf>, name: String, content: String, tx: UnboundedSender<Msg>) {
    tokio::spawn(async move {
        let xdg = std::env::var("XDG_DATA_HOME").ok();
        let home = std::env::var("HOME").ok();
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        let result = match dir.or_else(|| logsave::default_dir(xdg.as_deref(), home.as_deref())) {
            Some(dir) => logsave::save(dir, name, now, content).await.map_err(|e| format!("{e:#}")),
            None => Err(t("save-logs-no-dir")),
        };
        let _ = tx.send(Msg::LogsSaved(result));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn since_is_relative_to_now() {
        assert_eq!(since_unix(None), 0);
        assert!(since_unix(Some(60)) > 1_700_000_000);
        assert_eq!(since_unix(Some(u64::MAX)), 0);
    }
}
