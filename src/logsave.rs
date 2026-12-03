//! Saving the logs of a container to a file. The naming, the format and the choice of directory are pure and
//! tested; only `save` touches the disk. Nothing is ever overwritten and nothing is written outside the
//! directory of logs.

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use time::OffsetDateTime;
use tokio::io::AsyncWriteExt;

use crate::detail::LogLine;

/// Longest container name kept in a file name (file systems allow 255 bytes in all).
const MAX_NAME: usize = 100;
/// Fallback when nothing of the name survives the cleaning.
const FALLBACK_NAME: &str = "container";
/// How many times a name taken by somebody else in the meantime is retried.
const ATTEMPTS: usize = 100;

/// A name that is safe as part of a file name: only `[A-Za-z0-9._-]`, no `/`, no `..`, no leading dot.
pub fn sanitize(name: &str) -> String {
    let mut clean: String =
        name.chars().map(|c| if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') { c } else { '_' }).collect();
    while clean.contains("..") {
        clean = clean.replace("..", ".");
    }
    let clean = clean.trim_start_matches('.');
    let clean: String = clean.chars().take(MAX_NAME).collect();
    if clean.is_empty() { FALLBACK_NAME.to_owned() } else { clean }
}

/// `YYYYMMDD-HHMMSS` in UTC.
fn stamp(unix_secs: u64) -> String {
    let at = i64::try_from(unix_secs)
        .ok()
        .and_then(|secs| OffsetDateTime::from_unix_timestamp(secs).ok())
        .unwrap_or(OffsetDateTime::UNIX_EPOCH);
    let (date, time) = (at.date(), at.time());
    format!(
        "{:04}{:02}{:02}-{:02}{:02}{:02}",
        date.year(),
        u8::from(date.month()),
        date.day(),
        time.hour(),
        time.minute(),
        time.second()
    )
}

/// The file name for the logs of `container_name` at `now` (seconds since the epoch).
pub fn log_filename(container_name: &str, now: u64) -> String {
    format!("{}-{}.log", sanitize(container_name), stamp(now))
}

/// Like `log_filename`, with a numeric suffix when `exists` says the name is taken.
pub fn unique_filename(container_name: &str, now: u64, exists: impl Fn(&str) -> bool) -> String {
    let first = log_filename(container_name, now);
    if !exists(&first) {
        return first;
    }
    let stem = first.trim_end_matches(".log");
    #[allow(clippy::maybe_infinite_iter, reason = "a free name always exists")]
    let name = (1..).map(|n| format!("{stem}-{n}.log")).find(|name| !exists(name));
    name.unwrap_or(first)
}

/// The directory of the logs: `$XDG_DATA_HOME/bitacle-node/logs` (when absolute, as the specification says) or
/// `~/.local/share/bitacle-node/logs`.
pub fn default_dir(xdg_data_home: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    Some(crate::config::xdg_dir(xdg_data_home, home, ".local/share")?.join("logs"))
}

/// What is written: the lines as the panel holds them (with their time stamps when those were asked for).
pub fn format_lines(lines: &[LogLine]) -> String {
    lines.iter().fold(String::new(), |mut out, line| {
        out.push_str(&line.text);
        out.push('\n');
        out
    })
}

/// Writes `content` in a new file of `dir` (created if needed) and returns its path. Never overwrites: the file
/// is created exclusively, and a name taken in the meantime is skipped. Permissions: only the user.
pub async fn save(dir: PathBuf, container_name: String, now: u64, content: String) -> Result<PathBuf> {
    tokio::fs::DirBuilder::new()
        .recursive(true)
        .mode(0o700)
        .create(&dir)
        .await
        .with_context(|| format!("{}", dir.display()))?;
    for _ in 0..ATTEMPTS {
        let name = unique_filename(&container_name, now, |name| dir.join(name).exists());
        let path = dir.join(name);
        let mut options = tokio::fs::OpenOptions::new();
        options.write(true).create_new(true).mode(0o600);
        match options.open(&path).await {
            Ok(mut file) => {
                file.write_all(content.as_bytes()).await.with_context(|| format!("{}", path.display()))?;
                file.flush().await.with_context(|| format!("{}", path.display()))?;
                return Ok(path);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e).with_context(|| format!("{}", path.display())),
        }
    }
    bail!("{}", dir.display())
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn line(text: &str) -> LogLine {
        LogLine { stderr: false, text: text.to_owned() }
    }

    #[test]
    fn names_are_cleaned() {
        assert_eq!(sanitize("web-1"), "web-1");
        assert_eq!(sanitize("a/b"), "a_b");
        assert_eq!(sanitize("../../etc/passwd"), "_._etc_passwd");
        assert!(!sanitize("..").contains(".."));
        assert!(!sanitize("a..b").contains(".."));
        assert_eq!(sanitize("café ☃"), "caf___");
        assert_eq!(sanitize(""), "container");
        assert_eq!(sanitize("..."), "container");
        assert_eq!(sanitize(&"x".repeat(500)).len(), MAX_NAME);
        for name in ["a/b", "../x", "é", "", "/", "a\\b", "nul\0"] {
            let clean = sanitize(name);
            assert!(clean.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-')));
            assert!(!clean.contains('/') && !clean.contains("..") && !clean.starts_with('.'));
        }
    }

    #[test]
    fn file_name_has_a_time_stamp() {
        assert_eq!(log_filename("web", 0), "web-19700101-000000.log");
        // 2024-02-29 12:34:56 UTC, a leap day.
        assert_eq!(log_filename("web/x", 1_709_210_096), "web_x-20240229-123456.log");
    }

    #[test]
    fn duplicates_get_a_number() {
        let taken: HashSet<String> =
            ["web-19700101-000000.log", "web-19700101-000000-1.log"].map(str::to_owned).into_iter().collect();
        assert_eq!(unique_filename("web", 0, |n| taken.contains(n)), "web-19700101-000000-2.log");
        assert_eq!(unique_filename("db", 0, |n| taken.contains(n)), "db-19700101-000000.log");
    }

    #[test]
    fn directory_follows_xdg_then_home() {
        assert_eq!(default_dir(Some("/x"), Some("/h")), Some(PathBuf::from("/x/bitacle-node/logs")));
        assert_eq!(default_dir(None, Some("/h")), Some(PathBuf::from("/h/.local/share/bitacle-node/logs")));
        // A relative or empty XDG_DATA_HOME is ignored.
        assert_eq!(default_dir(Some("rel"), Some("/h")), Some(PathBuf::from("/h/.local/share/bitacle-node/logs")));
        assert_eq!(default_dir(Some(""), Some("/h")), Some(PathBuf::from("/h/.local/share/bitacle-node/logs")));
        assert_eq!(default_dir(None, None), None);
        assert_eq!(default_dir(None, Some("rel")), None);
    }

    #[test]
    fn lines_are_written_one_per_line() {
        assert_eq!(format_lines(&[line("a"), line("2024-01-01T00:00:00Z b")]), "a\n2024-01-01T00:00:00Z b\n");
        assert_eq!(format_lines(&[]), "");
    }

    fn unique_dir(tag: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        std::env::temp_dir().join(format!("bitacle-node-test-{tag}-{}-{nanos}", std::process::id()))
    }

    #[tokio::test]
    async fn saves_without_overwriting() {
        use std::os::unix::fs::PermissionsExt;
        let dir = unique_dir("save").join("nested");
        let first = save(dir.clone(), "web".into(), 0, "one\n".into()).await.unwrap();
        let second = save(dir.clone(), "web".into(), 0, "two\n".into()).await.unwrap();
        assert_ne!(first, second);
        assert!(first.starts_with(&dir) && second.starts_with(&dir));
        assert_eq!(std::fs::read_to_string(&first).unwrap(), "one\n");
        assert_eq!(std::fs::read_to_string(&second).unwrap(), "two\n");
        assert_eq!(std::fs::metadata(&first).unwrap().permissions().mode() & 0o777, 0o600);
        std::fs::remove_dir_all(dir.parent().unwrap()).unwrap();
    }

    #[tokio::test]
    async fn an_unwritable_place_is_an_error_not_a_panic() {
        // A file where the directory should be.
        let base = unique_dir("err");
        std::fs::create_dir_all(&base).unwrap();
        let file = base.join("file");
        std::fs::write(&file, "x").unwrap();
        assert!(save(file.join("logs"), "web".into(), 0, String::new()).await.is_err());
        std::fs::remove_dir_all(base).unwrap();
    }
}
