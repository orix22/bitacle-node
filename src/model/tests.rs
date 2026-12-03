use super::fixtures::snapshot;
use super::*;

#[test]
fn image_leads_to_containers_and_then_volumes() {
    let s = snapshot();
    assert_eq!(s.related(Kind::Images, "aaa", Kind::Containers), ["w1", "k1"]);
    assert_eq!(s.related(Kind::Images, "aaa", Kind::Volumes), ["data", "logs"]);
    assert_eq!(s.related(Kind::Containers, "k1", Kind::Volumes), ["data", "logs"]);
    assert!(s.related(Kind::Images, "ccc", Kind::Containers).is_empty());
}

#[test]
fn volume_leads_to_containers_images_and_services() {
    let s = snapshot();
    assert_eq!(s.related(Kind::Volumes, "data", Kind::Containers), ["w1", "k1"]);
    assert_eq!(s.related(Kind::Volumes, "data", Kind::Images), ["aaa"]); // no repeats
    assert_eq!(s.related(Kind::Volumes, "data", Kind::Services), ["shop/web", "shop/worker"]);
}

#[test]
fn a_stopped_container_still_counts() {
    let s = snapshot();
    // `logs` is only mounted by the stopped worker.
    assert_eq!(s.related(Kind::Volumes, "logs", Kind::Containers), ["k1"]);
    assert_eq!(s.row(Kind::Volumes, "logs")[3], "1");
}

#[test]
fn bind_mounts_are_not_volumes() {
    let s = snapshot();
    assert!(s.related(Kind::Containers, "c1", Kind::Volumes).is_empty());
}

#[test]
fn services_come_from_the_compose_labels() {
    let s = snapshot();
    assert_eq!(s.ids(Kind::Services), ["shop/web", "shop/worker"]);
    assert_eq!(s.related(Kind::Services, "shop/web", Kind::Containers), ["w1"]);
    assert_eq!(s.related(Kind::Containers, "c1", Kind::Services), Vec::<String>::new());
    assert_eq!(s.row(Kind::Services, "shop/web"), ["shop", "web", "1/1"]);
    assert!(s.dimmed(Kind::Services, "shop/worker"));
    assert!(!s.dimmed(Kind::Services, "shop/web"));
}

#[test]
fn every_pair_of_kinds_is_answered_by_the_same_function() {
    let s = snapshot();
    for from in Kind::ALL {
        for to in Kind::ALL {
            for id in s.ids(from) {
                let related = s.related(from, &id, to);
                assert!(related.iter().all(|r| s.ids(to).contains(r)), "{from:?} {id} -> {to:?}");
            }
        }
    }
}

#[test]
fn network_leads_to_containers_and_back() {
    let s = snapshot();
    assert_eq!(s.ids(Kind::Networks), ["n2", "n3", "n1"]); // bridge, idle, shopnet
    assert_eq!(s.related(Kind::Networks, "n1", Kind::Containers), ["w1", "k1"]);
    assert_eq!(s.related(Kind::Containers, "w1", Kind::Networks), ["n1"]);
    assert_eq!(s.related(Kind::Networks, "n1", Kind::Images), ["aaa"]);
    assert_eq!(s.related(Kind::Networks, "n1", Kind::Volumes), ["data", "logs"]);
    assert_eq!(s.related(Kind::Volumes, "logs", Kind::Networks), ["n1"]);
    assert!(s.related(Kind::Networks, "n3", Kind::Containers).is_empty());
    assert_eq!(s.items(Kind::Networks, Some((Kind::Containers, "c1"))), ["n2"]);
    assert_eq!(s.label(Kind::Networks, "n1"), "shopnet");
}

#[test]
fn a_network_row_shows_name_driver_scope_and_container_count() {
    let s = snapshot();
    assert_eq!(s.row(Kind::Networks, "n1"), ["shopnet", "bridge", "local", "2"]);
    assert_eq!(s.row(Kind::Networks, "n3")[3], "0");
    assert!(s.row(Kind::Networks, "nope").is_empty());
}

#[test]
fn only_docker_made_networks_are_predefined() {
    let s = snapshot();
    assert!(s.network("n2").unwrap().is_predefined());
    assert!(!s.network("n1").unwrap().is_predefined());
    let net = |name: &str| Network { id: "x".into(), name: name.into(), driver: String::new(), scope: String::new() };
    assert!(["bridge", "host", "none"].iter().all(|n| net(n).is_predefined()));
    assert!(!net("bitacle-node-test-a").is_predefined());
}

#[test]
fn items_are_filtered_by_scope_in_table_order() {
    let s = snapshot();
    assert_eq!(s.items(Kind::Volumes, None), ["data", "logs", "unused"]);
    assert_eq!(s.items(Kind::Volumes, Some((Kind::Images, "aaa"))), ["data", "logs"]);
    assert_eq!(s.items(Kind::Containers, Some((Kind::Volumes, "data"))), ["w1", "k1"]); // by name: web, worker
}

#[test]
fn rows_have_one_cell_per_column() {
    let s = snapshot();
    for kind in Kind::ALL {
        for id in s.ids(kind) {
            assert_eq!(s.row(kind, &id).len(), kind.columns().len(), "{kind:?} {id}");
        }
    }
    assert_eq!(s.row(Kind::Images, "aaa"), ["aaa", "nginx:1", "142MB", "2"]);
    assert_eq!(s.row(Kind::Images, "ccc")[1], "<none>");
}

#[test]
fn sizes_are_decimal_like_docker() {
    assert_eq!(human_size(0), "0B");
    assert_eq!(human_size(999), "999B");
    assert_eq!(human_size(1_000), "1kB");
    assert_eq!(human_size(1_500), "1.5kB");
    assert_eq!(human_size(12_345_678), "12.35MB");
    assert_eq!(human_size(142_000_000), "142MB");
    assert_eq!(human_size(1_230_000_000), "1.23GB");
}

#[test]
fn an_empty_filter_keeps_everything_and_case_is_ignored() {
    let s = snapshot();
    let all = s.ids(Kind::Containers);
    assert_eq!(filter_items(&s, Kind::Containers, all.clone(), FilterField::All, ""), all);
    assert_eq!(filter_items(&s, Kind::Containers, all.clone(), FilterField::All, "WEB"), ["w1"]);
    assert_eq!(filter_items(&s, Kind::Containers, all.clone(), FilterField::All, "img-AAA"), ["w1", "k1"]); // the image cell
    assert_eq!(filter_items(&s, Kind::Containers, all.clone(), FilterField::All, "exited"), ["k1"]); // the status cell
    assert!(filter_items(&s, Kind::Containers, all, FilterField::All, "zzz").is_empty());
    assert_eq!(filter_items(&s, Kind::Images, s.ids(Kind::Images), FilterField::All, "NGI"), ["aaa"]);
}

#[test]
fn each_field_searches_only_its_column() {
    let mut s = snapshot();
    s.containers.iter_mut().find(|c| c.id == "w1").unwrap().ports = "0.0.0.0:8080->80/tcp".into();
    let all = s.ids(Kind::Containers);
    let find = |field, text: &str| filter_items(&s, Kind::Containers, all.clone(), field, text);
    // "aaa" is the image of w1 and k1 but is nobody's name; "web" is a name only.
    assert_eq!(find(FilterField::Image, "AAA"), ["w1", "k1"]);
    assert!(find(FilterField::Name, "aaa").is_empty());
    assert_eq!(find(FilterField::Name, "WOR"), ["k1"]);
    assert!(find(FilterField::Image, "web").is_empty());
    assert_eq!(find(FilterField::Status, "exited"), ["k1"]);
    assert_eq!(find(FilterField::Ports, "8080"), ["w1"]);
    assert!(find(FilterField::Status, "8080").is_empty());
    assert_eq!(find(FilterField::All, "8080"), ["w1"]); // `All` is the old behaviour
    // Other tabs: images are named by their tags, volumes by name.
    let images = s.ids(Kind::Images);
    assert_eq!(filter_items(&s, Kind::Images, images.clone(), FilterField::Name, "redis"), ["bbb"]);
    assert!(filter_items(&s, Kind::Images, images, FilterField::Name, "bbb").is_empty());
    assert_eq!(filter_items(&s, Kind::Volumes, s.ids(Kind::Volumes), FilterField::Name, "LOG"), ["logs"]);
}

#[test]
fn the_field_cycle_skips_what_the_tab_lacks() {
    use FilterField::*;
    let cycle = |kind| {
        let mut seen = vec![All];
        let mut f = All.next(kind);
        while f != All {
            seen.push(f);
            f = f.next(kind);
        }
        seen
    };
    assert_eq!(cycle(Kind::Containers), [All, Name, Image, Status, Ports]);
    assert_eq!(cycle(Kind::Services), [All, Name, Status]);
    assert_eq!(cycle(Kind::Images), [All, Name]);
    assert_eq!(cycle(Kind::Volumes), [All, Name]);
    // A field that the tab lacks (kept from another tab) moves on to the next valid one.
    assert_eq!(Ports.next(Kind::Images), All);
    assert_eq!(Image.next(Kind::Services), Status);
}

#[test]
fn compose_labels_are_searched_but_other_labels_are_not() {
    let mut s = snapshot();
    s.containers[0].labels.insert("com.docker.compose.project".into(), "Shopfront".into());
    s.containers[1].labels.insert("other".into(), "shopfront".into());
    let all = s.ids(Kind::Containers);
    assert_eq!(filter_items(&s, Kind::Containers, all, FilterField::All, "shopfront"), ["c1"]);
}

#[test]
fn hiding_stopped_drops_stopped_containers_and_dead_services() {
    let s = snapshot();
    let hide = Filter { hide_stopped: true, ..Default::default() };
    assert_eq!(hide.apply(&s, Kind::Containers, s.ids(Kind::Containers)), ["c1", "w1"]);
    assert_eq!(hide.apply(&s, Kind::Services, s.ids(Kind::Services)), ["shop/web"]);
    assert_eq!(hide.apply(&s, Kind::Images, s.ids(Kind::Images)).len(), 3); // never hides these
    assert!(!Filter::default().is_active() && hide.is_active());
    let both = Filter { text: "w".into(), hide_stopped: true, ..Default::default() };
    assert_eq!(both.apply(&s, Kind::Containers, s.ids(Kind::Containers)), ["w1"]);
}

fn ids(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_owned()).collect()
}

fn sorted(kind: Kind, column: usize, descending: bool) -> Vec<String> {
    let s = snapshot();
    sort_items(&s, kind, s.ids(kind), Some(Sort { column, descending }))
}

#[test]
fn every_column_sorts_ascending_and_descending() {
    // Table order is aaa (nginx:1), bbb (redis:7), ccc (<none>).
    assert_eq!(sorted(Kind::Images, 0, false), ["aaa", "bbb", "ccc"]);
    assert_eq!(sorted(Kind::Images, 0, true), ["ccc", "bbb", "aaa"]);
    assert_eq!(sorted(Kind::Images, 1, false), ["ccc", "aaa", "bbb"]); // "<none>" < "nginx:1" < "redis:7"
    assert_eq!(sorted(Kind::Images, 2, false), ["ccc", "bbb", "aaa"]);
    assert_eq!(sorted(Kind::Images, 2, true), ["aaa", "bbb", "ccc"]);
    assert_eq!(sorted(Kind::Images, 3, true), ["aaa", "bbb", "ccc"]); // 2, 1, 0 containers
    assert_eq!(sorted(Kind::Services, 0, false), ["shop/web", "shop/worker"]); // tie on the project
    assert_eq!(sorted(Kind::Services, 1, true), ["shop/worker", "shop/web"]);
    assert_eq!(sorted(Kind::Services, 2, true), ["shop/web", "shop/worker"]); // 1 running, 0 running
    assert_eq!(sorted(Kind::Containers, 0, true), ["w1", "k1", "c1"]);
    assert_eq!(sorted(Kind::Containers, 1, false), ["c1", "w1", "k1"]);
    assert_eq!(sorted(Kind::Containers, 2, false), ["w1", "k1", "c1"]); // img-aaa, img-aaa, img-bbb
    // The STATUS column sorts by logical state: what runs comes before what is stopped.
    assert_eq!(sorted(Kind::Containers, 3, false), ["c1", "w1", "k1"]);
    assert_eq!(sorted(Kind::Containers, 3, true), ["k1", "c1", "w1"]);
    assert_eq!(sorted(Kind::Containers, 4, true), ["c1", "w1", "k1"]); // all empty: ties keep the order
    assert_eq!(sorted(Kind::Volumes, 0, true), ["unused", "logs", "data"]);
    assert_eq!(sorted(Kind::Volumes, 1, false), ["data", "logs", "unused"]);
    assert_eq!(sorted(Kind::Volumes, 3, true), ["data", "logs", "unused"]); // 2, 1, 0
    assert_eq!(sorted(Kind::Volumes, 2, true), ["data", "logs", "unused"]); // sizes unknown: ties keep the order
    assert_eq!(sorted(Kind::Networks, 0, false), ["n2", "n3", "n1"]);
    assert_eq!(sorted(Kind::Networks, 1, true), ["n2", "n3", "n1"]);
    assert_eq!(sorted(Kind::Networks, 2, false), ["n2", "n3", "n1"]);
    assert_eq!(sorted(Kind::Networks, 3, true), ["n1", "n2", "n3"]); // 2, 1, 0
}

#[test]
fn sorting_is_stable_with_ties_in_both_directions() {
    let s = snapshot();
    let order = ids(&["k1", "w1", "c1"]);
    // `w1` and `k1` share the image: they keep the order they came in, ascending or descending.
    assert_eq!(
        sort_items(&s, Kind::Containers, order.clone(), Some(Sort { column: 2, descending: false })),
        ["k1", "w1", "c1"]
    );
    assert_eq!(sort_items(&s, Kind::Containers, order, Some(Sort { column: 2, descending: true })), ["c1", "k1", "w1"]);
}

#[test]
fn text_ignores_case_and_numbers_compare_as_numbers() {
    let mut s = snapshot();
    s.containers[0].name = "Zeta".into(); // `c1`: an uppercase name must still sort after "web" and "worker"
    let by_name =
        |descending| sort_items(&s, Kind::Containers, s.ids(Kind::Containers), Some(Sort { column: 1, descending }));
    assert_eq!(by_name(false), ["w1", "k1", "c1"]);
    assert_eq!(by_name(true), ["c1", "k1", "w1"]);
    // 142MB is bigger than 2kB although "142MB" < "2kB" as text.
    assert_eq!(sorted(Kind::Images, 2, true)[0], "aaa");
}

#[test]
fn no_sort_empty_and_unknown_columns_do_not_panic() {
    let s = snapshot();
    assert_eq!(sort_items(&s, Kind::Images, ids(&["ccc", "aaa"]), None), ["ccc", "aaa"]);
    assert_eq!(
        sort_items(&s, Kind::Images, ids(&["ccc", "aaa"]), Some(Sort { column: 9, descending: false })),
        ["ccc", "aaa"]
    );
    assert!(sort_items(&s, Kind::Images, vec![], Some(Sort { column: 0, descending: true })).is_empty());
    let empty = Snapshot::default(); // an id that is not in the snapshot
    assert_eq!(
        sort_items(&empty, Kind::Networks, ids(&["gone"]), Some(Sort { column: 3, descending: false })),
        ["gone"]
    );
}

#[test]
fn pressing_a_column_cycles_ascending_descending_none() {
    let asc = |column| Some(Sort { column, descending: false });
    let desc = |column| Some(Sort { column, descending: true });
    assert_eq!(Sort::press(None, 2), asc(2));
    assert_eq!(Sort::press(asc(2), 2), desc(2));
    assert_eq!(Sort::press(desc(2), 2), None);
    assert_eq!(Sort::press(desc(2), 1), asc(1)); // another column starts over
}

#[test]
fn volume_size_shows_dots_until_read_a_dash_when_not_measured_and_sorts_as_a_number() {
    let mut s = fixtures::snapshot();
    assert_eq!(s.row(Kind::Volumes, "data")[2], "...");
    for (v, size) in
        s.volumes.iter_mut().zip([VolumeSize::Bytes(9_000), VolumeSize::Bytes(10_000), VolumeSize::Unavailable])
    {
        v.size = size;
    }
    assert_eq!(s.row(Kind::Volumes, "unused")[2], "-");
    let ids: Vec<String> = s.volumes.iter().map(|v| v.name.clone()).collect();
    assert_eq!(s.row(Kind::Volumes, &ids[1])[2], "10kB");
    let order = sort_items(&s, Kind::Volumes, ids.clone(), Some(Sort { column: 2, descending: true }));
    assert_eq!(order, [ids[1].clone(), ids[0].clone(), ids[2].clone()]);
}
