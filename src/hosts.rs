//! Named Docker servers (`hosts.toml`), so `--host prod` replaces `--host ssh://deploy@prod.example:2222`.
//! `parse` and `resolve` are pure; only `load` and `permission_warnings` touch the disk.
//!
//! The file holds only paths and URLs, never secrets: a password in a URL is an error.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::i18n::t_args;

const SCHEMES: [&str; 5] = ["unix", "tcp", "http", "https", "ssh"];
const KNOWN_TOP: [&str; 2] = ["default", "hosts"];
const KNOWN_HOST: [&str; 4] = ["url", "description", "tls_verify", "cert_path"];
/// Key files that must not be readable by group or others.
const KEY_FILES: [&str; 1] = ["key.pem"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostEntry {
    pub name: String,
    pub url: String,
    pub description: Option<String>,
    pub tls_verify: bool,
    pub cert_path: Option<PathBuf>,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Hosts {
    pub default: Option<String>,
    pub entries: Vec<HostEntry>,
}

/// A parsed file with the keys that were not recognized (dotted paths).
#[derive(Debug, PartialEq, Eq)]
pub struct Parsed {
    pub hosts: Hosts,
    pub unknown: Vec<String>,
}

#[derive(Deserialize)]
struct Raw {
    default: Option<String>,
    #[serde(default)]
    hosts: toml::Table,
}

#[derive(Deserialize)]
struct RawHost {
    url: String,
    description: Option<String>,
    #[serde(default)]
    tls_verify: bool,
    cert_path: Option<String>,
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
}

/// A URL with a scheme this program can connect to and no password in it.
fn validate_url(name: &str, url: &str) -> Result<()> {
    let (scheme, rest) = url.split_once("://").with_context(|| format!("hosts.{name}.url must be a URL: {url:?}"))?;
    anyhow::ensure!(SCHEMES.contains(&scheme), "hosts.{name}.url has an unsupported scheme: {scheme:?}");
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    if let Some((userinfo, _)) = authority.rsplit_once('@') {
        anyhow::ensure!(!userinfo.contains(':'), "hosts.{name}.url must not contain a password");
    }
    Ok(())
}

pub fn parse(source: &str) -> Result<Parsed> {
    let table: toml::Table = source.parse().context("not valid TOML")?;
    let mut unknown = Vec::new();
    for (key, value) in &table {
        if !KNOWN_TOP.contains(&key.as_str()) {
            unknown.push(key.clone());
        } else if key == "hosts"
            && let toml::Value::Table(hosts) = value
        {
            for (name, host) in hosts {
                if let toml::Value::Table(host) = host {
                    unknown.extend(
                        host.keys().filter(|k| !KNOWN_HOST.contains(&k.as_str())).map(|k| format!("hosts.{name}.{k}")),
                    );
                }
            }
        }
    }
    let raw: Raw = table.try_into().context("wrong types in the hosts file")?;
    let mut entries = Vec::new();
    for (name, value) in raw.hosts {
        anyhow::ensure!(valid_name(&name), "invalid host name {name:?}: use letters, digits, `-`, `_` and `.`");
        let host: RawHost = value.try_into().with_context(|| format!("hosts.{name}"))?;
        validate_url(&name, host.url.trim())?;
        let cert_path = match host.cert_path {
            Some(path) => {
                anyhow::ensure!(Path::new(&path).is_absolute(), "hosts.{name}.cert_path must be absolute: {path:?}");
                Some(PathBuf::from(path))
            }
            None => None,
        };
        entries.push(HostEntry {
            name,
            url: host.url.trim().to_owned(),
            description: host.description.filter(|d| !d.trim().is_empty()),
            tls_verify: host.tls_verify,
            cert_path,
        });
    }
    if let Some(default) = &raw.default {
        anyhow::ensure!(entries.iter().any(|e| &e.name == default), "default = {default:?} is not in [hosts]");
    }
    Ok(Parsed { hosts: Hosts { default: raw.default, entries }, unknown })
}

impl Hosts {
    pub fn names(&self) -> Vec<&str> {
        self.entries.iter().map(|e| e.name.as_str()).collect()
    }

    fn get(&self, name: &str) -> Option<&HostEntry> {
        self.entries.iter().find(|e| e.name == name)
    }
}

/// The server chosen for this run.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// URL to connect to; `None` is the default local socket.
    pub url: Option<String>,
    /// Name from the file, when the server was chosen by name.
    pub name: Option<String>,
    /// The entry asked for TLS verification.
    pub tls_verify: bool,
    /// The URL comes from `DOCKER_HOST`, which bollard reads itself.
    pub from_env: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct UnknownHost {
    pub name: String,
    pub available: Vec<String>,
}

/// Something that is a URL or a socket path is used as it is; anything else is a name.
fn looks_like_url(text: &str) -> bool {
    text.contains("://") || text.starts_with('/')
}

/// Priority: `--host` > `DOCKER_HOST` > `default` of the file > local.
pub fn resolve(cli: Option<&str>, env: Option<&str>, hosts: &Hosts) -> Result<Resolved, UnknownHost> {
    let by_name = |name: &str| {
        hosts.get(name).map(|e| Resolved {
            url: Some(e.url.clone()),
            name: Some(e.name.clone()),
            tls_verify: e.tls_verify,
            from_env: false,
        })
    };
    let non_blank = |v: Option<&str>| v.map(str::trim).filter(|v| !v.is_empty()).map(str::to_owned);
    if let Some(arg) = non_blank(cli) {
        if looks_like_url(&arg) {
            return Ok(Resolved { url: Some(arg), ..Resolved::default() });
        }
        return by_name(&arg).ok_or_else(|| UnknownHost {
            name: arg,
            available: hosts.names().into_iter().map(str::to_owned).collect(),
        });
    }
    if let Some(url) = non_blank(env) {
        return Ok(Resolved { url: Some(url), from_env: true, ..Resolved::default() });
    }
    Ok(hosts.default.as_deref().and_then(by_name).unwrap_or_default())
}

/// `hosts.toml` next to the configuration file, or the explicit path.
pub fn hosts_path(explicit: Option<&str>, xdg: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    if let Some(path) = explicit.filter(|p| !p.is_empty()) {
        return Some(PathBuf::from(path));
    }
    Some(crate::config::config_path(None, xdg, home)?.with_file_name("hosts.toml"))
}

/// Reads the file: a missing one is an empty list unless it was asked for explicitly.
pub fn load(explicit: Option<&str>) -> Result<(Option<PathBuf>, Parsed)> {
    let var = |name| std::env::var(name).ok();
    let empty = || Parsed { hosts: Hosts::default(), unknown: Vec::new() };
    let Some(path) = hosts_path(explicit, var("XDG_CONFIG_HOME").as_deref(), var("HOME").as_deref()) else {
        return Ok((None, empty()));
    };
    let shown = path.display().to_string();
    let source = match std::fs::read_to_string(&path) {
        Ok(source) => source,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound && explicit.is_none() => return Ok((Some(path), empty())),
        Err(e) => return Err(e).with_context(|| t_args("error-hosts-read", &[("path", shown.as_str().into())])),
    };
    let parsed = parse(&source).with_context(|| t_args("error-hosts", &[("path", shown.as_str().into())]))?;
    Ok((Some(path), parsed))
}

/// Keys must be private to the owner; the file itself must not be writable by others (anyone could redirect a name).
pub fn mode_too_open(mode: u32, is_key: bool) -> bool {
    if is_key { mode & 0o077 != 0 } else { mode & 0o022 != 0 }
}

/// Warnings for loose permissions on the file and on the key files of the entries. Missing files are ignored here.
pub fn permission_warnings(file: &Path, hosts: &Hosts) -> Vec<String> {
    use std::os::unix::fs::PermissionsExt;
    let mode = |p: &Path| std::fs::metadata(p).ok().map(|m| m.permissions().mode() & 0o777);
    let warn = |path: &Path, mode: u32| {
        t_args(
            "hosts-permissions",
            &[("path", path.display().to_string().into()), ("mode", format!("{mode:o}").into())],
        )
    };
    let mut out = Vec::new();
    if let Some(m) = mode(file).filter(|m| mode_too_open(*m, false)) {
        out.push(warn(file, m));
    }
    for entry in &hosts.entries {
        for key in KEY_FILES {
            let Some(path) = entry.cert_path.as_ref().map(|d| d.join(key)) else { continue };
            if let Some(m) = mode(&path).filter(|m| mode_too_open(*m, true)) {
                out.push(warn(&path, m));
            }
        }
    }
    out
}

/// The list for `--list-hosts`: name, URL and description, one per line. No secrets can be in it: URLs with a
/// password are refused when the file is read.
pub fn list(hosts: &Hosts) -> String {
    let mut out = String::new();
    for e in &hosts.entries {
        let star = if hosts.default.as_deref() == Some(e.name.as_str()) { "*" } else { " " };
        out.push_str(&format!("{star} {}\t{}", e.name, e.url));
        if let Some(d) = &e.description {
            out.push_str(&format!("\t{d}"));
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = r#"
default = "local"
[hosts.local]
url = "unix:///var/run/docker.sock"
[hosts.prod]
url = "ssh://deploy@prod.example:2222"
description = "Producció"
[hosts.lab]
url = "tcp://lab:2376"
tls_verify = true
cert_path = "/home/u/.docker/lab"
"#;

    fn hosts() -> Hosts {
        parse(FILE).unwrap().hosts
    }

    #[test]
    fn a_valid_file_is_read() {
        let parsed = parse(FILE).unwrap();
        assert!(parsed.unknown.is_empty());
        assert_eq!(parsed.hosts.default.as_deref(), Some("local"));
        assert_eq!(parsed.hosts.names(), ["lab", "local", "prod"]);
        let lab = parsed.hosts.get("lab").unwrap();
        assert!(lab.tls_verify);
        assert_eq!(lab.cert_path.as_deref(), Some(Path::new("/home/u/.docker/lab")));
        assert_eq!(parsed.hosts.get("prod").unwrap().description.as_deref(), Some("Producció"));
    }

    #[test]
    fn an_empty_file_has_no_hosts() {
        assert_eq!(parse("").unwrap(), Parsed { hosts: Hosts::default(), unknown: vec![] });
    }

    #[test]
    fn unknown_keys_are_reported_not_fatal() {
        let parsed = parse("colour = 1\n[hosts.a]\nurl = \"tcp://a:1\"\nfoo = 2\n").unwrap();
        assert_eq!(parsed.unknown, ["colour", "hosts.a.foo"]);
        assert_eq!(parsed.hosts.entries.len(), 1);
    }

    #[test]
    fn invalid_entries_are_errors() {
        for bad in [
            "[hosts.a]\nurl = \"ftp://a\"",
            "[hosts.a]\nurl = \"a:22\"",
            "[hosts.a]\nurl = \"ssh://me:secret@a\"",
            "[hosts.a]\nurl = \"tcp://a:1\"\ncert_path = \"rel/dir\"",
            "[hosts.a]\ndescription = \"no url\"",
            "[hosts.\"a b\"]\nurl = \"tcp://a:1\"",
            "[hosts.\"\"]\nurl = \"tcp://a:1\"",
            "[hosts.a]\nurl = \"tcp://a:1\"\n[hosts.a]\nurl = \"tcp://b:1\"",
            "default = \"nope\"\n[hosts.a]\nurl = \"tcp://a:1\"",
            "hosts = 3",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_name_is_resolved_and_a_url_is_used_as_it_is() {
        let h = hosts();
        let prod = resolve(Some("prod"), None, &h).unwrap();
        assert_eq!(prod.url.as_deref(), Some("ssh://deploy@prod.example:2222"));
        assert_eq!(prod.name.as_deref(), Some("prod"));
        assert!(resolve(Some("lab"), None, &h).unwrap().tls_verify);
        let raw = resolve(Some("tcp://x:1"), None, &h).unwrap();
        assert_eq!((raw.url.as_deref(), raw.name), (Some("tcp://x:1"), None));
        assert_eq!(resolve(Some("/run/d.sock"), None, &h).unwrap().url.as_deref(), Some("/run/d.sock"));
    }

    #[test]
    fn an_unknown_name_lists_the_available_ones() {
        let err = resolve(Some("nope"), None, &hosts()).unwrap_err();
        assert_eq!(err.name, "nope");
        assert_eq!(err.available, ["lab", "local", "prod"]);
    }

    #[test]
    fn the_priority_is_cli_then_env_then_default_then_local() {
        let h = hosts();
        assert_eq!(resolve(Some("prod"), Some("tcp://e:1"), &h).unwrap().name.as_deref(), Some("prod"));
        let env = resolve(None, Some("tcp://e:1"), &h).unwrap();
        assert_eq!((env.url.as_deref(), env.name, env.from_env), (Some("tcp://e:1"), None, true));
        assert_eq!(resolve(None, Some("  "), &h).unwrap().name.as_deref(), Some("local"));
        assert_eq!(resolve(None, None, &h).unwrap().name.as_deref(), Some("local"));
        let no_default = Hosts { default: None, ..h };
        assert_eq!(resolve(None, None, &no_default).unwrap(), Resolved::default());
    }

    #[test]
    fn the_file_sits_next_to_the_configuration() {
        assert_eq!(hosts_path(None, Some("/x"), Some("/h")), Some(PathBuf::from("/x/bitacle-node/hosts.toml")));
        assert_eq!(hosts_path(None, None, Some("/h")), Some(PathBuf::from("/h/.config/bitacle-node/hosts.toml")));
        assert_eq!(hosts_path(Some("/a/b.toml"), Some("/x"), None), Some(PathBuf::from("/a/b.toml")));
        assert_eq!(hosts_path(None, None, None), None);
    }

    #[test]
    fn the_list_has_name_url_and_description() {
        let text = list(&hosts());
        assert!(text.contains("  prod\tssh://deploy@prod.example:2222\tProducció\n"), "{text}");
        assert!(text.contains("* local\tunix:///var/run/docker.sock\n"), "{text}");
        assert!(!text.contains("cert") && !text.contains("/home/u"), "{text}");
    }

    #[test]
    fn modes() {
        assert!(!mode_too_open(0o600, true));
        assert!(mode_too_open(0o640, true));
        assert!(mode_too_open(0o604, true));
        assert!(!mode_too_open(0o644, false));
        assert!(mode_too_open(0o666, false));
        assert!(mode_too_open(0o664, false));
    }

    #[test]
    fn loose_permissions_are_warned_about() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("bitacle-node-hosts-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("hosts.toml");
        let key = dir.join("key.pem");
        std::fs::write(&file, "").unwrap();
        std::fs::write(&key, "").unwrap();
        let set = |p: &Path, m| std::fs::set_permissions(p, std::fs::Permissions::from_mode(m)).unwrap();
        let h = Hosts {
            default: None,
            entries: vec![HostEntry {
                name: "a".into(),
                url: "tcp://a:1".into(),
                description: None,
                tls_verify: true,
                cert_path: Some(dir.clone()),
            }],
        };
        set(&file, 0o600);
        set(&key, 0o600);
        assert!(permission_warnings(&file, &h).is_empty());
        set(&key, 0o644);
        assert_eq!(permission_warnings(&file, &h).len(), 1);
        set(&file, 0o666);
        assert_eq!(permission_warnings(&file, &h).len(), 2);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_missing_explicit_file_is_an_error_and_a_bad_one_names_the_path() {
        let missing = "/nonexistent-bitacle-node/hosts.toml";
        assert!(load(Some(missing)).unwrap_err().to_string().contains(missing));
        let dir = std::env::temp_dir().join(format!("bitacle-node-hosts-bad-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("h.toml");
        std::fs::write(&file, "[hosts.a]\nurl = \"ftp://x\"").unwrap();
        let path = file.to_string_lossy().into_owned();
        assert!(load(Some(&path)).unwrap_err().to_string().contains(&path));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
