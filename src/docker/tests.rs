use std::collections::HashMap;

use bollard::models::{ContainerSummaryNetworkSettings, EndpointSettings, MountPoint, PortSummaryTypeEnum};

use super::*;

fn port(private: u16, public: Option<u16>, typ: PortSummaryTypeEnum) -> PortSummary {
    PortSummary { private_port: private, public_port: public, typ: Some(typ), ..Default::default() }
}

fn mount(typ: &str, name: Option<&str>) -> MountPoint {
    MountPoint { typ: Some(typ.into()), name: name.map(Into::into), ..Default::default() }
}

#[test]
fn ports_are_deduplicated_and_sorted_numerically() {
    use PortSummaryTypeEnum::*;
    let ports = [
        port(8080, Some(9090), TCP),
        port(80, Some(8000), TCP),
        port(80, Some(8000), TCP), // same port bound on 0.0.0.0 and ::
        port(53, None, UDP),
        port(443, None, EMPTY),
    ];
    assert_eq!(format_ports(&ports), "53/udp, 8000->80/tcp, 443, 9090->8080/tcp");
}

#[test]
fn summary_is_reduced_to_what_the_tables_show() {
    let summary = ContainerSummary {
        id: Some("0123456789abcdef0123".into()),
        image_id: Some("sha256:fedcba9876543210".into()),
        names: Some(vec!["/web".into(), "/alias".into()]),
        image: Some("nginx:1".into()),
        status: Some("Up 2 minutes".into()),
        state: Some(ContainerSummaryStateEnum::RUNNING),
        labels: Some(HashMap::from([
            (COMPOSE_PROJECT.to_owned(), "shop".to_owned()),
            (COMPOSE_SERVICE.to_owned(), "web".to_owned()),
        ])),
        network_settings: Some(ContainerSummaryNetworkSettings {
            networks: Some(HashMap::from([(
                "shopnet".to_owned(),
                EndpointSettings { network_id: Some("aabbccddeeff00112233".into()), ..Default::default() },
            )])),
        }),
        mounts: Some(vec![
            mount("volume", Some("data")),
            mount("bind", None),
            mount("tmpfs", None),
            mount("volume", Some("data")),
        ]),
        ..Default::default()
    };
    assert_eq!(
        container_from_summary(summary),
        Container {
            id: "0123456789ab".into(),
            image_id: "fedcba987654".into(),
            name: "web".into(),
            image: "nginx:1".into(),
            status: "Up 2 minutes".into(),
            state: "running".into(),
            ports: String::new(),
            published: Vec::new(),
            running: true,
            paused: false,
            exited: false,
            service: Some("shop/web".into()),
            volumes: vec!["data".into()],
            labels: [(COMPOSE_PROJECT, "shop"), (COMPOSE_SERVICE, "web")]
                .into_iter()
                .map(|(k, v)| (k.to_owned(), v.to_owned()))
                .collect(),
            networks: vec!["aabbccddeeff".into()],
            privileged: false,
        }
    );
}

#[test]
fn a_network_is_reduced_to_what_the_table_shows() {
    let api = bollard::models::Network {
        id: Some("0123456789abcdef0123".into()),
        name: Some("shopnet".into()),
        driver: Some("bridge".into()),
        scope: Some("local".into()),
        ..Default::default()
    };
    let n = network_from_api(api);
    assert_eq!(
        (n.id.as_str(), n.name.as_str(), n.driver.as_str(), n.scope.as_str()),
        ("0123456789ab", "shopnet", "bridge", "local")
    );
    assert!(container_from_summary(ContainerSummary::default()).networks.is_empty());
}

#[test]
fn a_container_without_compose_labels_has_no_service() {
    let summary = ContainerSummary { state: Some(ContainerSummaryStateEnum::EXITED), ..Default::default() };
    let container = container_from_summary(summary);
    assert_eq!(container.service, None);
    assert!(!container.running);
}

#[test]
fn image_ids_lose_the_prefix_and_untagged_ones_have_no_tags() {
    let summary = ImageSummary {
        id: "sha256:0123456789abcdef".into(),
        repo_tags: vec!["<none>:<none>".into()],
        size: 42,
        containers: -1,
        ..Default::default()
    };
    assert_eq!(image_from_summary(summary), Image { id: "0123456789ab".into(), tags: vec![], size: 42 });
}

#[test]
fn history_is_one_row_per_layer() {
    let item = |id: &str, size, command: &str| ImageHistoryResponseItem {
        id: id.into(),
        size,
        created_by: command.into(),
        ..Default::default()
    };
    let (titles, rows) = history_table(&[
        item("sha256:0123456789abcdef", 142_000_000, "/bin/sh -c  #(nop)   CMD [\"nginx\"]"),
        item("<missing>", 0, "ADD file"),
    ]);
    assert_eq!(titles.len(), 3);
    assert_eq!(rows[0], ["0123456789ab", "142MB", "/bin/sh -c #(nop) CMD [\"nginx\"]"]);
    assert_eq!(rows[1], ["<missing>", "0B", "ADD file"]);
}

#[test]
fn volume_sizes_come_from_df_with_minus_one_as_unavailable() {
    let items = vec![
        serde_json::json!({"Name": "data", "UsageData": {"Size": 4096, "RefCount": 2}}),
        serde_json::json!({"Name": "far", "UsageData": {"Size": -1, "RefCount": -1}}),
        serde_json::json!({"Name": "empty", "UsageData": {"Size": 0, "RefCount": 0}}),
        serde_json::json!({"UsageData": {"Size": 1}}),
    ];
    let sizes = volume_sizes(&items);
    assert_eq!(sizes.len(), 3);
    assert_eq!(sizes["data"], VolumeSize::Bytes(4096));
    assert_eq!(sizes["far"], VolumeSize::Unavailable);
    assert_eq!(sizes["empty"], VolumeSize::Bytes(0));
}

#[test]
fn volume_usage_comes_from_df_and_minus_one_means_unknown() {
    let items = vec![
        serde_json::json!({"Name": "data", "UsageData": {"Size": 4096, "RefCount": 2}}),
        serde_json::json!({"Name": "far", "UsageData": {"Size": -1, "RefCount": -1}}),
    ];
    assert_eq!(volume_usage(&items, "data"), Some(VolumeUsage { size: Some(4096), ref_count: Some(2) }));
    assert_eq!(volume_usage(&items, "far"), Some(VolumeUsage { size: None, ref_count: None }));
    assert_eq!(volume_usage(&items, "missing"), None);
}

#[test]
fn a_volume_without_containers_explains_why_it_has_no_size() {
    let unused = Some(VolumeUsage { size: None, ref_count: Some(0) });
    assert_eq!(usage_lines(unused), [t("usage-not-in-use")]);
    let used = Some(VolumeUsage { size: Some(10), ref_count: Some(1) });
    assert_eq!(usage_lines(used).len(), 2);
    let no_size = Some(VolumeUsage { size: None, ref_count: Some(2) });
    assert_eq!(usage_lines(no_size).len(), 2);
}

#[test]
fn stats_are_asked_once_per_interval() {
    let options = stats_one_shot_options();
    assert!(!options.stream && options.one_shot);
}

#[test]
fn json_is_indented_line_by_line() {
    let lines = pretty_json(&serde_json::json!({"a": [1]})).unwrap();
    assert_eq!(lines, ["{", "  \"a\": [", "    1", "  ]", "}"]);
}

#[test]
fn logs_follow_both_outputs_from_the_last_lines() {
    let options = log_options(true, 200, 0);
    assert!(options.follow && options.stdout && options.stderr && options.timestamps);
    assert_eq!((options.tail.as_str(), options.since), ("200", 0));
    let options = log_options(false, 7, 1_700_000_000);
    assert_eq!((options.tail.as_str(), options.since, options.timestamps), ("7", 1_700_000_000, false));
}

fn server_error(status_code: u16, message: &str) -> DockerError {
    DockerError::DockerResponseServerError { status_code, message: message.into() }
}

#[test]
fn a_409_on_live_data_says_the_container_is_stopped() {
    let text = friendly_error(Request::Processes, &server_error(409, "Container abc is not running")).unwrap();
    assert_eq!(text, t("error-stopped"));
    assert!(!text.contains("409"));
    let paused = friendly_error(Request::Processes, &server_error(409, "Container abc is paused")).unwrap();
    assert_eq!(paused, t("error-paused"));
}

#[test]
fn connection_errors_are_readable() {
    use std::io::{Error, ErrorKind};
    let io = |kind| DockerError::IOError { err: Error::new(kind, "os error text") };
    let unreachable = Some(t("error-unreachable"));
    assert_eq!(friendly_error(Request::Other, &io(ErrorKind::ConnectionRefused)), unreachable);
    assert_eq!(friendly_error(Request::Other, &io(ErrorKind::NotFound)), unreachable);
    assert_eq!(friendly_error(Request::Other, &io(ErrorKind::HostUnreachable)), unreachable);
    assert_eq!(friendly_error(Request::Other, &io(ErrorKind::PermissionDenied)), Some(t("error-socket-permission")));
    assert_eq!(friendly_error(Request::Other, &io(ErrorKind::TimedOut)), Some(t("error-timeout")));
    assert_eq!(friendly_error(Request::Other, &DockerError::RequestTimeoutError), Some(t("error-timeout")));
    assert_eq!(friendly_error(Request::Other, &DockerError::SocketNotFoundError("/x".into())), unreachable);
    let scheme = DockerError::UnsupportedURISchemeError { uri: "ftp://h".into() };
    assert_eq!(friendly_error(Request::Other, &scheme), Some(t("error-host-scheme")));
    assert_eq!(friendly_error(Request::Other, &io(ErrorKind::InvalidData)), None);
}

#[test]
fn known_codes_are_translated_and_unknown_ones_keep_their_text() {
    assert_eq!(friendly_error(Request::Other, &server_error(404, "No such container")), Some(t("error-gone")));
    assert_eq!(friendly_error(Request::Other, &server_error(403, "denied")), Some(t("error-forbidden")));
    assert_eq!(friendly_error(Request::Processes, &server_error(500, "x is not running")), Some(t("error-stopped")));
    assert_eq!(friendly_error(Request::Other, &server_error(418, "teapot")), None);
    assert_eq!(friendly_error(Request::Processes, &server_error(500, "boom")), None);
    let kept = explain(Request::Processes, "error-top", server_error(418, "teapot"));
    assert!(format!("{kept:#}").contains("teapot"));
}
