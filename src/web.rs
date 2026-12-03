//! Opening a published port in the browser (`w`, like lazydocker). The URLs and the command are pure functions;
//! only `open` touches the system, and it never goes through a shell.

use anyhow::{Context, Result};
use tokio::process::Command;

use crate::model::Container;

/// A TCP port a container publishes on the host.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Published {
    /// Host address the port is bound to (`0.0.0.0`, `::` or a concrete one); empty when Docker did not say.
    pub ip: String,
    /// Port inside the container: tells whether it speaks TLS.
    pub private: u16,
    pub public: u16,
}

/// The host of a remote `DOCKER_HOST` (`tcp://`, `ssh://`, `http(s)://`), ready for a URL (IPv6 in brackets).
/// `None` for a local daemon: unset, `unix://`, `npipe://`...
pub fn remote_host(docker_host: Option<&str>) -> Option<String> {
    let value = docker_host?.trim();
    let (scheme, rest) = value.split_once("://")?;
    if !matches!(scheme, "tcp" | "ssh" | "http" | "https") {
        return None;
    }
    let authority = rest.split('/').next().unwrap_or_default();
    let host_port = authority.rsplit('@').next().unwrap_or_default();
    let host = match host_port.strip_prefix('[') {
        Some(v6) => format!("[{}]", v6.split(']').next().unwrap_or_default()),
        None => host_port.split(':').next().unwrap_or_default().to_owned(),
    };
    (!host.is_empty() && host != "[]").then_some(host)
}

/// The host a URL should use for a port bound to `ip`: wildcard addresses mean «this machine», which is the
/// remote one when the daemon is remote.
fn url_host(ip: &str, remote: Option<&str>) -> String {
    match ip {
        "" | "0.0.0.0" | "::" | "[::]" => remote.unwrap_or("localhost").to_owned(),
        v6 if v6.contains(':') && !v6.starts_with('[') => format!("[{v6}]"),
        other => other.to_owned(),
    }
}

/// The URLs of the published TCP ports of a container, in port order and without repeats (Docker lists a
/// published port once per host address). `https` only for the usual TLS ports.
pub fn web_urls(container: &Container, remote: Option<&str>) -> Vec<String> {
    let mut ports: Vec<&Published> = container.published.iter().collect();
    ports.sort_by_key(|p| (p.private, p.public, p.ip.as_str()));
    let mut urls: Vec<String> = Vec::new();
    for p in ports {
        let scheme = if matches!(p.private, 443 | 8443) { "https" } else { "http" };
        let url = format!("{scheme}://{}:{}", url_host(&p.ip, remote), p.public);
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    urls
}

/// The command that opens `url` in the browser of the desktop, as a list of arguments (no shell involved).
pub fn open_command(os: &str, url: &str) -> Vec<String> {
    let parts: &[&str] = match os {
        "macos" => &["open"],
        // `start` takes the first quoted argument as a window title, hence the empty one.
        "windows" => &["cmd", "/c", "start", ""],
        _ => &["xdg-open"],
    };
    parts.iter().map(|p| (*p).to_owned()).chain([url.to_owned()]).collect()
}

/// Opens the URL in the browser without waiting for it.
pub fn open(url: &str) -> Result<()> {
    let command = open_command(std::env::consts::OS, url);
    let child = Command::new(&command[0])
        .args(&command[1..])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .with_context(|| crate::i18n::t("error-open-browser"))?;
    // The browser outlives us if it must; tokio reaps the child in the background.
    drop(child);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn container(ports: &[(&str, u16, u16)]) -> Container {
        Container {
            published: ports
                .iter()
                .map(|(ip, private, public)| Published { ip: (*ip).into(), private: *private, public: *public })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn wildcard_addresses_become_localhost_and_a_concrete_one_stays() {
        assert_eq!(web_urls(&container(&[("0.0.0.0", 80, 8080)]), None), ["http://localhost:8080"]);
        assert_eq!(web_urls(&container(&[("::", 80, 8080)]), None), ["http://localhost:8080"]);
        assert_eq!(web_urls(&container(&[("127.0.0.1", 80, 8080)]), None), ["http://127.0.0.1:8080"]);
        assert_eq!(web_urls(&container(&[("::1", 80, 8080)]), None), ["http://[::1]:8080"]);
    }

    #[test]
    fn a_port_listed_for_both_wildcards_is_one_url() {
        let c = container(&[("0.0.0.0", 80, 8080), ("::", 80, 8080)]);
        assert_eq!(web_urls(&c, None), ["http://localhost:8080"]);
    }

    #[test]
    fn https_only_for_the_tls_ports() {
        let c = container(&[("0.0.0.0", 443, 8443), ("0.0.0.0", 8443, 9443), ("0.0.0.0", 8080, 80)]);
        assert_eq!(web_urls(&c, None), ["https://localhost:8443", "http://localhost:80", "https://localhost:9443"]);
    }

    #[test]
    fn nothing_without_published_ports() {
        assert!(web_urls(&container(&[]), None).is_empty());
    }

    #[test]
    fn several_ports_come_in_port_order() {
        let c = container(&[("0.0.0.0", 9000, 9000), ("0.0.0.0", 80, 8080)]);
        assert_eq!(web_urls(&c, None), ["http://localhost:8080", "http://localhost:9000"]);
    }

    #[test]
    fn a_remote_daemon_replaces_localhost_but_not_a_concrete_address() {
        let c = container(&[("0.0.0.0", 80, 8080), ("10.0.0.5", 81, 8081)]);
        assert_eq!(web_urls(&c, Some("srv.example")), ["http://srv.example:8080", "http://10.0.0.5:8081"]);
    }

    #[test]
    fn the_remote_host_comes_from_docker_host() {
        assert_eq!(remote_host(Some("tcp://10.1.2.3:2375")).as_deref(), Some("10.1.2.3"));
        assert_eq!(remote_host(Some("ssh://me@box.example:2222")).as_deref(), Some("box.example"));
        assert_eq!(remote_host(Some("tcp://[fe80::1]:2375")).as_deref(), Some("[fe80::1]"));
        assert_eq!(remote_host(Some("ssh://box")).as_deref(), Some("box"));
        assert_eq!(remote_host(Some("unix:///var/run/docker.sock")), None);
        assert_eq!(remote_host(Some("npipe:////./pipe/docker_engine")), None);
        assert_eq!(remote_host(Some("")), None);
        assert_eq!(remote_host(None), None);
    }

    #[test]
    fn the_command_is_an_argument_list_per_system() {
        assert_eq!(open_command("linux", "http://localhost:1"), ["xdg-open", "http://localhost:1"]);
        assert_eq!(open_command("macos", "http://localhost:1"), ["open", "http://localhost:1"]);
        assert_eq!(open_command("windows", "http://localhost:1"), ["cmd", "/c", "start", "", "http://localhost:1"]);
    }
}
