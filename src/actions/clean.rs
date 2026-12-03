//! Cleaning (`D`): one menu with the prune of each kind of element and the cleaning tools.

use crate::tools::CLEAN_TOOLS;

use super::{CleanTool, Kind, MenuInput, Modal, Nav, Outcome, Snapshot, Target, navigate, target, tools};

/// The kinds that can be pruned, in the order of the prune menu.
pub const PRUNE_KINDS: [Kind; 4] = [Kind::Containers, Kind::Images, Kind::Volumes, Kind::Networks];

/// A prune the user has confirmed: exactly the elements that were shown, to be removed one by one. Private
/// field, so it can only be built by the confirmation.
#[derive(Clone, Debug, PartialEq)]
pub struct PruneConfirmed {
    pub kind: Kind,
    pub targets: Vec<Target>,
    pub(super) _private: (),
}

/// What a prune of this kind would remove, computed from the snapshot (what is shown is what is removed):
/// stopped containers, images no container uses (dangling ones included), volumes and non-predefined networks
/// without containers. A stopped container still counts as a user, so what it needs is never listed.
pub fn prune_candidates(snapshot: &Snapshot, kind: Kind) -> Vec<Target> {
    let unused = |id: &str| snapshot.containers_of(kind, id).is_empty();
    match kind {
        Kind::Containers => {
            snapshot.containers.iter().filter(|c| c.exited).map(|c| target(snapshot, kind, &c.id)).collect()
        }
        Kind::Images => {
            snapshot.images.iter().filter(|i| unused(&i.id)).map(|i| target(snapshot, kind, &i.id)).collect()
        }
        Kind::Volumes => {
            snapshot.volumes.iter().filter(|v| unused(&v.name)).map(|v| target(snapshot, kind, &v.name)).collect()
        }
        Kind::Networks => snapshot
            .networks
            .iter()
            .filter(|n| !n.is_predefined() && unused(&n.id))
            .map(|n| target(snapshot, kind, &n.id))
            .collect(),
        Kind::Services => Vec::new(),
    }
}

/// Space the prune frees, when it is known: only images report their size in the lists.
pub fn prune_size(snapshot: &Snapshot, targets: &[Target]) -> Option<u64> {
    let sizes: Vec<u64> = targets
        .iter()
        .filter(|t| t.kind == Kind::Images)
        .filter_map(|t| snapshot.images.iter().find(|i| i.id == t.id).map(|i| i.size))
        .collect();
    (!sizes.is_empty()).then(|| sizes.iter().sum())
}

/// An entry of the cleaning menu: the prune of one kind, or a cleaning tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanEntry {
    Prune(Kind),
    Tool(CleanTool),
}

/// The entries of the single cleaning menu, in order: the prunes by kind, then the tools.
pub const CLEAN_ENTRIES: [CleanEntry; 9] = [
    CleanEntry::Prune(PRUNE_KINDS[0]),
    CleanEntry::Prune(PRUNE_KINDS[1]),
    CleanEntry::Prune(PRUNE_KINDS[2]),
    CleanEntry::Prune(PRUNE_KINDS[3]),
    CleanEntry::Tool(CLEAN_TOOLS[0]),
    CleanEntry::Tool(CLEAN_TOOLS[1]),
    CleanEntry::Tool(CLEAN_TOOLS[2]),
    CleanEntry::Tool(CLEAN_TOOLS[3]),
    CleanEntry::Tool(CLEAN_TOOLS[4]),
];

/// Opens the cleaning menu.
pub fn open_clean() -> Modal {
    Modal::CleanMenu { cursor: 0 }
}

/// The confirmation of a tool, naming the daemon it runs on.
fn choose_tool(snapshot: &Snapshot, host: Option<&str>, tool: CleanTool) -> Modal {
    Modal::ToolConfirm { tool, host: host.map(str::to_owned), bytes: tools::known_size(snapshot, tool), armed: false }
}

/// Picks a kind in the prune menu: the confirmation with the list, or the «nothing to do» message.
fn choose_prune(snapshot: &Snapshot, kind: Kind) -> Modal {
    let targets = prune_candidates(snapshot, kind);
    if targets.is_empty() {
        return Modal::PruneEmpty { kind };
    }
    let bytes = prune_size(snapshot, &targets);
    Modal::PruneConfirm { kind, targets, bytes }
}

pub fn clean_menu_step(snapshot: &Snapshot, host: Option<&str>, modal: Modal, input: MenuInput) -> Outcome {
    let Modal::CleanMenu { cursor } = modal else { return Outcome::Close };
    match navigate(cursor, CLEAN_ENTRIES.len(), input) {
        Nav::Cursor(cursor) => Outcome::Keep(Modal::CleanMenu { cursor }),
        Nav::Chosen(i) => Outcome::Keep(match CLEAN_ENTRIES[i] {
            CleanEntry::Prune(kind) => choose_prune(snapshot, kind),
            CleanEntry::Tool(tool) => choose_tool(snapshot, host, tool),
        }),
        Nav::Close => Outcome::Close,
    }
}
