//! Which Docker daemon bitacle-node talks to: local or remote. Pure functions on the `--host` / `DOCKER_HOST` text, so
//! what changes with a remote daemon (title, Compose, help) can be decided and tested without one.

/// `host` is a remote daemon unless it is empty, a `unix://` URL or a bare socket path (nothing at all means the
/// default socket). Windows named pipes (`npipe://`) are local too.
pub fn is_local(host: Option<&str>) -> bool {
    let host = host.map_or_default(str::trim);
    host.is_empty() || host.starts_with("unix://") || host.starts_with("npipe://") || host.starts_with('/')
}

/// The host as the title shows it: `scheme://host[:port]`, without user name, password or path. `None` when local.
pub fn host_label(host: Option<&str>) -> Option<String> {
    if is_local(host) {
        return None;
    }
    let host = host?.trim();
    let Some((scheme, rest)) = host.split_once("://") else { return Some(host.to_owned()) };
    let authority = rest.split(['/', '?', '#']).next().unwrap_or_default();
    // `user:password@` can hold a secret that must not be drawn on the screen.
    let authority = authority.rsplit('@').next().unwrap_or_default();
    Some(format!("{scheme}://{authority}"))
}

/// Why a host cannot be used by this build, as the key of its text. Checked before connecting, because bollard
/// would otherwise do the wrong thing silently: without TLS support `DOCKER_TLS_VERIFY` is ignored and the
/// connection goes out in plain text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsupported {
    /// `https://`, or `tcp://` with `DOCKER_TLS_VERIFY` set: this build has no TLS.
    Tls,
    /// A scheme that is none of `unix`, `npipe`, `tcp`, `http` and `ssh`.
    Scheme,
}

impl Unsupported {
    pub fn key(self) -> &'static str {
        match self {
            Unsupported::Tls => "error-host-tls",
            Unsupported::Scheme => "error-host-scheme",
        }
    }
}

/// Looks at the host before connecting. `tls_verify` is whether `DOCKER_TLS_VERIFY` is set.
pub fn check(host: &str, tls_verify: bool) -> Result<(), Unsupported> {
    let host = host.trim();
    let Some((scheme, _)) = host.split_once("://") else {
        // A bare path is a socket; anything else is not a URL bollard understands.
        return if host.starts_with('/') { Ok(()) } else { Err(Unsupported::Scheme) };
    };
    match scheme {
        "unix" | "npipe" | "ssh" => Ok(()),
        "tcp" | "http" if tls_verify => Err(Unsupported::Tls),
        "tcp" | "http" => Ok(()),
        "https" => Err(Unsupported::Tls),
        _ => Err(Unsupported::Scheme),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_is_nothing_a_unix_url_or_a_socket_path() {
        for host in [None, Some(""), Some("  "), Some("unix:///var/run/docker.sock"), Some("/run/docker.sock")] {
            assert!(is_local(host), "{host:?}");
            assert_eq!(host_label(host), None);
        }
        assert!(is_local(Some("npipe:////./pipe/docker_engine")));
    }

    #[test]
    fn everything_else_is_remote() {
        for host in
            ["tcp://10.0.0.5:2375", "ssh://box", "ssh://me@box:2222", "http://h", "https://h:2376", "tcp://[::1]:2375"]
        {
            assert!(!is_local(Some(host)), "{host}");
        }
    }

    #[test]
    fn the_label_keeps_scheme_host_and_port_only() {
        assert_eq!(host_label(Some("ssh://box")).as_deref(), Some("ssh://box"));
        assert_eq!(host_label(Some("ssh://me@box.example:2222")).as_deref(), Some("ssh://box.example:2222"));
        assert_eq!(host_label(Some("tcp://10.0.0.5:2375")).as_deref(), Some("tcp://10.0.0.5:2375"));
        assert_eq!(host_label(Some("tcp://[fe80::1]:2375")).as_deref(), Some("tcp://[fe80::1]:2375"));
        assert_eq!(host_label(Some("ssh://[::1]")).as_deref(), Some("ssh://[::1]"));
        // A password or a path never reaches the screen.
        assert_eq!(host_label(Some("ssh://me:secret@box/some/path")).as_deref(), Some("ssh://box"));
        assert_eq!(host_label(Some("https://u:p@h:2376/x?y=1")).as_deref(), Some("https://h:2376"));
    }

    #[test]
    fn unsupported_hosts_are_told_before_connecting() {
        for ok in ["unix:///x.sock", "/x.sock", "tcp://h:2375", "http://h", "ssh://me@box:22", "ssh://[::1]:22"] {
            assert_eq!(check(ok, false), Ok(()), "{ok}");
        }
        assert_eq!(check("https://h:2376", false), Err(Unsupported::Tls));
        assert_eq!(check("tcp://h:2376", true), Err(Unsupported::Tls));
        assert_eq!(check("ftp://h", false), Err(Unsupported::Scheme));
        assert_eq!(check("box:2375", false), Err(Unsupported::Scheme));
        assert_eq!(check("ssh://box", true), Ok(()));
    }

    #[test]
    fn unsupported_hosts_have_a_text_that_names_the_host() {
        use crate::i18n::{t, t_args};
        for why in [Unsupported::Tls, Unsupported::Scheme] {
            let text = t_args(why.key(), &[("host", "tcp://h:1".into())]);
            assert!(text.contains("tcp://h:1"), "{text}");
            assert_ne!(text, t(why.key()));
        }
    }
}
