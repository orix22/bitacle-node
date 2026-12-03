//! Docker data and the relations between it. No Docker client and no terminal here, so it is all testable.

use crate::i18n::{column_text, t};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Images,
    Services,
    Containers,
    Volumes,
    Networks,
}

impl Kind {
    pub const ALL: [Kind; 5] = [Kind::Images, Kind::Services, Kind::Containers, Kind::Volumes, Kind::Networks];

    pub fn title(self) -> String {
        t(match self {
            Kind::Images => "tab-images",
            Kind::Services => "tab-services",
            Kind::Containers => "tab-containers",
            Kind::Volumes => "tab-volumes",
            Kind::Networks => "tab-networks",
        })
    }

    pub fn columns(self) -> Vec<String> {
        let keys: &[&'static str] = match self {
            Kind::Images => &["col-id", "col-tags", "col-size", "col-used-by"],
            Kind::Services => &["col-project", "col-service", "col-running"],
            Kind::Containers => &["col-id", "col-name", "col-image", "col-status", "col-ports"],
            Kind::Volumes => &["col-name", "col-driver", "col-size", "col-used-by"],
            Kind::Networks => &["col-name", "col-driver", "col-scope", "col-containers"],
        };
        keys.iter().map(|k| column_text(k)).collect()
    }

    /// How many columns the table can be sorted by: the containers have the statistics after the ordinary ones.
    pub fn sortable_columns(self) -> usize {
        self.columns().len() + if self == Kind::Containers { crate::stats::Stat::ALL.len() } else { 0 }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Image {
    /// Short id, without the `sha256:` prefix.
    pub id: String,
    pub tags: Vec<String>,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Container {
    pub id: String,
    /// Short id of its image, comparable with `Image::id`.
    pub image_id: String,
    pub name: String,
    /// The image as the user wrote it (a tag, or an id when the tag is gone).
    pub image: String,
    pub status: String,
    /// Docker's state (`running`, `exited`, `paused`...); empty when unknown.
    pub state: String,
    pub ports: String,
    /// The TCP ports it publishes on the host, for opening them in a browser.
    pub published: Vec<crate::web::Published>,
    pub running: bool,
    /// Stopped for good (`exited`) or never started (`created`): what a prune of containers removes.
    pub exited: bool,
    /// Running but frozen (`docker pause`): only unpausing makes sense.
    pub paused: bool,
    /// Compose service id (`project/service`), from the container labels.
    pub service: Option<String>,
    /// Names of the named volumes it mounts (bind mounts and tmpfs are not volumes).
    pub volumes: Vec<String>,
    /// Labels of the container: the Compose ones are the configuration of its service.
    pub labels: std::collections::BTreeMap<String, String>,
    /// Short ids of the networks it is attached to (the container is the only side that knows).
    pub networks: Vec<String>,
    /// Started with `--privileged` (only known for running containers: the list does not say, an inspect does).
    pub privileged: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Network {
    /// Short id.
    pub id: String,
    pub name: String,
    pub driver: String,
    pub scope: String,
}

/// Networks Docker creates itself and refuses to remove.
const PROTECTED_NETWORKS: [&str; 3] = ["bridge", "host", "none"];

impl Network {
    pub fn is_predefined(&self) -> bool {
        PROTECTED_NETWORKS.contains(&self.name.as_str())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Volume {
    pub name: String,
    pub driver: String,
    /// The volume list does not carry the size (only `system df` does, and that walks every volume), so it is
    /// `Pending` until a background df read fills it in.
    pub size: VolumeSize,
}

/// What is known of the size of a volume.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum VolumeSize {
    /// Not read yet ("..." in the table).
    #[default]
    Pending,
    /// The daemon answered -1: it did not measure it ("-").
    Unavailable,
    Bytes(u64),
}

impl VolumeSize {
    /// From the `Size` of `UsageData`: -1 (or any negative) means not measured.
    pub fn from_df(size: Option<i64>) -> Self {
        size.and_then(|n| u64::try_from(n).ok()).map_or(Self::Unavailable, Self::Bytes)
    }

    pub fn text(self) -> String {
        match self {
            Self::Pending => "...".to_owned(),
            Self::Unavailable => "-".to_owned(),
            Self::Bytes(n) => human_size(n),
        }
    }

    /// Sorting key: sizes as numbers, the unknown ones below every size.
    fn sort_number(self) -> u64 {
        match self {
            Self::Bytes(n) => n.saturating_add(1),
            _ => 0,
        }
    }
}

/// A Compose service (it only exists through the labels of its containers).
#[derive(Debug, Clone, PartialEq)]
pub struct Service {
    /// `project/service`.
    pub id: String,
    pub project: String,
    pub name: String,
}

impl Service {
    pub fn compose(project: &str, name: &str) -> Self {
        Self { id: service_id(project, name), project: project.to_owned(), name: name.to_owned() }
    }

    pub fn id(&self) -> String {
        self.id.clone()
    }
}

pub fn service_id(project: &str, service: &str) -> String {
    format!("{project}/{service}")
}

/// Everything read from Docker at one instant: relations only make sense within one snapshot.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Snapshot {
    pub images: Vec<Image>,
    pub services: Vec<Service>,
    pub containers: Vec<Container>,
    pub volumes: Vec<Volume>,
    pub networks: Vec<Network>,
}

impl Snapshot {
    /// Sorts every list (the order the tables show) and derives the services from the containers.
    pub fn new(mut images: Vec<Image>, mut containers: Vec<Container>, mut volumes: Vec<Volume>) -> Self {
        images.sort_by(|a, b| (a.tags.first(), &a.id).cmp(&(b.tags.first(), &b.id)));
        containers.sort_by(|a, b| a.name.cmp(&b.name));
        volumes.sort_by(|a, b| a.name.cmp(&b.name));
        let mut services: Vec<Service> = Vec::new();
        for id in containers.iter().filter_map(|c| c.service.as_deref()) {
            if let Some((project, name)) = id.split_once('/')
                && !services.iter().any(|s| s.id() == id)
            {
                services.push(Service::compose(project, name));
            }
        }
        services.sort_by_key(Service::id);
        Self { images, services, containers, volumes, networks: Vec::new() }
    }

    /// Adds the networks, in table order (by name).
    pub fn with_networks(mut self, mut networks: Vec<Network>) -> Self {
        networks.sort_by(|a, b| (&a.name, &a.id).cmp(&(&b.name, &b.id)));
        self.networks = networks;
        self
    }

    pub fn network(&self, id: &str) -> Option<&Network> {
        self.networks.iter().find(|n| n.id == id)
    }

    pub fn container(&self, id: &str) -> Option<&Container> {
        self.containers.iter().find(|c| c.id == id)
    }

    pub fn service(&self, id: &str) -> Option<&Service> {
        self.services.iter().find(|s| s.id == id)
    }

    /// Ids of every element of a kind, in table order.
    pub fn ids(&self, kind: Kind) -> Vec<String> {
        match kind {
            Kind::Images => self.images.iter().map(|i| i.id.clone()).collect(),
            Kind::Services => self.services.iter().map(Service::id).collect(),
            Kind::Containers => self.containers.iter().map(|c| c.id.clone()).collect(),
            Kind::Volumes => self.volumes.iter().map(|v| v.name.clone()).collect(),
            Kind::Networks => self.networks.iter().map(|n| n.id.clone()).collect(),
        }
    }

    /// The containers that use the image / belong to the service / are this container / mount the volume / are
    /// attached to the network.
    /// Stopped ones count: they still block removing the image or the volume.
    pub fn containers_of(&self, kind: Kind, id: &str) -> Vec<&Container> {
        self.containers
            .iter()
            .filter(|c| match kind {
                Kind::Images => c.image_id == id,
                Kind::Services => c.service.as_deref() == Some(id),
                Kind::Containers => c.id == id,
                Kind::Volumes => c.volumes.iter().any(|v| v == id),
                Kind::Networks => c.networks.iter().any(|n| n == id),
            })
            .collect()
    }

    /// Docker only links in one direction (a container knows its image and volumes), so every relation goes
    /// through the containers: the ids of `target` reached from the element `(kind, id)`, without repeats.
    pub fn related(&self, kind: Kind, id: &str, target: Kind) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for c in self.containers_of(kind, id) {
            let reached: Vec<&str> = match target {
                Kind::Images => vec![c.image_id.as_str()],
                Kind::Services => c.service.as_deref().into_iter().collect(),
                Kind::Containers => vec![c.id.as_str()],
                Kind::Volumes => c.volumes.iter().map(String::as_str).collect(),
                Kind::Networks => c.networks.iter().map(String::as_str).collect(),
            };
            for r in reached {
                if !out.iter().any(|o| o == r) {
                    out.push(r.to_owned());
                }
            }
        }
        out
    }

    /// The ids a table shows: all of the kind, or only those related to the `scope` element, in table order.
    pub fn items(&self, kind: Kind, scope: Option<(Kind, &str)>) -> Vec<String> {
        let all = self.ids(kind);
        match scope {
            None => all,
            Some((scope_kind, scope_id)) => {
                let related = self.related(scope_kind, scope_id, kind);
                all.into_iter().filter(|id| related.contains(id)).collect()
            }
        }
    }

    /// Short name of an element, for the path in the title.
    pub fn label(&self, kind: Kind, id: &str) -> String {
        match kind {
            Kind::Images => self.images.iter().find(|i| i.id == id).and_then(|i| i.tags.first().cloned()),
            Kind::Containers => self.containers.iter().find(|c| c.id == id).map(|c| c.name.clone()),
            Kind::Services | Kind::Volumes => None,
            Kind::Networks => self.network(id).map(|n| n.name.clone()),
        }
        .unwrap_or_else(|| id.to_owned())
    }

    /// Cells of the row of an element, in the order of `Kind::columns`. Empty if the element does not exist.
    pub fn row(&self, kind: Kind, id: &str) -> Vec<String> {
        let used_by = || self.containers_of(kind, id).len().to_string();
        match kind {
            Kind::Images => self.images.iter().find(|i| i.id == id).map_or(vec![], |i| {
                let tags = if i.tags.is_empty() { "<none>".to_owned() } else { i.tags.join(", ") };
                vec![i.id.clone(), tags, human_size(i.size), used_by()]
            }),
            Kind::Services => self.service(id).map_or(vec![], |s| {
                let containers = self.containers_of(kind, id);
                let running = format!("{}/{}", containers.iter().filter(|c| c.running).count(), containers.len());
                vec![s.project.clone(), s.name.clone(), running]
            }),
            Kind::Containers => self.containers.iter().find(|c| c.id == id).map_or(vec![], |c| {
                vec![c.id.clone(), c.name.clone(), c.image.clone(), c.status.clone(), c.ports.clone()]
            }),
            Kind::Volumes => self
                .volumes
                .iter()
                .find(|v| v.name == id)
                .map_or(vec![], |v| vec![v.name.clone(), v.driver.clone(), v.size.text(), used_by()]),
            Kind::Networks => {
                self.network(id).map_or(vec![], |n| vec![n.name.clone(), n.driver.clone(), n.scope.clone(), used_by()])
            }
        }
    }

    /// Stopped containers and services with nothing running are shown dimmed.
    pub fn dimmed(&self, kind: Kind, id: &str) -> bool {
        match kind {
            Kind::Containers => self.containers.iter().any(|c| c.id == id && !c.running),
            Kind::Services => !self.containers_of(kind, id).iter().any(|c| c.running),
            Kind::Images | Kind::Volumes | Kind::Networks => false,
        }
    }

    pub fn running_containers(&self) -> usize {
        self.containers.iter().filter(|c| c.running).count()
    }
}

/// The field a filter looks in: every cell, or one column that exists in the tab.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FilterField {
    #[default]
    All,
    Name,
    Image,
    Status,
    Ports,
}

impl FilterField {
    const ORDER: [FilterField; 5] =
        [FilterField::All, FilterField::Name, FilterField::Image, FilterField::Status, FilterField::Ports];

    /// The index in `Kind::columns` the field searches, or `None` for `All` and for fields the tab lacks.
    pub fn column(self, kind: Kind) -> Option<usize> {
        match (self, kind) {
            (FilterField::All, _) => None,
            (FilterField::Name, Kind::Images) => Some(1), // an image is named by its tags
            (FilterField::Name, Kind::Services) => Some(2),
            (FilterField::Name, Kind::Containers) => Some(1),
            (FilterField::Name, Kind::Volumes | Kind::Networks) => Some(0),
            (FilterField::Image, Kind::Containers) => Some(2),
            (FilterField::Status, Kind::Containers) => Some(3),
            (FilterField::Status, Kind::Services) => Some(3),
            (FilterField::Ports, Kind::Containers) => Some(4),
            _ => None,
        }
    }

    pub fn applies(self, kind: Kind) -> bool {
        self == FilterField::All || self.column(kind).is_some()
    }

    /// The next field the tab has, skipping the ones it lacks. Wraps around to `All`.
    pub fn next(self, kind: Kind) -> FilterField {
        let at = Self::ORDER.iter().position(|f| *f == self).unwrap_or(0);
        (1..=Self::ORDER.len())
            .map(|step| Self::ORDER[(at + step) % Self::ORDER.len()])
            .find(|f| f.applies(kind))
            .unwrap_or(FilterField::All)
    }

    /// The key of the translated name.
    pub fn label_key(self) -> &'static str {
        match self {
            FilterField::All => "filter-field-all",
            FilterField::Name => "filter-field-name",
            FilterField::Image => "filter-field-image",
            FilterField::Status => "filter-field-status",
            FilterField::Ports => "filter-field-ports",
        }
    }
}

/// What the user typed to narrow a table down (`/`), the field it looks in, and whether stopped elements are
/// hidden (`e`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Filter {
    pub text: String,
    pub field: FilterField,
    pub hide_stopped: bool,
}

impl Filter {
    pub fn is_active(&self) -> bool {
        !self.text.is_empty() || self.hide_stopped
    }

    /// The ids that pass the filter, in the same order.
    pub fn apply(&self, snapshot: &Snapshot, kind: Kind, ids: Vec<String>) -> Vec<String> {
        let ids = filter_items(snapshot, kind, ids, self.field, &self.text);
        if self.hide_stopped { ids.into_iter().filter(|id| !snapshot.dimmed(kind, id)).collect() } else { ids }
    }
}

/// Keeps the ids whose row contains `text`, ignoring case, in the cells of `field` (`All`: every cell; for
/// containers the values of the Compose labels count too). A field the tab lacks searches everywhere. An empty
/// `text` keeps everything. Pure: no Docker, no terminal.
pub fn filter_items(snapshot: &Snapshot, kind: Kind, ids: Vec<String>, field: FilterField, text: &str) -> Vec<String> {
    if text.is_empty() {
        return ids;
    }
    let needle = text.to_lowercase();
    let column = field.column(kind);
    ids.into_iter()
        .filter(|id| {
            let mut cells = snapshot.row(kind, id);
            if let Some(column) = column {
                return cells.get(column).is_some_and(|cell| cell.to_lowercase().contains(&needle));
            }
            if kind == Kind::Containers
                && let Some(c) = snapshot.containers.iter().find(|c| c.id == *id)
            {
                cells.extend(
                    c.labels.iter().filter(|(k, _)| k.starts_with("com.docker.compose.")).map(|(_, v)| v.clone()),
                );
            }
            cells.iter().any(|cell| cell.to_lowercase().contains(&needle))
        })
        .collect()
}

/// How a table is ordered: by the column (index in `Kind::columns`), ascending or descending.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sort {
    pub column: usize,
    pub descending: bool,
}

impl Sort {
    /// What pressing a column does: a new column sorts ascending, the same one flips to descending, and a third
    /// press removes the order (back to the default one).
    pub fn press(current: Option<Sort>, column: usize) -> Option<Sort> {
        match current {
            Some(s) if s.column == column && s.descending => None,
            Some(s) if s.column == column => Some(Sort { column, descending: true }),
            _ => Some(Sort { column, descending: false }),
        }
    }
}

/// What a column is compared by: sizes and counts as numbers (so 9 < 10), the rest as text without case.
#[derive(Debug, PartialEq, Eq, PartialOrd, Ord)]
enum SortKey {
    Number(u64),
    Text(String),
}

fn sort_key(snapshot: &Snapshot, kind: Kind, id: &str, column: usize) -> SortKey {
    let used_by = || SortKey::Number(snapshot.containers_of(kind, id).len() as u64);
    match (kind, column) {
        (Kind::Images, 2) => SortKey::Number(snapshot.images.iter().find(|i| i.id == id).map_or(0, |i| i.size)),
        (Kind::Images | Kind::Networks | Kind::Volumes, 3) => used_by(),
        (Kind::Volumes, 2) => {
            SortKey::Number(snapshot.volumes.iter().find(|v| v.name == id).map_or(0, |v| v.size.sort_number()))
        }
        (Kind::Services, 2) => {
            SortKey::Number(snapshot.containers_of(kind, id).iter().filter(|c| c.running).count() as u64)
        }
        (Kind::Containers, 3) => SortKey::Number(snapshot.container(id).map_or(0, crate::status::sort_rank)),
        _ => SortKey::Text(snapshot.row(kind, id).get(column).map_or_else(String::new, |c| c.to_lowercase())),
    }
}

/// Orders the ids by the column. Stable, so ties keep the order they came in, also when descending. Without a
/// sort, or with a column the table does not have, the ids are returned as they are. Pure: no Docker, no terminal.
pub fn sort_items(snapshot: &Snapshot, kind: Kind, mut ids: Vec<String>, sort: Option<Sort>) -> Vec<String> {
    let Some(sort) = sort.filter(|s| s.column < kind.columns().len()) else { return ids };
    let mut keyed: Vec<(SortKey, String)> =
        ids.drain(..).map(|id| (sort_key(snapshot, kind, &id, sort.column), id)).collect();
    keyed.sort_by(|a, b| if sort.descending { b.0.cmp(&a.0) } else { a.0.cmp(&b.0) });
    keyed.into_iter().map(|(_, id)| id).collect()
}

/// Size like `docker images`: decimal units, four significant digits ("142MB", "12.35kB").
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 6] = ["B", "kB", "MB", "GB", "TB", "PB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1000.0 && unit < UNITS.len() - 1 {
        value /= 1000.0;
        unit += 1;
    }
    let integer_digits = if value < 10.0 {
        1
    } else if value < 100.0 {
        2
    } else {
        3
    };
    let text = format!("{value:.*}", 4 - integer_digits);
    let text = if text.contains('.') { text.trim_end_matches('0').trim_end_matches('.') } else { &text };
    format!("{text}{}", UNITS[unit])
}

#[cfg(test)]
pub mod fixtures;
#[cfg(test)]
mod tests;
