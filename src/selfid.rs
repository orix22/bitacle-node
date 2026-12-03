//! Finding out which container bitacle-node itself runs in, so the list can leave it out by default (`show_self`).
//!
//! The parsing is pure and tested with fixtures; only `detect` reads the system.

/// Length of the short id Docker shows (and `docker.rs` keeps).
const SHORT_ID: usize = 12;

fn is_full_id(token: &str) -> bool {
    token.len() == 64 && token.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The short id of our container from the text of `/proc/self/cgroup` (cgroup v1 `.../docker/<id>`, v2 with systemd
/// `docker-<id>.scope`, containerd and CRI-O alike: any token of 64 hex digits) or, when the cgroup says nothing
/// (a private cgroup namespace shows just `/`), from the host name, which Docker sets to the short id.
pub fn own_container_id(cgroup: &str, hostname: &str) -> Option<String> {
    let from_cgroup = cgroup
        .split(|c: char| !c.is_ascii_alphanumeric())
        .rfind(|token| is_full_id(token))
        .map(|id| id[..SHORT_ID].to_owned());
    from_cgroup.or_else(|| {
        let name = hostname.trim();
        (name.len() == SHORT_ID && name.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
            .then(|| name.to_owned())
    })
}

/// Whether a container of the list (by its short id) is the one we run in.
pub fn is_self(own: Option<&str>, id: &str) -> bool {
    own.is_some_and(|own| !id.is_empty() && own.starts_with(id))
}

/// The container we run in; `None` outside a container (or when it cannot be told).
pub fn detect() -> Option<String> {
    let cgroup = std::fs::read_to_string("/proc/self/cgroup").unwrap_or_default();
    let hostname = std::fs::read_to_string("/proc/sys/kernel/hostname").unwrap_or_default();
    own_container_id(&cgroup, &hostname)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = "3f4c1a9be2d85a06c7f1e9d4b3a2918076fedcba5544332211009988776655aa";

    #[test]
    fn cgroup_v1_and_v2_formats() {
        let v1 = format!("12:cpu,cpuacct:/docker/{ID}\n1:name=systemd:/docker/{ID}\n");
        assert_eq!(own_container_id(&v1, "whatever"), Some("3f4c1a9be2d8".into()));
        let v2 = format!("0::/system.slice/docker-{ID}.scope\n");
        assert_eq!(own_container_id(&v2, ""), Some("3f4c1a9be2d8".into()));
        let k8s = format!("0::/kubepods/burstable/pod1234-abcd/cri-containerd-{ID}.scope\n");
        assert_eq!(own_container_id(&k8s, ""), Some("3f4c1a9be2d8".into()));
    }

    #[test]
    fn the_host_name_is_the_fallback() {
        // A private cgroup namespace: nothing to read in the cgroup.
        assert_eq!(own_container_id("0::/\n", "3f4c1a9be2d8\n"), Some("3f4c1a9be2d8".into()));
        // The cgroup wins over a host name.
        let v1 = format!("1:name=systemd:/docker/{ID}\n");
        assert_eq!(own_container_id(&v1, "aaaaaaaaaaaa"), Some("3f4c1a9be2d8".into()));
    }

    #[test]
    fn outside_a_container_there_is_none() {
        assert_eq!(own_container_id("0::/user.slice/user-1000.slice/session-3.scope\n", "my-laptop"), None);
        assert_eq!(own_container_id("", ""), None);
        // Not hex, wrong length or capitals: not an id.
        assert_eq!(own_container_id("", "ABCDEF123456"), None);
        assert_eq!(own_container_id("", "3f4c1a9be2d85"), None);
        assert_eq!(own_container_id(&format!("0::/docker/{}", &ID[..63]), ""), None);
    }

    #[test]
    fn matching_a_listed_container() {
        assert!(is_self(Some("3f4c1a9be2d8"), "3f4c1a9be2d8"));
        assert!(!is_self(Some("3f4c1a9be2d8"), "aaaaaaaaaaaa"));
        assert!(!is_self(None, "3f4c1a9be2d8"));
        assert!(!is_self(Some("3f4c1a9be2d8"), ""));
    }
}
