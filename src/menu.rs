//! The entries of the menu of an element, one list for the keyboard (`x`) and the right click, plus the small pure
//! pieces the extra entries need: the text to copy, the OSC 52 sequence and where a menu fits on the screen.

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use ratatui::layout::Rect;

use crate::actions::{self, Action};
use crate::compose::{self, Tool};
use crate::config::CustomCommand;
use crate::custom;
use crate::i18n::{t, t_args};
use crate::model::{FilterField, Kind, Snapshot};

/// What can be copied to the clipboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyField {
    Id,
    Name,
    Image,
}

/// One entry of the menu of an element.
#[derive(Clone, Debug, PartialEq)]
pub enum MenuEntry {
    Action(Action),
    /// The Compose menu of the element's project (`u`).
    Compose,
    /// The group actions (`b`).
    Bulk,
    /// The cleaning tools (`D`).
    Tools,
    /// The tab of the related elements of this kind (`i`/`s`/`c`/`v`/`n`).
    Jump(Kind),
    Copy(CopyField),
    /// Fill the filter of the tab: the field and the text.
    FilterBy(FilterField, String),
    /// Edit the user's own label of the element (`L`).
    Alias,
    Custom(CustomCommand),
    /// A key of the whole program (not of one element), listed in the general menu (`m`) with its key and text.
    Global(crate::keys::Action, String),
}

impl MenuEntry {
    pub fn label(&self) -> String {
        match self {
            MenuEntry::Action(a) => t(a.label_key()),
            MenuEntry::Compose => t("action-compose"),
            MenuEntry::Bulk => t("action-bulk"),
            MenuEntry::Tools => t("action-tools"),
            MenuEntry::Jump(kind) => t_args("action-jump", &[("kind", kind.title().into())]),
            MenuEntry::Copy(CopyField::Id) => t("action-copy-id"),
            MenuEntry::Copy(CopyField::Name) => t("action-copy-name"),
            MenuEntry::Copy(CopyField::Image) => t("action-copy-image"),
            MenuEntry::FilterBy(_, text) => t_args("action-filter-by", &[("value", text.as_str().into())]),
            MenuEntry::Alias => t("action-alias"),
            // The names of the custom commands are the user's own text, shown as written.
            MenuEntry::Custom(c) => c.name.clone(),
            MenuEntry::Global(_, label) => label.clone(),
        }
    }
}

/// The text a copy entry puts on the clipboard; `None` when the element has none of it.
pub fn copy_value(snapshot: &Snapshot, kind: Kind, id: &str, field: CopyField) -> Option<String> {
    let value = match field {
        CopyField::Id => id.to_owned(),
        CopyField::Name => snapshot.label(kind, id),
        CopyField::Image => custom::element_of(snapshot, kind, id).image,
    };
    (!value.is_empty()).then_some(value)
}

/// Every action that applies to the element, in the order of the menu: the built-in ones, Compose, the group
/// actions, the related tabs, copying, filtering and finally the custom commands. Entries that do not apply are
/// not there. With a remote daemon (`host`) the Compose entry follows the rules of `compose::availability`.
pub fn actions_for_element(
    snapshot: &Snapshot,
    kind: Kind,
    id: &str,
    custom_commands: &[CustomCommand],
    compose_tool: Option<Tool>,
    host: Option<&str>,
) -> Vec<MenuEntry> {
    if !snapshot.ids(kind).iter().any(|i| i == id) {
        return Vec::new();
    }
    // Going to something related comes first (it changes nothing), then what can be done, and the destructive
    // action last of those: a stray Enter on the first entry must never remove anything.
    let mut entries: Vec<MenuEntry> = Vec::new();
    for target in [Kind::Images, Kind::Services, Kind::Containers, Kind::Volumes, Kind::Networks] {
        if target != kind && !snapshot.related(kind, id, target).is_empty() {
            entries.push(MenuEntry::Jump(target));
        }
    }
    let available = actions::available(snapshot, kind, id);
    entries.extend(available.iter().filter(|a| !a.destructive()).copied().map(MenuEntry::Action));
    let remote_ok = host.is_none() || compose_tool == Some(Tool::Plugin);
    if compose_tool.is_some() && remote_ok && compose::context_of(snapshot, kind, id).is_some() {
        entries.push(MenuEntry::Compose);
    }
    if actions::bulk_offer(snapshot, kind, Some(id), &[id.to_owned()]).is_ok() {
        entries.push(MenuEntry::Bulk);
    }
    entries.push(MenuEntry::Tools);
    entries.extend(available.iter().filter(|a| a.destructive()).copied().map(MenuEntry::Action));
    entries.push(MenuEntry::Copy(CopyField::Id));
    // An image's name is its `repo:tag`, which is also its image: one entry (labelled as the image), not two. An
    // element whose name is just its ID (volumes, services, untagged images) gets no second ID entry either.
    let differs = |field| copy_value(snapshot, kind, id, field).filter(|v| v != id);
    if kind != Kind::Images && differs(CopyField::Name).is_some() {
        entries.push(MenuEntry::Copy(CopyField::Name));
    }
    if matches!(kind, Kind::Containers | Kind::Images)
        && let Some(image) = differs(CopyField::Image)
    {
        entries.push(MenuEntry::Copy(CopyField::Image));
        let field = if kind == Kind::Containers { FilterField::Image } else { FilterField::Name };
        entries.push(MenuEntry::FilterBy(field, image));
    }
    entries.push(MenuEntry::Alias);
    entries.extend(custom::for_kind(custom_commands, kind).into_iter().map(MenuEntry::Custom));
    entries
}

/// The OSC 52 sequence that asks the terminal to put `text` on the clipboard. Terminals that do not know it
/// ignore it, so the text just does not arrive (nothing here can tell).
pub fn osc52(text: &str) -> String {
    format!("\x1b]52;c;{}\x07", BASE64_STANDARD.encode(text))
}

/// Where a menu of `size` (width, height) opened at the pointer `at` goes: its corner at the pointer, shifted left
/// and up as much as needed to stay inside `screen`.
pub fn anchored(screen: Rect, at: (u16, u16), size: (u16, u16)) -> Rect {
    let (width, height) = (size.0.min(screen.width), size.1.min(screen.height));
    let x = at.0.clamp(screen.x, (screen.x + screen.width).saturating_sub(width));
    let y = at.1.clamp(screen.y, (screen.y + screen.height).saturating_sub(height));
    Rect::new(x, y, width, height)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::model::fixtures::snapshot;

    #[test]
    fn an_unknown_element_has_no_entries_and_copy_values_come_from_the_snapshot() {
        let s = snapshot();
        assert!(actions_for_element(&s, Kind::Containers, "nope", &[], None, None).is_empty());
        assert_eq!(copy_value(&s, Kind::Containers, "w1", CopyField::Id).as_deref(), Some("w1"));
        assert_eq!(copy_value(&s, Kind::Containers, "w1", CopyField::Name).as_deref(), Some("web"));
        assert_eq!(copy_value(&s, Kind::Volumes, "data", CopyField::Image), None);
    }

    #[test]
    fn copy_entries_are_never_duplicated() {
        let s = snapshot();
        for kind in [Kind::Images, Kind::Services, Kind::Containers, Kind::Volumes, Kind::Networks] {
            for id in s.ids(kind) {
                let entries = actions_for_element(&s, kind, &id, &[], None, None);
                let copies: Vec<_> = entries
                    .iter()
                    .filter_map(|e| match e {
                        MenuEntry::Copy(f) => Some((*f, copy_value(&s, kind, &id, *f))),
                        _ => None,
                    })
                    .collect();
                for (i, (_, v)) in copies.iter().enumerate() {
                    assert!(copies.iter().skip(i + 1).all(|(_, w)| w != v), "{kind:?} {id}: {copies:?}");
                }
                if kind == Kind::Images {
                    assert!(!entries.contains(&MenuEntry::Copy(CopyField::Name)));
                }
            }
        }
    }

    #[test]
    fn compose_is_offered_with_a_tool_and_remotely_only_with_the_plugin() {
        let s = snapshot();
        let has =
            |tool, host| actions_for_element(&s, Kind::Containers, "w1", &[], tool, host).contains(&MenuEntry::Compose);
        if compose::context_of(&s, Kind::Containers, "w1").is_some() {
            assert!(!has(None, None));
            assert!(has(Some(Tool::Plugin), None));
            assert!(has(Some(Tool::Plugin), Some("ssh://box")));
            assert!(!has(Some(Tool::Standalone), Some("ssh://box")));
        } else {
            assert!(!has(Some(Tool::Plugin), None));
        }
    }

    #[test]
    fn osc52_wraps_the_base64_text() {
        assert_eq!(osc52("foo"), "\x1b]52;c;Zm9v\x07");
    }

    #[test]
    fn a_menu_is_shifted_to_stay_inside_the_screen() {
        let screen = Rect::new(0, 0, 80, 24);
        assert_eq!(anchored(screen, (10, 5), (20, 6)), Rect::new(10, 5, 20, 6));
        assert_eq!(anchored(screen, (70, 5), (20, 6)), Rect::new(60, 5, 20, 6));
        assert_eq!(anchored(screen, (10, 22), (20, 6)), Rect::new(10, 18, 20, 6));
        assert_eq!(anchored(screen, (79, 23), (200, 100)), Rect::new(0, 0, 80, 24));
    }
}
