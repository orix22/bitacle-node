//! Custom commands: which ones apply to an element and the expansion of their templates. Pure; running them is
//! `compose::run` (output in a panel) or a session that leaves the TUI (`attach`). Arguments are expanded one by
//! one and stay one argument each, and no shell is ever involved, so a name with spaces or `;` is just a name.

use crate::config::CustomCommand;
use crate::model::{Kind, Snapshot};

/// The fields of the selected element a template can use. A field that does not apply to the kind is empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Element {
    pub id: String,
    pub name: String,
    pub image: String,
    pub project: String,
    pub service: String,
}

/// The commands that apply to `kind`, in the order of the file.
pub fn for_kind(commands: &[CustomCommand], kind: Kind) -> Vec<CustomCommand> {
    commands.iter().filter(|c| c.kinds.contains(&kind)).cloned().collect()
}

/// The fields of an element of the snapshot.
pub fn element_of(snapshot: &Snapshot, kind: Kind, id: &str) -> Element {
    let name = snapshot.label(kind, id);
    let mut element = Element { id: id.to_owned(), name: name.clone(), ..Element::default() };
    match kind {
        Kind::Containers => {
            if let Some(c) = snapshot.containers.iter().find(|c| c.id == id) {
                element.image.clone_from(&c.image);
                if let Some(service) = c.service.as_deref() {
                    (element.project, element.service) = match snapshot.service(service) {
                        Some(s) => (s.project.clone(), s.name.clone()),
                        None => service.split_once('/').map_or_default(|(p, s)| (p.to_owned(), s.to_owned())),
                    };
                }
            }
        }
        Kind::Images => element.image = name,
        Kind::Services => {
            if let Some(s) = snapshot.service(id) {
                (element.project, element.service) = (s.project.clone(), s.name.clone());
            }
        }
        Kind::Volumes | Kind::Networks => {}
    }
    element
}

/// Replaces the `{{field}}` placeholders of one argument. A single pass, so a value that looks like a placeholder
/// is not expanded again; an unknown placeholder stays as written.
fn expand_arg(template: &str, element: &Element) -> String {
    let mut out = String::new();
    let mut rest = template;
    while let Some(start) = rest.find("{{") {
        out.push_str(&rest[..start]);
        let after = &rest[start + 2..];
        let field = after.find("}}").and_then(|end| {
            let value = match &after[..end] {
                "id" => &element.id,
                "name" => &element.name,
                "image" => &element.image,
                "project" => &element.project,
                "service" => &element.service,
                _ => return None,
            };
            Some((value, end + 2))
        });
        if let Some((value, len)) = field {
            out.push_str(value);
            rest = &after[len..];
        } else {
            out.push_str("{{");
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// The command with the fields of the element in place: as many arguments as the template has.
pub fn expand(template: &[String], element: &Element) -> Vec<String> {
    template.iter().map(|arg| expand_arg(arg, element)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::fixtures::snapshot;

    fn element() -> Element {
        Element { id: "w1".into(), name: "my web; rm -rf /".into(), image: "nginx:1".into(), ..Element::default() }
    }

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn fields_are_replaced_and_missing_ones_are_empty() {
        let e = element();
        assert_eq!(expand(&args(&["echo", "{{id}}:{{image}}", "[{{project}}]"]), &e), ["echo", "w1:nginx:1", "[]"]);
        assert_eq!(expand(&args(&["{{service}}"]), &e), [""]);
    }

    #[test]
    fn a_value_with_spaces_or_shell_characters_stays_one_argument() {
        let out = expand(&args(&["echo", "{{name}}", "x={{name}}"]), &element());
        assert_eq!(out.len(), 3);
        assert_eq!(out[1], "my web; rm -rf /");
        assert_eq!(out[2], "x=my web; rm -rf /");
    }

    #[test]
    fn unknown_and_unbalanced_placeholders_stay_as_written() {
        let e = element();
        assert_eq!(
            expand(&args(&["{{nope}}", "{{id", "}}{{", "{{ id }}"]), &e),
            ["{{nope}}", "{{id", "}}{{", "{{ id }}"]
        );
        assert!(expand(&[], &e).is_empty());
    }

    #[test]
    fn a_value_is_never_expanded_again() {
        let e = Element { name: "{{id}}".into(), id: "SECRET".into(), ..Element::default() };
        assert_eq!(expand(&args(&["{{name}}"]), &e), ["{{id}}"]);
    }

    #[test]
    fn non_ascii_text_survives() {
        assert_eq!(expand(&args(&["é{{id}}ü{{"]), &element()), ["éw1ü{{"]);
    }

    fn command(name: &str, kinds: &[Kind]) -> CustomCommand {
        CustomCommand { name: name.into(), kinds: kinds.to_vec(), command: args(&["true"]), attach: false }
    }

    #[test]
    fn commands_are_filtered_by_kind_and_keep_the_file_order() {
        let all = [
            command("a", &[Kind::Containers, Kind::Images]),
            command("b", &[Kind::Volumes]),
            command("c", &[Kind::Containers]),
        ];
        let names = |kind| for_kind(&all, kind).into_iter().map(|c| c.name).collect::<Vec<_>>();
        assert_eq!(names(Kind::Containers), ["a", "c"]);
        assert_eq!(names(Kind::Images), ["a"]);
        assert_eq!(names(Kind::Volumes), ["b"]);
        assert!(names(Kind::Networks).is_empty());
    }

    #[test]
    fn the_element_comes_from_the_snapshot() {
        let s = snapshot();
        let c = element_of(&s, Kind::Containers, "w1");
        assert_eq!((c.id.as_str(), c.name.as_str()), ("w1", "web"));
        assert_eq!((c.project.as_str(), c.service.as_str()), ("shop", "web"));
        assert!(!c.image.is_empty());
        let i = element_of(&s, Kind::Images, "aaa");
        assert_eq!((i.name.as_str(), i.image.as_str(), i.service.as_str()), ("nginx:1", "nginx:1", ""));
        let v = element_of(&s, Kind::Volumes, "data");
        assert_eq!((v.id.as_str(), v.name.as_str()), ("data", "data"));
        assert_eq!(element_of(&s, Kind::Containers, "nope").id, "nope");
    }
}
