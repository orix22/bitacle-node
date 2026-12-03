//! Snapshots for the tests of every module.

use super::*;

fn container(id: &str, name: &str, image_id: &str, running: bool, service: Option<&str>, vols: &[&str]) -> Container {
    Container {
        id: id.into(),
        image_id: image_id.into(),
        name: name.into(),
        image: format!("img-{image_id}"),
        status: if running { "Up 1 hour".into() } else { "Exited (0) 1 hour ago".into() },
        state: if running { "running".into() } else { "exited".into() },
        running,
        service: service.map(Into::into),
        volumes: vols.iter().map(|v| (*v).into()).collect(),
        ..Default::default()
    }
}

/// Images `aaa` (nginx:1, used by web and worker) and `bbb` (redis:7, used by cache) and an unused `ccc`.
/// `web` runs and `worker` is stopped, both in the Compose project `shop`; `cache` only has a bind mount.
pub fn snapshot() -> Snapshot {
    let image = |id: &str, tag: Option<&str>, size| Image {
        id: id.into(),
        tags: tag.map(Into::into).into_iter().collect(),
        size,
    };
    let volume = |name: &str| Volume { name: name.into(), driver: "local".into(), size: VolumeSize::Pending };
    let network = |id: &str, name: &str, driver: &str, scope: &str| Network {
        id: id.into(),
        name: name.into(),
        driver: driver.into(),
        scope: scope.into(),
    };
    let mut snapshot = Snapshot::new(
        vec![image("ccc", None, 5), image("bbb", Some("redis:7"), 2_000), image("aaa", Some("nginx:1"), 142_000_000)],
        vec![
            container("w1", "web", "aaa", true, Some("shop/web"), &["data"]),
            container("k1", "worker", "aaa", false, Some("shop/worker"), &["data", "logs"]),
            container("c1", "cache", "bbb", true, None, &[]),
        ],
        vec![volume("unused"), volume("logs"), volume("data")],
    );
    // `web` and `worker` share `shopnet`, `cache` sits on the default bridge, and `idle` has nobody.
    for c in &mut snapshot.containers {
        c.networks = vec![if c.id == "c1" { "n2" } else { "n1" }.to_owned()];
    }
    snapshot.with_networks(vec![
        network("n3", "idle", "bridge", "local"),
        network("n2", "bridge", "bridge", "local"),
        network("n1", "shopnet", "bridge", "local"),
    ])
}
