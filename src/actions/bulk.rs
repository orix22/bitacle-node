//! Bulk actions (`b`): the same action on every container of a service, a Compose project or the table.

use super::{
    Action, Container, Kind, MenuInput, Modal, Nav, Outcome, Snapshot, Target, exec_available, navigate, target,
};

/// What the bulk actions can do, in the order of the menu. «Remove» only ever removes stopped containers.
pub const BULK_ACTIONS: [Action; 5] = [Action::Stop, Action::Restart, Action::Pause, Action::Unpause, Action::Remove];

/// Key of the text of an entry of the bulk actions menu.
pub fn bulk_label_key(action: Action) -> &'static str {
    match action {
        Action::Stop => "bulk-stop",
        Action::Restart => "bulk-restart",
        Action::Pause => "bulk-pause",
        Action::Unpause => "bulk-unpause",
        _ => "bulk-remove",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulkScope {
    /// Every container of a Compose project.
    Project,
    /// Every container of a Compose service.
    Service,
    /// The containers the table shows (after the filter).
    Visible,
}

/// A set of containers an action can be applied to, computed from the snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct BulkGroup {
    pub scope: BulkScope,
    /// Project or service name; empty for the visible ones.
    pub name: String,
    /// The containers of the group (kind `Containers`), in table order.
    pub members: Vec<Target>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BulkNote {
    /// There is no group to offer here.
    NoGroup,
    /// No container of the group is in a state the action applies to.
    NothingToDo,
}

/// A bulk action the user has confirmed. Private field: only the confirmation builds it.
#[derive(Clone, Debug, PartialEq)]
pub struct BulkConfirmed {
    pub action: Action,
    pub targets: Vec<Target>,
    pub(super) _private: (),
}

/// Whether the bulk action makes sense for the container in its current state.
pub fn bulk_applies(action: Action, c: &Container) -> bool {
    match action {
        Action::Stop => c.running, // a paused container runs too, and can be stopped
        Action::Restart | Action::Pause => exec_available(c.running, c.paused),
        Action::Unpause => c.paused,
        Action::Remove => c.exited,
        _ => false,
    }
}

fn members(snapshot: &Snapshot, keep: impl Fn(&Container) -> bool) -> Vec<Target> {
    snapshot.containers.iter().filter(|c| keep(c)).map(|c| target(snapshot, Kind::Containers, &c.id)).collect()
}

/// The groups offered for the selected element: its Compose service and project, and (in the table of
/// containers) the visible ones.
/// `selected` is the id of the selected element of a `kind` table; `visible` the ids that table shows.
pub fn bulk_offer(
    snapshot: &Snapshot,
    kind: Kind,
    selected: Option<&str>,
    visible: &[String],
) -> Result<Vec<BulkGroup>, BulkNote> {
    let service_id = match (kind, selected) {
        (Kind::Services, Some(id)) => Some(id),
        (Kind::Containers, Some(id)) => {
            snapshot.containers.iter().find(|c| c.id == id).and_then(|c| c.service.as_deref())
        }
        _ => None,
    };
    let mut groups = Vec::new();
    if let Some((project, name)) = service_id.and_then(|s| s.split_once('/')) {
        let prefix = format!("{project}/");
        let of_service = members(snapshot, |c| c.service.as_deref() == service_id);
        let of_project = members(snapshot, |c| c.service.as_deref().is_some_and(|s| s.starts_with(&prefix)));
        groups.push(BulkGroup { scope: BulkScope::Service, name: name.to_owned(), members: of_service });
        groups.push(BulkGroup { scope: BulkScope::Project, name: project.to_owned(), members: of_project });
    }
    if kind == Kind::Containers {
        groups.push(BulkGroup {
            scope: BulkScope::Visible,
            name: String::new(),
            members: members(snapshot, |c| visible.contains(&c.id)),
        });
    }
    groups.retain(|g| !g.members.is_empty());
    if !groups.is_empty() {
        return Ok(groups);
    }
    Err(BulkNote::NoGroup)
}

/// Opens the bulk menu (`b`): the groups, or the message saying why there are none.
pub fn open_bulk(snapshot: &Snapshot, kind: Kind, selected: Option<&str>, visible: &[String]) -> Modal {
    match bulk_offer(snapshot, kind, selected, visible) {
        Ok(groups) => Modal::BulkMenu { groups, cursor: 0 },
        Err(note) => Modal::BulkNote(note),
    }
}

/// The containers of the group the action applies to, by their state in the snapshot.
pub fn bulk_targets(snapshot: &Snapshot, group: &BulkGroup, action: Action) -> Vec<Target> {
    group
        .members
        .iter()
        .filter(|m| snapshot.containers.iter().any(|c| c.id == m.id && bulk_applies(action, c)))
        .cloned()
        .collect()
}

fn choose_bulk_action(snapshot: &Snapshot, group: BulkGroup, action: Action) -> Modal {
    let targets = bulk_targets(snapshot, &group, action);
    if targets.is_empty() {
        return Modal::BulkNote(BulkNote::NothingToDo);
    }
    Modal::BulkConfirm { group, action, targets }
}

pub fn bulk_menu_step(modal: Modal, input: MenuInput) -> Outcome {
    let Modal::BulkMenu { mut groups, cursor } = modal else { return Outcome::Close };
    match navigate(cursor, groups.len(), input) {
        Nav::Cursor(cursor) => Outcome::Keep(Modal::BulkMenu { groups, cursor }),
        Nav::Chosen(i) => Outcome::Keep(Modal::BulkActions { group: groups.swap_remove(i), cursor: 0 }),
        Nav::Close => Outcome::Close,
    }
}

pub fn bulk_actions_step(snapshot: &Snapshot, modal: Modal, input: MenuInput) -> Outcome {
    let Modal::BulkActions { group, cursor } = modal else { return Outcome::Close };
    match navigate(cursor, BULK_ACTIONS.len(), input) {
        Nav::Cursor(cursor) => Outcome::Keep(Modal::BulkActions { group, cursor }),
        Nav::Chosen(i) => Outcome::Keep(choose_bulk_action(snapshot, group, BULK_ACTIONS[i])),
        Nav::Close => Outcome::Close,
    }
}
