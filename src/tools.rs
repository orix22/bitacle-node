//! The cleaning tools of the «Tools» menu (`T`): the same operations as `docker builder prune`, `docker image prune
//! -a` and `docker system prune -a`, run through the API. Pure data and rules: what each tool does, which ones need
//! the reinforced confirmation and how a report becomes numbers. Docker itself is in `docker::run_tool`.

use crate::actions::Target;
use crate::model::{Kind, Snapshot};

/// A cleaning tool, in the order of the menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CleanTool {
    /// `docker builder prune`: the build cache nothing uses.
    BuilderPrune,
    /// `docker builder prune -a`: the whole build cache.
    BuilderPruneAll,
    /// `docker builder prune --filter until=24h`: only the cache older than a day.
    BuilderPruneOld,
    /// `docker image prune -a`: the images no container uses.
    ImagePruneAll,
    /// `docker system prune -a`: stopped containers, unused networks, unused images and the build cache.
    SystemPruneAll,
}

pub const CLEAN_TOOLS: [CleanTool; 5] = [
    CleanTool::BuilderPrune,
    CleanTool::BuilderPruneAll,
    CleanTool::BuilderPruneOld,
    CleanTool::ImagePruneAll,
    CleanTool::SystemPruneAll,
];

/// The `until` filter of `BuilderPruneOld`, as the daemon reads it (a Go duration).
pub const OLD_CACHE_AGE: &str = "24h";

impl CleanTool {
    /// Key of the text of the menu entry.
    pub fn label_key(self) -> &'static str {
        match self {
            CleanTool::BuilderPrune => "tools-builder-prune",
            CleanTool::BuilderPruneAll => "tools-builder-prune-all",
            CleanTool::BuilderPruneOld => "tools-builder-prune-old",
            CleanTool::ImagePruneAll => "tools-image-prune-all",
            CleanTool::SystemPruneAll => "tools-system-prune-all",
        }
    }

    /// Key of the question of the confirmation, which says what will be removed.
    pub fn confirm_key(self) -> &'static str {
        match self {
            CleanTool::BuilderPrune => "tools-confirm-builder-prune",
            CleanTool::BuilderPruneAll => "tools-confirm-builder-prune-all",
            CleanTool::BuilderPruneOld => "tools-confirm-builder-prune-old",
            CleanTool::ImagePruneAll => "tools-confirm-image-prune-all",
            CleanTool::SystemPruneAll => "tools-confirm-system-prune-all",
        }
    }

    /// The most dangerous tool asks twice: a single stray «yes» must not wipe the whole daemon.
    pub fn reinforced(self) -> bool {
        self == CleanTool::SystemPruneAll
    }
}

/// A tool the user has confirmed. Private field, so only the confirmation (`actions::confirm_step`) builds it.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolConfirmed {
    pub tool: CleanTool,
    _private: (),
}

impl ToolConfirmed {
    pub(crate) fn new(tool: CleanTool) -> Self {
        Self { tool, _private: () }
    }
}

/// The images a tool would remove, as far as the snapshot tells (those no container uses). Build cache sizes are not
/// in the lists, so they are not counted: the estimate is a lower bound, and only for the tools that touch images.
pub fn image_targets(snapshot: &Snapshot, tool: CleanTool) -> Vec<Target> {
    match tool {
        CleanTool::ImagePruneAll | CleanTool::SystemPruneAll => {
            crate::actions::prune_candidates(snapshot, Kind::Images)
        }
        _ => Vec::new(),
    }
}

/// Space the tool is known to free, when the snapshot can tell.
pub fn known_size(snapshot: &Snapshot, tool: CleanTool) -> Option<u64> {
    crate::actions::prune_size(snapshot, &image_targets(snapshot, tool))
}

/// What a run freed. Sums the `SpaceReclaimed` of each call that answered; a negative number (never expected) is 0.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ToolReport {
    pub freed: u64,
    /// `step: reason` of each call Docker refused; the other calls still ran.
    pub failed: Vec<String>,
}

impl ToolReport {
    pub fn add_reclaimed(&mut self, bytes: Option<i64>) {
        self.freed += u64::try_from(bytes.unwrap_or(0)).unwrap_or(0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::fixtures::snapshot;

    #[test]
    fn only_the_system_prune_is_reinforced() {
        let reinforced: Vec<_> = CLEAN_TOOLS.iter().filter(|t| t.reinforced()).collect();
        assert_eq!(reinforced, [&CleanTool::SystemPruneAll]);
    }

    #[test]
    fn every_tool_has_its_own_keys() {
        for (i, a) in CLEAN_TOOLS.iter().enumerate() {
            for b in &CLEAN_TOOLS[i + 1..] {
                assert_ne!(a.label_key(), b.label_key());
                assert_ne!(a.confirm_key(), b.confirm_key());
            }
        }
    }

    #[test]
    fn only_the_image_tools_have_a_known_list_and_size() {
        let s = snapshot();
        assert!(image_targets(&s, CleanTool::BuilderPrune).is_empty());
        assert_eq!(known_size(&s, CleanTool::BuilderPruneOld), None);
        assert_eq!(image_targets(&s, CleanTool::ImagePruneAll), image_targets(&s, CleanTool::SystemPruneAll));
        assert!(!image_targets(&s, CleanTool::ImagePruneAll).is_empty());
        assert!(known_size(&s, CleanTool::ImagePruneAll).is_some());
    }

    #[test]
    fn a_report_adds_what_each_call_freed() {
        let mut r = ToolReport::default();
        r.add_reclaimed(Some(100));
        r.add_reclaimed(None);
        r.add_reclaimed(Some(-5));
        r.add_reclaimed(Some(20));
        assert_eq!(r.freed, 120);
    }
}
