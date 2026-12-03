//! Everything that talks to Docker: reads the three lists at once and converts them to the model.

use anyhow::{Context, Result};
use bollard::Docker;
use bollard::errors::Error as DockerError;
use bollard::models::{
    ContainerSummary, ContainerSummaryStateEnum, ImageHistoryResponseItem, ImageSummary, PortSummary,
    PortSummaryTypeEnum,
};
use bollard::query_parameters::{
    DataUsageOptionsBuilder, InspectContainerOptions, InspectNetworkOptions, ListContainersOptionsBuilder,
    ListImagesOptionsBuilder, ListNetworksOptions, ListVolumesOptionsBuilder, LogsOptions, LogsOptionsBuilder,
    PruneBuildOptionsBuilder, PruneContainersOptions, PruneImagesOptionsBuilder, PruneNetworksOptions,
    RemoveContainerOptions, RemoveImageOptions, RemoveVolumeOptions, StatsOptions, StatsOptionsBuilder, TopOptions,
};
use serde::Serialize;
use std::collections::HashMap;

use crate::actions::{Action, BulkConfirmed, Confirmed, PruneConfirmed, Target};
use crate::detail::{DetailKey, Subview};
use crate::i18n::{ID, t, t_args};
use crate::model::{Container, Image, Kind, Network, Snapshot, Volume, VolumeSize, human_size, service_id};
use crate::tools::{CleanTool, OLD_CACHE_AGE, ToolConfirmed, ToolReport};
use crate::web::Published;

const COMPOSE_PROJECT: &str = "com.docker.compose.project";
const COMPOSE_SERVICE: &str = "com.docker.compose.service";

/// The text key of the errors of reaching the daemon itself (nothing answered, or not the way Docker does), which
/// are the usual ones with a remote host: unreachable, refused, no permission on the socket, TLS or SSH failing.
fn connection_error_key(error: &DockerError) -> Option<&'static str> {
    use std::io::ErrorKind;
    match error {
        DockerError::IOError { err } => match err.kind() {
            ErrorKind::PermissionDenied => Some("error-socket-permission"),
            ErrorKind::ConnectionRefused
            | ErrorKind::NotFound
            | ErrorKind::ConnectionReset
            | ErrorKind::ConnectionAborted
            | ErrorKind::NotConnected
            | ErrorKind::HostUnreachable
            | ErrorKind::NetworkUnreachable
            | ErrorKind::AddrNotAvailable
            | ErrorKind::BrokenPipe => Some("error-unreachable"),
            ErrorKind::TimedOut => Some("error-timeout"),
            _ => None,
        },
        DockerError::SocketNotFoundError(_) => Some("error-unreachable"),
        DockerError::HyperLegacyError { .. } => Some("error-unreachable"),
        DockerError::RequestTimeoutError => Some("error-timeout"),
        DockerError::UnsupportedURISchemeError { .. } => Some("error-host-scheme"),
        _ => None,
    }
}

/// What was being asked when Docker answered with an error: the same status code means different things.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Request {
    /// `top`: only a running container has processes.
    Processes,
    /// The statistics: only a running container has them.
    Stats,
    /// Anything else: logs, inspect, actions, removals.
    Other,
}

/// A readable text for the errors of the daemon that are known, `None` for the rest (they keep their raw text).
/// 409 is "wrong state": for live data it means the container is stopped or paused.
pub fn friendly_error(request: Request, error: &DockerError) -> Option<String> {
    if let Some(key) = connection_error_key(error) {
        return Some(t(key));
    }
    let DockerError::DockerResponseServerError { status_code, message } = error else { return None };
    let lower = message.to_lowercase();
    let live = matches!(request, Request::Processes | Request::Stats);
    let stopped = if request == Request::Stats { "error-stopped-stats" } else { "error-stopped" };
    let key = match (*status_code, request) {
        (409 | 500, _) if live && lower.contains("paused") => "error-paused",
        (409, _) if live => stopped,
        (500, _) if live && lower.contains("is not running") => stopped,
        (404, _) => "error-gone",
        (403, _) => "error-forbidden",
        (409, _) => "error-conflict",
        _ => return None,
    };
    Some(t(key))
}

/// `error` as the user should read it: the friendly text if there is one, else `context: raw error`.
pub fn explain(request: Request, context_key: &'static str, error: DockerError) -> anyhow::Error {
    match friendly_error(request, &error) {
        Some(text) => anyhow::anyhow!(text),
        None => anyhow::Error::new(error).context(t(context_key)),
    }
}

/// Reads images, containers and volumes together, so that the relations belong to one instant.
pub async fn fetch(docker: &Docker) -> Result<Snapshot> {
    // `all(true)`: stopped containers also keep an image or a volume from being removed.
    let containers = ListContainersOptionsBuilder::default().all(true).build();
    let images = ListImagesOptionsBuilder::default().build();
    let volumes = ListVolumesOptionsBuilder::default().build();
    let (containers, images, volumes, networks) = tokio::try_join!(
        async { docker.list_containers(Some(containers)).await.with_context(|| t("error-list-containers")) },
        async { docker.list_images(Some(images)).await.with_context(|| t("error-list-images")) },
        async { docker.list_volumes(Some(volumes)).await.with_context(|| t("error-list-volumes")) },
        async { docker.list_networks(None::<ListNetworksOptions>).await.with_context(|| t("error-list-networks")) },
    )?;
    // The list does not say who is privileged: ask the running ones (the only ones that can get a shell).
    let privileged = futures_util::future::join_all(containers.iter().map(|c| async {
        match (&c.id, c.state) {
            (Some(id), Some(ContainerSummaryStateEnum::RUNNING)) => is_privileged(docker, id).await,
            _ => false,
        }
    }))
    .await;
    let containers: Vec<Container> = containers
        .into_iter()
        .zip(privileged)
        .map(|(c, privileged)| Container { privileged, ..container_from_summary(c) })
        .collect();
    Ok(Snapshot::new(
        images.into_iter().map(image_from_summary).collect(),
        containers,
        volumes
            .volumes
            .unwrap_or_default()
            .into_iter()
            // The list may carry a size, but only a measured one; the df read (`fetch_volume_sizes`) is the source.
            .map(|v| Volume { size: VolumeSize::Pending, name: v.name, driver: v.driver })
            .collect(),
    )
    .with_networks(networks.into_iter().map(network_from_api).collect()))
}

/// Whether the container runs privileged. A failed inspect counts as not privileged: it only drives a warning.
async fn is_privileged(docker: &Docker, id: &str) -> bool {
    let inspect = docker.inspect_container(id, None::<InspectContainerOptions>);
    match inspect.await {
        Ok(c) => c.host_config.and_then(|h| h.privileged).unwrap_or(false),
        Err(_) => false,
    }
}

/// First 12 characters of an id, without the `sha256:` prefix (what `docker` shows).
fn short_id(id: &str) -> String {
    id.strip_prefix("sha256:").unwrap_or(id).chars().take(12).collect()
}

fn image_from_summary(i: ImageSummary) -> Image {
    // Untagged images list "<none>:<none>" in repo_tags on some daemons: drop it, the table shows "<none>".
    let tags = i.repo_tags.into_iter().filter(|t| t != "<none>:<none>").collect();
    // `ImageSummary::containers` is -1 when not computed: the counts come from the containers instead.
    Image { id: short_id(&i.id), tags, size: i.size.max(0) as u64 }
}

fn network_from_api(n: bollard::models::Network) -> Network {
    Network {
        id: short_id(&n.id.unwrap_or_default()),
        name: n.name.unwrap_or_default(),
        driver: n.driver.unwrap_or_default(),
        scope: n.scope.unwrap_or_default(),
    }
}

fn container_from_summary(c: ContainerSummary) -> Container {
    let labels: std::collections::BTreeMap<String, String> = c.labels.unwrap_or_default().into_iter().collect();
    let service = match (labels.get(COMPOSE_PROJECT), labels.get(COMPOSE_SERVICE)) {
        (Some(project), Some(service)) => Some(service_id(project, service)),
        _ => None,
    };
    let mut volumes: Vec<String> = c
        .mounts
        .unwrap_or_default()
        .into_iter()
        .filter(|m| m.typ.as_deref() == Some("volume"))
        .filter_map(|m| m.name)
        .collect();
    volumes.sort();
    volumes.dedup();
    // The summary keys its networks by name; the id inside is what `Network` is known by.
    let mut networks: Vec<String> = c
        .network_settings
        .and_then(|s| s.networks)
        .unwrap_or_default()
        .into_values()
        .filter_map(|e| e.network_id)
        .map(|id| short_id(&id))
        .collect();
    networks.sort();
    networks.dedup();
    Container {
        id: short_id(&c.id.unwrap_or_default()),
        image_id: short_id(&c.image_id.unwrap_or_default()),
        name: c.names.unwrap_or_default().first().map_or_default(|n| n.trim_start_matches('/').to_owned()),
        image: c.image.unwrap_or_default(),
        status: c.status.unwrap_or_default(),
        state: c.state.map_or_default(|s| s.to_string()),
        ports: format_ports(c.ports.as_deref().unwrap_or_default()),
        published: published_ports(c.ports.as_deref().unwrap_or_default()),
        // A paused container is not `running` for Docker's state, but it is still alive.
        running: matches!(c.state, Some(ContainerSummaryStateEnum::RUNNING | ContainerSummaryStateEnum::PAUSED)),
        paused: c.state == Some(ContainerSummaryStateEnum::PAUSED),
        exited: matches!(c.state, Some(ContainerSummaryStateEnum::EXITED | ContainerSummaryStateEnum::CREATED)),
        service,
        volumes,
        labels,
        networks,
        privileged: false,
    }
}

/// The TCP ports published on the host, one per host address.
fn published_ports(ports: &[PortSummary]) -> Vec<Published> {
    ports
        .iter()
        .filter(|p| p.typ == Some(PortSummaryTypeEnum::TCP))
        .filter_map(|p| {
            Some(Published { ip: p.ip.clone().unwrap_or_default(), private: p.private_port, public: p.public_port? })
        })
        .collect()
}

/// Formats ports like `docker ps` without the host IP: "8080->80/tcp" when published, "80/tcp" when only
/// exposed. Sorted by container port, numerically, and deduplicated, since Docker lists a published port once
/// per host IP (0.0.0.0 and ::).
fn format_ports(ports: &[PortSummary]) -> String {
    let mut keys: Vec<(u16, Option<u16>, String)> =
        ports.iter().map(|p| (p.private_port, p.public_port, p.typ.map_or_default(|t| t.to_string()))).collect();
    keys.sort();
    keys.dedup();
    keys.iter()
        .map(|(private, public, protocol)| {
            let public = public.map_or_default(|p| format!("{p}->"));
            let protocol = if protocol.is_empty() { String::new() } else { format!("/{protocol}") };
            format!("{public}{private}{protocol}")
        })
        .collect::<Vec<_>>()
        .join(", ")
}

/// Lines of the JSON of `value`, indented.
fn pretty_json(value: &impl Serialize) -> Result<Vec<String>> {
    let text = serde_json::to_string_pretty(value).context("formatting JSON")?;
    Ok(text.lines().map(str::to_owned).collect())
}

/// What a table of the panel is made of: the titles and the rows of cells.
pub type Grid = (Vec<String>, Vec<Vec<String>>);

/// One row per layer, like `docker history`: short id, size and the command, which can be as long as it wants.
fn history_table(items: &[ImageHistoryResponseItem]) -> Grid {
    let titles = vec![ID.to_owned(), t("history-size"), t("history-command")];
    let rows = items
        .iter()
        .map(|i| {
            let command = i.created_by.split_whitespace().collect::<Vec<_>>().join(" ");
            vec![short_id(&i.id), human_size(i.size.max(0) as u64), command]
        })
        .collect();
    (titles, rows)
}

/// Runs an action on its target. Never forces anything: Docker refuses to remove what is in use, and that error
/// is what the user sees. `confirmed` can only be built by the confirmation step of the interface.
pub async fn run_action(docker: &Docker, confirmed: &Confirmed) -> Result<()> {
    let Target { kind, id, .. } = &confirmed.target;
    let context = t(confirmed.action.label_key());
    match (kind, confirmed.action) {
        (Kind::Containers, Action::Start) => docker.start_container(id, None).await.map(|_| ()),
        (Kind::Containers, Action::Stop) => docker.stop_container(id, None).await.map(|_| ()),
        (Kind::Containers, Action::Restart) => docker.restart_container(id, None).await,
        (Kind::Containers, Action::Pause) => docker.pause_container(id).await,
        (Kind::Containers, Action::Unpause) => docker.unpause_container(id).await,
        (Kind::Containers, Action::Remove) => docker.remove_container(id, None::<RemoveContainerOptions>).await,
        (Kind::Images, Action::Remove) => docker.remove_image(id, None::<RemoveImageOptions>, None).await.map(|_| ()),
        (Kind::Volumes, Action::Remove) => docker.remove_volume(id, None::<RemoveVolumeOptions>).await,
        (Kind::Networks, Action::Remove) => docker.remove_network(id).await,
        // `actions::available` never offers anything else.
        _ => return Ok(()),
    }
    .map_err(|e| match friendly_error(Request::Other, &e) {
        Some(text) => anyhow::anyhow!("{context}: {text}"),
        None => anyhow::Error::new(e).context(context),
    })
}

/// `name: reason` of a failed element of a prune or bulk action.
fn failure_line(name: &str, error: &DockerError) -> String {
    format!("{name}: {}", friendly_error(Request::Other, error).unwrap_or_else(|| error.to_string()))
}

/// How a prune ended: what was removed and what Docker refused (usually because something started using it).
#[derive(Debug, Default)]
pub struct PruneReport {
    pub removed: usize,
    /// `name: reason` of each element that could not be removed.
    pub failed: Vec<String>,
}

/// Removes the confirmed elements one by one (never `prune_*`, which would also remove what was not shown) and
/// goes on after a failure. Nothing is forced.
pub async fn run_prune(docker: &Docker, confirmed: &PruneConfirmed) -> PruneReport {
    let mut report = PruneReport::default();
    for Target { kind, id, name } in &confirmed.targets {
        let result = match kind {
            Kind::Containers => docker.remove_container(id, None::<RemoveContainerOptions>).await,
            Kind::Images => docker.remove_image(id, None::<RemoveImageOptions>, None).await.map(|_| ()),
            Kind::Volumes => docker.remove_volume(id, None::<RemoveVolumeOptions>).await,
            Kind::Networks => docker.remove_network(id).await,
            Kind::Services => continue,
        };
        match result {
            Ok(()) => report.removed += 1,
            Err(e) => report.failed.push(failure_line(name, &e)),
        }
    }
    report
}

/// Runs a confirmed cleaning tool: the `prune` calls of the API (the tools are exactly those operations, and the
/// confirmation said so). `system prune -a` is the four calls, without volumes. A failed call is reported and the
/// next one still runs.
pub async fn run_tool(docker: &Docker, confirmed: &ToolConfirmed) -> ToolReport {
    let mut report = ToolReport::default();
    let tool = confirmed.tool;
    let build = matches!(
        tool,
        CleanTool::BuilderPrune | CleanTool::BuilderPruneAll | CleanTool::BuilderPruneOld | CleanTool::SystemPruneAll
    );
    let images = matches!(tool, CleanTool::ImagePruneAll | CleanTool::SystemPruneAll);
    if tool == CleanTool::SystemPruneAll {
        match docker.prune_containers(None::<PruneContainersOptions>).await {
            Ok(r) => report.add_reclaimed(r.space_reclaimed),
            Err(e) => report.failed.push(failure_line("containers", &e)),
        }
        if let Err(e) = docker.prune_networks(None::<PruneNetworksOptions>).await {
            report.failed.push(failure_line("networks", &e));
        }
    }
    if images {
        // Without `dangling=true` the API removes only untagged images; `dangling=false` is `-a`.
        let filters = HashMap::from([("dangling", vec!["false"])]);
        match docker.prune_images(Some(PruneImagesOptionsBuilder::new().filters(&filters).build())).await {
            Ok(r) => report.add_reclaimed(r.space_reclaimed),
            Err(e) => report.failed.push(failure_line("images", &e)),
        }
    }
    if build {
        let mut options = PruneBuildOptionsBuilder::new();
        match tool {
            // `docker builder prune` keeps what is in use: the API's default without `all`.
            CleanTool::BuilderPrune => {}
            CleanTool::BuilderPruneOld => {
                options = options.filters(&HashMap::from([("until", vec![OLD_CACHE_AGE])]));
            }
            _ => options = options.all(true),
        }
        match docker.prune_build(Some(options.build())).await {
            Ok(r) => report.add_reclaimed(r.space_reclaimed),
            Err(e) => report.failed.push(failure_line("build cache", &e)),
        }
    }
    report
}

/// How a bulk action ended.
#[derive(Debug, Default)]
pub struct BulkReport {
    pub done: usize,
    /// `name: reason` of each container the action failed on.
    pub failed: Vec<String>,
}

/// Runs the confirmed action on each container in turn, with the same calls as a single action, and goes on
/// after a failure. Nothing is forced. Only containers are ever in `confirmed`.
pub async fn run_bulk(docker: &Docker, confirmed: &BulkConfirmed) -> BulkReport {
    let mut report = BulkReport::default();
    for Target { id, name, .. } in &confirmed.targets {
        let result = match confirmed.action {
            Action::Stop => docker.stop_container(id, None).await.map(|_| ()),
            Action::Restart => docker.restart_container(id, None).await,
            Action::Pause => docker.pause_container(id).await,
            Action::Unpause => docker.unpause_container(id).await,
            Action::Remove => docker.remove_container(id, None::<RemoveContainerOptions>).await,
            // `actions::BULK_ACTIONS` has nothing else.
            _ => continue,
        };
        match result {
            Ok(()) => report.done += 1,
            Err(e) => report.failed.push(failure_line(name, &e)),
        }
    }
    report
}

/// The processes of a running container (the daemon answers 409 when it is not running).
pub async fn fetch_processes(docker: &Docker, id: &str) -> Result<Grid> {
    let top =
        docker.top_processes(id, None::<TopOptions>).await.map_err(|e| explain(Request::Processes, "error-top", e))?;
    Ok((top.titles.unwrap_or_default(), top.processes.unwrap_or_default()))
}

/// Options of a single statistics read. The table and the detail panel ask once per configured interval instead of
/// keeping a stream open: at 5 s (the default) a stream would make the daemon take four samples nobody reads.
/// `one_shot` keeps the answer immediate; the CPU percentage is computed from the previous answer (see `stats`).
pub fn stats_one_shot_options() -> StatsOptions {
    StatsOptionsBuilder::new().stream(false).one_shot(true).build()
}

/// What `docker system df` knows about a volume. Each is `None` when the daemon answers -1 ("not available").
#[derive(Debug, PartialEq)]
struct VolumeUsage {
    size: Option<u64>,
    ref_count: Option<u64>,
}

/// Finds the volume `name` among the items of the volume part of `system df`.
fn volume_usage(items: &[serde_json::Value], name: &str) -> Option<VolumeUsage> {
    let item = items.iter().find(|v| v["Name"] == name)?;
    let number = |field: &str| item["UsageData"][field].as_i64().and_then(|n| u64::try_from(n).ok());
    Some(VolumeUsage { size: number("Size"), ref_count: number("RefCount") })
}

/// The size of every volume of the volume part of `system df`, by name. -1 becomes `Unavailable`.
pub fn volume_sizes(items: &[serde_json::Value]) -> HashMap<String, VolumeSize> {
    items
        .iter()
        .filter_map(|v| Some((v["Name"].as_str()?.to_owned(), VolumeSize::from_df(v["UsageData"]["Size"].as_i64()))))
        .collect()
}

/// Reads the sizes of all the volumes with one `system df`. It walks every volume, so it is slow with many of them:
/// it runs in the background (see `tasks::VolumeSizes`) and never blocks the table.
pub async fn fetch_volume_sizes(docker: &Docker) -> Result<HashMap<String, VolumeSize>> {
    let options = DataUsageOptionsBuilder::new().verbose(true).build();
    let df = docker.df(Some(options)).await.with_context(|| t("error-usage"))?;
    Ok(volume_sizes(&df.volume_usage.and_then(|u| u.items).unwrap_or_default()))
}

fn usage_lines(usage: Option<VolumeUsage>) -> Vec<String> {
    let Some(usage) = usage else { return vec![t("usage-unknown")] };
    // The daemon only measures volumes that a container mounts: for the others the size is -1. Say so instead of
    // showing a bare "not available".
    if usage.size.is_none() && usage.ref_count.is_none_or(|n| n == 0) {
        return vec![t("usage-not-in-use")];
    }
    let size = usage.size.map_or_else(|| t("usage-unavailable"), human_size);
    let refs =
        usage.ref_count.map_or_else(|| t("usage-unavailable"), |n| t_args("usage-refs", &[("n", (n as i64).into())]));
    vec![t_args("usage-size", &[("size", size.into())]), refs]
}

/// Options of the log stream: the last lines first, then following. Both outputs, since a container
/// without a terminal separates them.
/// `since_unix` is the earliest log time (a UNIX timestamp), 0 for no limit.
pub fn log_options(timestamps: bool, tail: usize, since_unix: i32) -> LogsOptions {
    LogsOptionsBuilder::new()
        .follow(true)
        .stdout(true)
        .stderr(true)
        .tail(&tail.to_string())
        .since(since_unix)
        .timestamps(timestamps)
        .build()
}

/// The layers of an image, for the table of the History subview.
pub async fn fetch_history(docker: &Docker, id: &str) -> Result<Grid> {
    let history = docker.image_history(id).await.with_context(|| t("error-history"))?;
    Ok(history_table(&history))
}

/// The text of a subview that is read once (everything but the logs).
pub async fn fetch_detail(docker: &Docker, key: &DetailKey) -> Result<Vec<String>> {
    match (key.kind, key.sub) {
        (Kind::Containers, Subview::Inspect) => {
            let inspect = docker.inspect_container(&key.id, None).await.with_context(|| t("error-inspect"))?;
            pretty_json(&inspect)
        }
        (Kind::Images, Subview::Inspect) => {
            let inspect = docker.inspect_image(&key.id, None::<bollard::query_parameters::InspectImageOptions>).await;
            pretty_json(&inspect.with_context(|| t("error-inspect"))?)
        }
        (Kind::Volumes, Subview::Inspect) => {
            let inspect = docker.inspect_volume(&key.id).await.with_context(|| t("error-inspect"))?;
            pretty_json(&inspect)
        }
        (Kind::Networks, Subview::Inspect) => {
            let inspect = docker.inspect_network(&key.id, None::<InspectNetworkOptions>).await;
            pretty_json(&inspect.with_context(|| t("error-inspect"))?)
        }
        (Kind::Volumes, Subview::Usage) => {
            // Sizes are only in `system df`, and it walks everything: that is why it is asked on demand. Narrowing
            // it with `_type` is not possible, since bollard cannot URL-encode that list.
            let options = DataUsageOptionsBuilder::new().verbose(true).build();
            let df = docker.df(Some(options)).await.with_context(|| t("error-usage"))?;
            let items = df.volume_usage.and_then(|u| u.items).unwrap_or_default();
            Ok(usage_lines(volume_usage(&items, &key.id)))
        }
        _ => Ok(Vec::new()),
    }
}

#[cfg(test)]
mod tests;
