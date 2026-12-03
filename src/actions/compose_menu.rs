//! Compose (`u`, `R`): up, down, rebuild and restart of the project or service of the selection, and editing its
//! files.

use super::{
    ComposeAction, Context, Kind, MenuInput, Modal, Nav, Outcome, Snapshot, Tool, Unavailable, compose, navigate,
};

/// A Compose command the user has confirmed: exactly the command that was shown. Private field: only the
/// confirmation builds it.
#[derive(Clone, Debug, PartialEq)]
pub struct ComposeConfirmed {
    pub action: ComposeAction,
    pub project: String,
    pub command: Vec<String>,
    pub env: Vec<(String, String)>,
    pub(super) _private: (),
}

/// A Compose file to open in the editor, with what is needed to validate and apply it afterwards.
#[derive(Clone, Debug, PartialEq)]
pub struct EditRequest {
    pub tool: Tool,
    pub context: Context,
    pub path: String,
}

/// The editor for the chosen entry: straight away with one file, a choice with several.
fn start_edit(tool: Tool, context: Context) -> Outcome {
    match context.config_files.len() {
        0 => Outcome::Close,
        1 => {
            let path = context.config_files[0].clone();
            Outcome::EditCompose(EditRequest { tool, context, path })
        }
        _ => Outcome::Keep(Modal::ComposeFilePick { tool, context, cursor: 0 }),
    }
}

pub fn file_pick_step(modal: Modal, input: MenuInput) -> Outcome {
    let Modal::ComposeFilePick { tool, context, cursor } = modal else { return Outcome::Close };
    match navigate(cursor, context.config_files.len(), input) {
        Nav::Cursor(cursor) => Outcome::Keep(Modal::ComposeFilePick { tool, context, cursor }),
        Nav::Chosen(i) => {
            let path = context.config_files[i].clone();
            Outcome::EditCompose(EditRequest { tool, context, path })
        }
        Nav::Close => Outcome::Close,
    }
}

/// The confirmation of `up -d` for the whole project, offered after a valid edit.
pub fn apply_after_edit(tool: Tool, context: &Context) -> Modal {
    choose_compose(tool, context, None, ComposeAction::UpProject, Vec::new())
}

/// Opens the Compose menu (`u`) for the selected element, or the message saying why there is none.
pub fn open_compose(
    snapshot: &Snapshot,
    kind: Kind,
    selected: Option<&str>,
    tool: Option<Tool>,
    remote: Option<&str>,
    dir_exists: impl Fn(&str) -> bool,
) -> Modal {
    let context = selected.and_then(|id| compose::context_of(snapshot, kind, id));
    match compose::availability(tool, context, remote.is_some(), dir_exists) {
        Ok((tool, context)) => {
            let actions = compose::actions_for(&context, remote.is_some());
            Modal::ComposeMenu { tool, context, remote: remote.map(str::to_owned), actions, cursor: 0 }
        }
        Err(why) => Modal::ComposeNote(why),
    }
}

/// The confirmation of one Compose action, with the exact command.
fn choose_compose(
    tool: Tool,
    context: &Context,
    remote: Option<&str>,
    action: ComposeAction,
    volumes: Vec<String>,
) -> Modal {
    let invocation = compose::full_command(tool, context, action, remote);
    Modal::ComposeConfirm {
        action,
        project: context.project.clone(),
        command: invocation.command,
        env: invocation.env,
        volumes,
        armed: false,
    }
}

/// Opens the confirmation of a rebuild directly (`R`).
pub fn open_rebuild(
    snapshot: &Snapshot,
    kind: Kind,
    selected: Option<&str>,
    tool: Option<Tool>,
    remote: Option<&str>,
    dir_exists: impl Fn(&str) -> bool,
) -> Modal {
    match open_compose(snapshot, kind, selected, tool, remote, dir_exists) {
        Modal::ComposeMenu { tool, context, remote, actions, .. } if actions.contains(&ComposeAction::Rebuild) => {
            choose_compose(tool, &context, remote.as_deref(), ComposeAction::Rebuild, Vec::new())
        }
        // The rebuild needs the Compose files, which a remote daemon keeps on the other machine: say so.
        Modal::ComposeMenu { remote: Some(_), .. } => Modal::ComposeNote(Unavailable::NeedsFiles),
        // A project without a named service has nothing to rebuild one by one.
        Modal::ComposeMenu { .. } => Modal::ComposeNote(Unavailable::NoProject),
        other => other,
    }
}

/// Title of the output panel: the command that runs.
pub fn compose_title(confirmed: &ComposeConfirmed) -> String {
    compose::display_command(&confirmed.command)
}

pub fn compose_menu_step(snapshot: &Snapshot, modal: Modal, input: MenuInput) -> Outcome {
    let Modal::ComposeMenu { tool, context, remote, actions, cursor } = modal else { return Outcome::Close };
    match navigate(cursor, actions.len(), input) {
        Nav::Cursor(cursor) => Outcome::Keep(Modal::ComposeMenu { tool, context, remote, actions, cursor }),
        Nav::Chosen(i) => match actions[i] {
            ComposeAction::Edit => start_edit(tool, context),
            action => {
                // Only the one that removes volumes lists them: the user must see what is lost.
                let volumes =
                    if action.reinforced() { compose::project_volumes(snapshot, &context.project) } else { Vec::new() };
                Outcome::Keep(choose_compose(tool, &context, remote.as_deref(), action, volumes))
            }
        },
        Nav::Close => Outcome::Close,
    }
}
