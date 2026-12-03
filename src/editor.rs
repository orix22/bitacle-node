//! Opening a file in the user's editor (`$VISUAL`/`$EDITOR`) and noticing whether it changed. Building the
//! command, checking the file and comparing fingerprints are pure (or read-only) functions; the main loop runs
//! the editor with the terminal handed over, the same way as any other command that needs it.

use std::collections::hash_map::DefaultHasher;
use std::fs::OpenOptions;
use std::hash::{Hash, Hasher};
use std::path::Path;

use crate::i18n::t;

/// Splits an editor setting like `code -w` or `"my editor" --flag` into its arguments the way a POSIX shell would
/// (quotes and backslashes), without running a shell. A setting with an unclosed quote gives nothing: no editor is
/// guessed from it.
pub fn split_command(text: &str) -> Vec<String> {
    shlex::split(text).unwrap_or_default()
}

/// The command that edits `file`: `$VISUAL` first, then `$EDITOR` (an empty one counts as not set). The file is
/// always one argument of its own, spaces or not. `None` when no editor is defined: none is chosen in silence.
pub fn editor_command(visual: Option<&str>, editor: Option<&str>, file: &str) -> Option<Vec<String>> {
    [visual, editor].into_iter().flatten().find_map(|setting| {
        let mut command = split_command(setting);
        (!command.is_empty()).then(|| {
            command.push(file.to_owned());
            command
        })
    })
}

/// Whether the user can read and write the file (the paths of the labels may belong to root or to another
/// machine). Opening for writing without truncating changes nothing in the file.
pub fn check_editable(path: &Path) -> Result<(), String> {
    if !path.is_file() {
        return Err(std::io::Error::from(std::io::ErrorKind::NotFound).to_string());
    }
    OpenOptions::new().read(true).write(true).open(path).map(drop).map_err(|e| e.to_string())
}

/// A fingerprint of the content, to know whether the editor changed it. `None` when it cannot be read.
pub fn fingerprint(path: &Path) -> Option<u64> {
    let bytes = std::fs::read(path).ok()?;
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    Some(hasher.finish())
}

/// Whether the file is different after the editor: a file that vanished or cannot be read any more counts as
/// changed, so the validation shows what is wrong.
pub fn changed(before: Option<u64>, after: Option<u64>) -> bool {
    before != after
}

/// How an edit ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditResult {
    /// Neither `$VISUAL` nor `$EDITOR` is defined.
    NoEditor,
    /// The file cannot be read or written by this user (the reason).
    NotEditable(String),
    /// The editor could not be run (the reason).
    Failed(String),
    /// The file is the same: nothing to ask.
    Unchanged,
    /// It changed and `compose config -q` found errors (its output).
    Invalid(Vec<String>),
    /// It changed and `compose config -q` accepts it.
    Valid,
}

/// The settings files bitacle-node edits for the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsFile {
    Hosts,
    Config,
}

impl SettingsFile {
    /// The starting text of a file that does not exist yet: all comments, so it is valid as it is.
    pub fn template(self) -> String {
        let mut text = t(match self {
            Self::Hosts => "template-hosts",
            Self::Config => "template-config",
        });
        // Fluent drops the last newline; a file ends with one, so the editor starts on a clean line.
        text.push('\n');
        text
    }

    /// Syntax and value checks, with the same code that reads the file at start-up. `Ok` carries the keys that
    /// were not recognized; `Err` the reason (the first line says where, the last why).
    pub fn validate(self, text: &str) -> Result<Vec<String>, Vec<String>> {
        let result = match self {
            Self::Hosts => crate::hosts::parse(text).map(|p| p.unknown),
            Self::Config => crate::config::parse(text).map(|p| p.unknown),
        };
        result.map_err(|e| summarize(&format!("{e:#}")))
    }
}

/// The first and the last non-empty lines of an error: with a TOML error they are «where» and «why».
fn summarize(message: &str) -> Vec<String> {
    let lines: Vec<&str> = message.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    match (lines.first(), lines.last()) {
        (Some(first), Some(last)) if first != last => vec![(*first).to_owned(), (*last).to_owned()],
        (Some(first), _) => vec![(*first).to_owned()],
        _ => vec![String::new()],
    }
}

/// One edit of a settings file. It lives across «edit again» so that what the file was before the first edit
/// and what the user wrote last are never lost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SettingsEdit {
    pub file: SettingsFile,
    /// The content before the first edit (`Some(None)`: there was no file); `None` until it is read.
    #[allow(clippy::option_option, reason = "three states: unread, no file, file text")]
    pub backup: Option<Option<String>>,
    /// What the user wrote last, when it was invalid: the editor opens on it.
    pub draft: Option<String>,
}

impl SettingsEdit {
    pub fn new(file: SettingsFile) -> Self {
        Self { file, backup: None, draft: None }
    }
}

/// How an edit of a settings file ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsResult {
    NoEditor,
    NotEditable(String),
    Failed(String),
    Unchanged,
    /// The text is valid and stays in the file (the unknown keys are in the second field).
    Applied(String, Vec<String>),
    /// The text is not valid: the file went back to what it was and the text is kept in `SettingsEdit::draft`.
    Invalid(Vec<String>),
}

fn read_existing(path: &Path) -> Result<Option<String>, String> {
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// Writes a file that may not exist yet. `hosts.toml` names servers and key directories: only its owner can read it.
fn write_file(path: &Path, file: SettingsFile, text: &str) -> std::io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)?;
    }
    let mode = if file == SettingsFile::Hosts { 0o600 } else { 0o644 };
    let mut out = OpenOptions::new().write(true).create(true).truncate(true).mode(mode).open(path)?;
    out.write_all(text.as_bytes())
}

/// Brings the file back to what it was before the first edit: the old text, or no file at all.
fn restore(path: &Path, file: SettingsFile, backup: Option<&str>) {
    let _ = match backup {
        Some(text) => write_file(path, file, text),
        None => std::fs::remove_file(path),
    };
}

/// Opens the file with `run` (the editor), then reads it back and validates it. The file is **never** left
/// invalid: an invalid text goes back to `edit.draft` and the file to its backup. `run` gets the path.
pub fn edit_cycle(
    path: &Path,
    edit: &mut SettingsEdit,
    run: impl FnOnce(&Path) -> Result<(), String>,
) -> SettingsResult {
    let file = edit.file;
    let existing = match read_existing(path) {
        Ok(existing) => existing,
        Err(why) => return SettingsResult::NotEditable(why),
    };
    let backup = edit.backup.get_or_insert_with(|| existing.clone()).clone();
    // What the editor opens on: the last invalid text, the file, or a template when there is no file yet.
    let draft = edit.draft.take();
    let used_draft = draft.is_some();
    let opened = draft.or(existing.clone()).unwrap_or_else(|| file.template());
    if existing.as_deref() != Some(opened.as_str())
        && let Err(e) = write_file(path, file, &opened)
    {
        return SettingsResult::NotEditable(e.to_string());
    }
    let before = fingerprint(path);
    if let Err(why) = run(path) {
        restore(path, file, backup.as_deref());
        return SettingsResult::Failed(why);
    }
    let after = match read_existing(path) {
        Ok(Some(text)) => text,
        // The editor removed the file or it cannot be read: the validation says what is wrong.
        Ok(None) => String::new(),
        Err(why) => {
            restore(path, file, backup.as_deref());
            return SettingsResult::Failed(why);
        }
    };
    if !used_draft && !changed(before, fingerprint(path)) {
        // Nothing was saved: a template that was only opened must not stay behind.
        if backup.is_none() {
            restore(path, file, backup.as_deref());
        }
        return SettingsResult::Unchanged;
    }
    match file.validate(&after) {
        Ok(unknown) => SettingsResult::Applied(after, unknown),
        Err(errors) => {
            restore(path, file, backup.as_deref());
            edit.draft = Some(after);
            SettingsResult::Invalid(errors)
        }
    }
}

/// Runs the editor on the terminal as it is (the caller has given it up), waiting for it to end.
pub fn run_editor(command: &[String]) -> Result<(), String> {
    let (program, args) = command.split_first().ok_or_else(String::new)?;
    // The program is named in the error: «No such file or directory» alone does not say which editor is missing.
    let status = std::process::Command::new(program).args(args).status().map_err(|e| format!("{program}: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{program}: {status}")) }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn strs(args: &[String]) -> Vec<&str> {
        args.iter().map(String::as_str).collect()
    }

    #[test]
    fn the_editor_setting_becomes_arguments_without_a_shell() {
        assert_eq!(split_command("vim"), ["vim"]);
        assert_eq!(split_command("  code   -w "), ["code", "-w"]);
        assert_eq!(split_command("\"my editor\" --flag 'a b'"), ["my editor", "--flag", "a b"]);
        assert_eq!(split_command("ed ''"), ["ed", ""]);
        assert!(split_command("   ").is_empty());
        // A metacharacter is just text.
        assert_eq!(split_command("vim; rm -rf /"), ["vim;", "rm", "-rf", "/"]);
        assert_eq!(split_command("my\\ editor -n"), ["my editor", "-n"]);
        assert!(split_command("vim 'unclosed").is_empty());
    }

    #[test]
    fn the_file_is_one_argument_even_with_spaces() {
        let command = editor_command(None, Some("code -w"), "/srv/my shop/compose file.yaml").unwrap();
        assert_eq!(strs(&command), ["code", "-w", "/srv/my shop/compose file.yaml"]);
        let command = editor_command(Some("'/opt/my editor/ed'"), None, "/a/b.yaml").unwrap();
        assert_eq!(strs(&command), ["/opt/my editor/ed", "/a/b.yaml"]);
    }

    #[test]
    fn visual_wins_over_editor_and_none_means_no_editor() {
        assert_eq!(strs(&editor_command(Some("nano"), Some("vi"), "f").unwrap()), ["nano", "f"]);
        assert_eq!(strs(&editor_command(Some(""), Some("vi"), "f").unwrap()), ["vi", "f"]);
        assert_eq!(strs(&editor_command(Some("  "), Some("vi"), "f").unwrap()), ["vi", "f"]);
        // No default such as `vi` is ever picked in silence.
        assert_eq!(editor_command(None, None, "f"), None);
        assert_eq!(editor_command(Some(""), Some(" "), "f"), None);
    }

    fn temp_file(tag: &str, content: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("bitacle-node-editor-{tag}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("compose.yaml");
        std::fs::write(&file, content).unwrap();
        file
    }

    #[test]
    fn a_missing_file_is_not_editable() {
        assert!(check_editable(Path::new("/nonexistent/bitacle-node-test/compose.yaml")).is_err());
        let file = temp_file("dir", "x");
        assert!(check_editable(file.parent().unwrap()).is_err()); // a directory is not a file
        assert!(check_editable(&file).is_ok());
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    #[allow(unsafe_code, reason = "geteuid has no preconditions")]
    fn a_file_without_permission_is_not_editable() {
        use std::os::unix::fs::PermissionsExt;
        let file = temp_file("perm", "x");
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o444)).unwrap();
        // root writes anywhere, so the check only means something for other users.
        // SAFETY: `geteuid` has no preconditions.
        if unsafe { libc::geteuid() } != 0 {
            assert!(check_editable(&file).is_err());
        }
        std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o000)).unwrap();
        if unsafe { libc::geteuid() } != 0 {
            assert!(check_editable(&file).is_err());
            assert_eq!(fingerprint(&file), None);
        }
        let _ = std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o644));
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    #[test]
    fn a_change_of_content_is_detected_and_checking_writes_nothing() {
        let file = temp_file("change", "services: {}\n");
        let before = fingerprint(&file);
        assert!(before.is_some());
        assert!(check_editable(&file).is_ok());
        assert!(!changed(before, fingerprint(&file)), "the check must leave the file as it was");
        std::fs::write(&file, "services:\n  web: {}\n").unwrap();
        assert!(changed(before, fingerprint(&file)));
        // Saving the same text again is not a change.
        let after = fingerprint(&file);
        std::fs::write(&file, "services:\n  web: {}\n").unwrap();
        assert!(!changed(after, fingerprint(&file)));
        // A file that vanished counts as changed.
        std::fs::remove_file(&file).unwrap();
        assert!(changed(after, fingerprint(&file)));
        let _ = std::fs::remove_dir_all(file.parent().unwrap());
    }

    // ---- The settings files ----

    fn temp_dir(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("bitacle-node-settings-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// An «editor» that is a script: it appends `text` to the file it is given. It is run by `sh`, not executed
    /// itself: executing a file just written fails now and then with «Text file busy» when another test thread
    /// forks while the file is still open for writing.
    fn fake_editor(dir: &Path, text: &str) -> Vec<String> {
        let script = dir.join("fake-editor.sh");
        std::fs::write(&script, format!("printf '%s\\n' '{text}' >> \"$1\"\n")).unwrap();
        vec!["sh".to_owned(), script.display().to_string()]
    }

    fn run_fake(command: Vec<String>) -> impl FnOnce(&Path) -> Result<(), String> {
        move |path: &Path| {
            let mut command = command;
            command.push(path.display().to_string());
            run_editor(&command)
        }
    }

    #[test]
    fn the_templates_are_valid_as_they_are() {
        for file in [SettingsFile::Hosts, SettingsFile::Config] {
            let template = file.template();
            assert!(template.lines().all(|l| l.starts_with('#')), "{template}");
            assert_eq!(file.validate(&template), Ok(Vec::new()));
        }
    }

    #[test]
    fn validation_says_where_and_why_and_reports_unknown_keys() {
        let errors = SettingsFile::Config.validate("mouse = = true\n").unwrap_err();
        assert!(errors[0].contains("line 1"), "{errors:?}");
        assert!(SettingsFile::Hosts.validate("[hosts.a]\nurl = \"ftp://x\"\n").is_err());
        assert_eq!(SettingsFile::Config.validate("mouse = true\nbogus = 1\n"), Ok(vec!["bogus".to_owned()]));
    }

    #[test]
    fn a_missing_file_is_created_from_the_template_and_hosts_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = temp_dir("create");
        let command = fake_editor(&dir, "[hosts.a]\nurl = \"tcp://a:1\"");
        let path = dir.join("sub/hosts.toml");
        let mut edit = SettingsEdit::new(SettingsFile::Hosts);
        let result = edit_cycle(&path, &mut edit, run_fake(command));
        let text = std::fs::read_to_string(&path).unwrap();
        // The editor opened on the template, so its comments are still there.
        assert!(text.starts_with("# ") && text.ends_with("url = \"tcp://a:1\"\n"), "{text}");
        assert_eq!(result, SettingsResult::Applied(text, Vec::new()));
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_edit_that_changes_nothing_leaves_nothing_behind() {
        let dir = temp_dir("same");
        let path = dir.join("config.toml");
        let mut edit = SettingsEdit::new(SettingsFile::Config);
        let nothing = |_: &Path| Ok(());
        assert_eq!(edit_cycle(&path, &mut edit, nothing), SettingsResult::Unchanged);
        assert!(!path.exists(), "the template of a file that was never saved must go away");
        std::fs::write(&path, "mouse = false\n").unwrap();
        let mut edit = SettingsEdit::new(SettingsFile::Config);
        assert_eq!(edit_cycle(&path, &mut edit, nothing), SettingsResult::Unchanged);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "mouse = false\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_invalid_edit_restores_the_file_and_can_be_edited_again() {
        let dir = temp_dir("invalid");
        let path = dir.join("config.toml");
        std::fs::write(&path, "mouse = false\n").unwrap();
        let mut edit = SettingsEdit::new(SettingsFile::Config);
        let result = edit_cycle(&path, &mut edit, run_fake(fake_editor(&dir, "mouse = = 1")));
        let SettingsResult::Invalid(errors) = result else { panic!("{result:?}") };
        assert!(errors[0].contains("line 2"), "{errors:?}");
        // The file on disk is never the invalid one.
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "mouse = false\n");
        assert!(edit.draft.as_deref().unwrap().ends_with("mouse = = 1\n"));
        // Edit again: the editor opens on the draft; the user fixes it by rewriting the file.
        let fix = |p: &Path| std::fs::write(p, "mouse = true\n").map_err(|e| e.to_string());
        let result = edit_cycle(&path, &mut edit, fix);
        assert_eq!(result, SettingsResult::Applied("mouse = true\n".into(), Vec::new()));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "mouse = true\n");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn invalid_text_of_a_new_file_leaves_no_file_and_closing_the_draft_unsaved_stays_invalid() {
        let dir = temp_dir("new-invalid");
        let path = dir.join("hosts.toml");
        let mut edit = SettingsEdit::new(SettingsFile::Hosts);
        let result = edit_cycle(&path, &mut edit, run_fake(fake_editor(&dir, "[hosts.a]\nurl = 3")));
        assert!(matches!(result, SettingsResult::Invalid(_)), "{result:?}");
        assert!(!path.exists());
        // Leaving the editor without saving does not make the draft valid.
        let result = edit_cycle(&path, &mut edit, |_: &Path| Ok(()));
        assert!(matches!(result, SettingsResult::Invalid(_)));
        assert!(!path.exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_editor_that_fails_restores_the_file() {
        let dir = temp_dir("fail");
        let path = dir.join("config.toml");
        let mut edit = SettingsEdit::new(SettingsFile::Config);
        let result = edit_cycle(&path, &mut edit, |_: &Path| Err("boom".to_owned()));
        assert_eq!(result, SettingsResult::Failed("boom".into()));
        assert!(!path.exists());
        assert!(run_editor(&["/nonexistent/bitacle-node-editor".to_owned()]).is_err());
        assert!(run_editor(&["false".to_owned()]).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
