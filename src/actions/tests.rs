use super::*;
use crate::model::fixtures::snapshot;

fn menu(kind: Kind, id: &str) -> Modal {
    open(&snapshot(), kind, id, &[], None, None).expect("has actions")
}

fn entries_of(modal: &Modal) -> Vec<MenuEntry> {
    let Modal::Menu { entries, .. } = modal else { panic!("menu expected") };
    entries.clone()
}

/// Where the entry of this action is in the menu of the element (the related tabs come first, then the actions).
fn at(modal: &Modal, action: Action) -> usize {
    entries_of(modal).iter().position(|e| *e == MenuEntry::Action(action)).expect("the menu has that action")
}

fn is_action(entry: &MenuEntry) -> bool {
    matches!(entry, MenuEntry::Action(_))
}

fn keep(outcome: Outcome) -> Modal {
    match outcome {
        Outcome::Keep(m) => m,
        other => panic!("expected the popup to stay, got {other:?}"),
    }
}

#[test]
fn actions_depend_on_the_kind_and_the_state() {
    let s = snapshot();
    // web runs, worker is stopped.
    assert_eq!(
        available(&s, Kind::Containers, "w1"),
        [Action::Shell, Action::Attach, Action::Stop, Action::Restart, Action::Pause, Action::Remove, Action::SaveLogs]
    );
    assert_eq!(
        available(&s, Kind::Containers, "k1"),
        [Action::Start, Action::Restart, Action::Remove, Action::SaveLogs]
    );
    assert_eq!(available(&s, Kind::Images, "aaa"), [Action::Remove]);
    assert_eq!(available(&s, Kind::Volumes, "data"), [Action::Remove]);
    assert!(available(&s, Kind::Services, "shop/web").is_empty());
    assert!(available(&s, Kind::Containers, "nope").is_empty());
    // Services have no actions of their own; the menu still offers copying and the like.
    assert!(!entries_of(&open(&s, Kind::Services, "shop/web", &[], None, None).unwrap()).iter().any(is_action));
}

#[test]
fn exec_needs_a_running_container_that_is_not_paused() {
    assert!(exec_available(true, false));
    assert!(!exec_available(true, true)); // `running` is true for a paused container too
    assert!(!exec_available(false, false));
    assert!(!exec_available(false, true));
}

#[test]
fn the_shell_shortcut_opens_a_confirmation_only_where_exec_works() {
    let mut s = snapshot();
    // w1 runs, k1 is stopped.
    let Some(Modal::Confirm { action, impact, .. }) = open_shell(&s, Kind::Containers, "w1") else {
        panic!("confirmation expected")
    };
    assert_eq!((action, impact.privileged), (Action::Shell, false));
    assert!(open_shell(&s, Kind::Containers, "k1").is_none());
    assert!(open_shell(&s, Kind::Images, "aaa").is_none());
    let c = s.containers.iter_mut().find(|c| c.id == "w1").unwrap();
    c.privileged = true;
    let Some(Modal::Confirm { impact, .. }) = open_shell(&s, Kind::Containers, "w1") else { panic!() };
    assert!(impact.privileged);
    let c = s.containers.iter_mut().find(|c| c.id == "w1").unwrap();
    c.paused = true;
    assert!(open_shell(&s, Kind::Containers, "w1").is_none());
}

#[test]
fn predefined_networks_cannot_be_removed_but_others_can() {
    let s = snapshot();
    assert!(available(&s, Kind::Networks, "n2").is_empty()); // bridge
    assert!(!entries_of(&open(&s, Kind::Networks, "n2", &[], None, None).unwrap()).iter().any(is_action));
    assert_eq!(available(&s, Kind::Networks, "n1"), [Action::Remove]);
    assert!(available(&s, Kind::Networks, "nope").is_empty());
}

#[test]
fn network_impact_lists_the_attached_containers() {
    let s = snapshot();
    assert_eq!(impact(&s, &target(&s, Kind::Networks, "n1")).containers, ["web", "worker"]);
    assert!(impact(&s, &target(&s, Kind::Networks, "n3")).containers.is_empty());
    let remove = at(&menu(Kind::Networks, "n1"), Action::Remove);
    let m = keep(menu_step(&s, menu(Kind::Networks, "n1"), MenuInput::Pick(remove)));
    let Modal::Confirm { action, impact, target } = m else { panic!("confirmation expected") };
    assert_eq!((action, target.name.as_str()), (Action::Remove, "shopnet"));
    assert_eq!(impact.containers, ["web", "worker"]);
}

#[test]
fn a_paused_container_can_only_be_resumed_or_stopped() {
    let mut s = snapshot();
    let c = s.containers.iter_mut().find(|c| c.id == "w1").unwrap();
    c.paused = true;
    assert_eq!(available(&s, Kind::Containers, "w1"), [Action::Unpause, Action::Stop, Action::SaveLogs]);
}

#[test]
fn impact_lists_who_uses_an_image_or_a_volume() {
    let s = snapshot();
    let image = impact(&s, &target(&s, Kind::Images, "aaa"));
    assert_eq!(image.containers, ["web", "worker"]);
    let volume = impact(&s, &target(&s, Kind::Volumes, "logs"));
    assert_eq!(volume.containers, ["worker"]);
    assert!(impact(&s, &target(&s, Kind::Images, "ccc")).containers.is_empty());
    assert!(impact(&s, &target(&s, Kind::Volumes, "unused")).containers.is_empty());
    let container = impact(&s, &target(&s, Kind::Containers, "w1"));
    assert_eq!(container.service.as_deref(), Some("shop/web"));
    assert_eq!(impact(&s, &target(&s, Kind::Containers, "c1")), Impact::default());
}

#[test]
fn the_menu_moves_within_its_bounds() {
    let s = snapshot();
    let mut m = menu(Kind::Containers, "w1");
    let last = entries_of(&m).len() - 1;
    m = keep(menu_step(&s, m, MenuInput::Up));
    assert!(matches!(m, Modal::Menu { cursor: 0, .. }));
    for _ in 0..(last + 3) {
        m = keep(menu_step(&s, m, MenuInput::Down));
    }
    assert!(matches!(&m, Modal::Menu { cursor, .. } if *cursor == last));
    m = keep(menu_step(&s, m, MenuInput::Ignore));
    assert!(matches!(&m, Modal::Menu { cursor, .. } if *cursor == last));
    assert_eq!(menu_step(&s, m, MenuInput::Cancel), Outcome::Close);
}

#[test]
fn choosing_opens_the_confirmation_with_the_impact() {
    let s = snapshot();
    let remove = at(&menu(Kind::Images, "aaa"), Action::Remove);
    let m = keep(menu_step(&s, menu(Kind::Images, "aaa"), MenuInput::Pick(remove)));
    let Modal::Confirm { action, impact, target } = m else { panic!("confirmation expected") };
    assert_eq!((action, target.name.as_str()), (Action::Remove, "nginx:1"));
    assert_eq!(impact.containers, ["web", "worker"]);
    // A click on an entry that does not exist changes nothing.
    let m = keep(menu_step(&s, menu(Kind::Images, "aaa"), MenuInput::Pick(99)));
    assert!(matches!(m, Modal::Menu { .. }));
    let w1 = menu(Kind::Containers, "w1");
    let m = keep(menu_step(&s, menu(Kind::Containers, "w1"), MenuInput::Pick(at(&w1, Action::Attach))));
    assert!(matches!(m, Modal::Confirm { action: Action::Attach, .. }));
    let m = keep(menu_step(&s, menu(Kind::Containers, "w1"), MenuInput::Pick(at(&w1, Action::Pause))));
    assert!(matches!(m, Modal::Confirm { action: Action::Pause, .. }));
}

#[test]
fn only_a_yes_confirms_and_anything_else_cancels() {
    let s = snapshot();
    let remove = at(&menu(Kind::Volumes, "data"), Action::Remove);
    let confirm = || keep(menu_step(&s, menu(Kind::Volumes, "data"), MenuInput::Pick(remove)));
    assert_eq!(confirm_step(confirm(), false), Outcome::Close);
    let Outcome::Run(done) = confirm_step(confirm(), true) else { panic!("must run") };
    assert_eq!((done.action, done.target.id.as_str()), (Action::Remove, "data"));
    // A menu is not a confirmation: even a yes does nothing there.
    assert_eq!(confirm_step(menu(Kind::Volumes, "data"), true), Outcome::Close);
}

#[test]
fn no_path_from_the_menu_runs_anything_without_the_confirmation() {
    let s = snapshot();
    let inputs = [
        MenuInput::Down,
        MenuInput::Up,
        MenuInput::Choose,
        MenuInput::Pick(0),
        MenuInput::Pick(99),
        MenuInput::Cancel,
        MenuInput::Ignore,
    ];
    for input in inputs {
        // `menu_step` cannot return `Run`: it has no way to build a `Confirmed`.
        assert!(!matches!(menu_step(&s, menu(Kind::Containers, "k1"), input), Outcome::Run(_)));
    }
}

#[test]
fn the_attach_shortcut_opens_a_confirmation_only_for_running_containers() {
    let s = snapshot();
    let Some(Modal::Confirm { action, .. }) = open_attach(&s, Kind::Containers, "w1") else { panic!() };
    assert_eq!(action, Action::Attach);
    assert!(open_attach(&s, Kind::Containers, "k1").is_none()); // stopped
    assert!(open_attach(&s, Kind::Images, "aaa").is_none());
}

fn names(targets: &[Target]) -> Vec<&str> {
    targets.iter().map(|t| t.name.as_str()).collect()
}

#[test]
fn prune_containers_lists_only_the_exited_ones() {
    let mut s = snapshot();
    assert!(prune_candidates(&s, Kind::Containers).is_empty()); // fixtures: nothing marked as exited
    for c in &mut s.containers {
        c.exited = !c.running;
    }
    assert_eq!(names(&prune_candidates(&s, Kind::Containers)), ["worker"]);
    // A paused one is alive: never a candidate.
    s.containers.iter_mut().find(|c| c.id == "w1").unwrap().paused = true;
    assert_eq!(names(&prune_candidates(&s, Kind::Containers)), ["worker"]);
}

#[test]
fn prune_images_skips_the_ones_a_stopped_container_uses() {
    let mut s = snapshot();
    // aaa is used by web and worker, bbb by cache; ccc (dangling) by nobody.
    assert_eq!(names(&prune_candidates(&s, Kind::Images)), ["ccc"]);
    s.containers.retain(|c| c.id != "c1");
    assert_eq!(names(&prune_candidates(&s, Kind::Images)), ["ccc", "redis:7"]);
    // Only a stopped container keeps `aaa` out.
    s.containers.retain(|c| c.id == "k1");
    assert_eq!(names(&prune_candidates(&s, Kind::Images)), ["ccc", "redis:7"]);
    s.containers.clear();
    assert_eq!(prune_candidates(&s, Kind::Images).len(), 3);
}

#[test]
fn prune_volumes_and_networks_skip_the_used_and_the_predefined() {
    let s = snapshot();
    assert_eq!(names(&prune_candidates(&s, Kind::Volumes)), ["unused"]);
    // bridge (n2) is predefined; shopnet is used; idle is free.
    assert_eq!(names(&prune_candidates(&s, Kind::Networks)), ["idle"]);
    let mut s = s;
    s.containers.clear();
    assert_eq!(names(&prune_candidates(&s, Kind::Networks)), ["idle", "shopnet"]);
    assert_eq!(names(&prune_candidates(&s, Kind::Volumes)), ["data", "logs", "unused"]);
    assert!(prune_candidates(&s, Kind::Services).is_empty());
}

#[test]
fn prune_size_adds_up_the_images_only() {
    let mut s = snapshot();
    s.containers.clear();
    let images = prune_candidates(&s, Kind::Images);
    assert_eq!(prune_size(&s, &images), Some(142_002_005));
    assert_eq!(prune_size(&s, &prune_candidates(&s, Kind::Volumes)), None);
}

fn prune_confirm(s: &Snapshot, kind: Kind) -> Modal {
    let i = CLEAN_ENTRIES.iter().position(|e| *e == CleanEntry::Prune(kind)).unwrap();
    keep(clean_menu_step(s, None, open_clean(), MenuInput::Pick(i)))
}

#[test]
fn the_prune_menu_shows_the_list_or_says_there_is_nothing() {
    let s = snapshot();
    let Modal::PruneConfirm { kind, targets, bytes } = prune_confirm(&s, Kind::Images) else { panic!() };
    assert_eq!((kind, names(&targets), bytes), (Kind::Images, vec!["ccc"], Some(5)));
    // No container is exited in the fixtures: nothing to clean, and nothing to confirm.
    assert_eq!(prune_confirm(&s, Kind::Containers), Modal::PruneEmpty { kind: Kind::Containers });
    assert_eq!(confirm_step(Modal::PruneEmpty { kind: Kind::Containers }, true), Outcome::Close);
    let m = keep(clean_menu_step(&s, None, open_clean(), MenuInput::Down));
    assert_eq!(m, Modal::CleanMenu { cursor: 1 });
    let m = keep(clean_menu_step(&s, None, m, MenuInput::Choose));
    assert!(matches!(m, Modal::PruneConfirm { kind: Kind::Images, .. }));
    assert_eq!(clean_menu_step(&s, None, open_clean(), MenuInput::Cancel), Outcome::Close);
    let m = keep(clean_menu_step(&s, None, open_clean(), MenuInput::Pick(99)));
    assert_eq!(m, Modal::CleanMenu { cursor: 0 });
}

#[test]
fn a_prune_only_runs_after_an_explicit_yes_with_the_shown_list() {
    let s = snapshot();
    let inputs = [MenuInput::Down, MenuInput::Up, MenuInput::Choose, MenuInput::Pick(1), MenuInput::Ignore];
    for input in inputs {
        // The menu has no way to build a `PruneConfirmed`.
        assert!(!matches!(clean_menu_step(&s, None, open_clean(), input), Outcome::RunPrune(_)));
    }
    let shown = prune_confirm(&s, Kind::Volumes);
    assert_eq!(confirm_step(shown.clone(), false), Outcome::Close);
    assert_eq!(confirm_step(open_clean(), true), Outcome::Close);
    let Outcome::RunPrune(done) = confirm_step(shown, true) else { panic!("must run") };
    assert_eq!((done.kind, done.targets.len(), done.targets[0].id.as_str()), (Kind::Volumes, 1, "unused"));
}

#[test]
fn only_removing_is_destructive() {
    assert!(Action::Remove.destructive());
    assert!(
        ![Action::Shell, Action::Attach, Action::Start, Action::Stop, Action::Restart, Action::Pause, Action::Unpause]
            .iter()
            .any(|a| a.destructive())
    );
}
fn visible(s: &Snapshot) -> Vec<String> {
    s.ids(Kind::Containers)
}

fn group_names(groups: &[BulkGroup]) -> Vec<(BulkScope, Vec<&str>)> {
    groups.iter().map(|g| (g.scope, names(&g.members))).collect()
}

#[test]
fn groups_by_service_project_and_visible() {
    let s = snapshot();
    // web (w1) and worker (k1) are in shop/web? see the fixtures: only the groups' shape is checked here.
    let offer = bulk_offer(&s, Kind::Containers, Some("w1"), &visible(&s)).unwrap();
    let scopes: Vec<BulkScope> = offer.iter().map(|g| g.scope).collect();
    assert_eq!(scopes, [BulkScope::Service, BulkScope::Project, BulkScope::Visible]);
    assert_eq!(offer[0].name, "web");
    assert_eq!(offer[1].name, "shop");
    assert!(offer[1].members.len() >= offer[0].members.len());
    assert_eq!(offer[2].members.len(), s.containers.len());
    // From the table of services the visible containers are not offered.
    let offer = bulk_offer(&s, Kind::Services, Some("shop/web"), &[]).unwrap();
    assert_eq!(offer.iter().map(|g| g.scope).collect::<Vec<_>>(), [BulkScope::Service, BulkScope::Project]);
}

#[test]
fn visible_follows_the_filter_and_an_empty_list_offers_nothing() {
    let s = snapshot();
    let one = vec!["k1".to_owned()];
    let offer = bulk_offer(&s, Kind::Containers, Some("k1"), &one).unwrap();
    assert_eq!(group_names(&offer).last().unwrap(), &(BulkScope::Visible, vec!["worker"]));
    assert_eq!(bulk_offer(&s, Kind::Containers, None, &[]), Err(BulkNote::NoGroup));
    assert_eq!(bulk_offer(&s, Kind::Images, Some("aaa"), &[]), Err(BulkNote::NoGroup));
    assert_eq!(bulk_offer(&Snapshot::default(), Kind::Containers, None, &[]), Err(BulkNote::NoGroup));
    assert_eq!(open_bulk(&s, Kind::Volumes, None, &[]), Modal::BulkNote(BulkNote::NoGroup));
}

fn bulk_confirm(s: &Snapshot, action: Action) -> Modal {
    let groups = bulk_offer(s, Kind::Containers, Some("w1"), &visible(s)).unwrap();
    let i = groups.iter().position(|g| g.scope == BulkScope::Visible).unwrap();
    let menu = keep(bulk_menu_step(Modal::BulkMenu { groups, cursor: 0 }, MenuInput::Pick(i)));
    let a = BULK_ACTIONS.iter().position(|b| *b == action).unwrap();
    keep(bulk_actions_step(s, menu, MenuInput::Pick(a)))
}

#[test]
fn each_action_picks_only_the_containers_it_applies_to() {
    let mut s = snapshot();
    for c in &mut s.containers {
        c.exited = !c.running;
    }
    // w1 runs, k1 is stopped.
    let Modal::BulkConfirm { targets, .. } = bulk_confirm(&s, Action::Remove) else { panic!() };
    assert_eq!(names(&targets), ["worker"]);
    let Modal::BulkConfirm { targets, .. } = bulk_confirm(&s, Action::Stop) else { panic!() };
    assert!(targets.iter().all(|t| s.containers.iter().any(|c| c.id == t.id && c.running)));
    // Nothing paused: nothing to resume, and no confirmation for it.
    assert_eq!(bulk_confirm(&s, Action::Unpause), Modal::BulkNote(BulkNote::NothingToDo));
    s.containers.iter_mut().find(|c| c.id == "w1").unwrap().paused = true;
    let Modal::BulkConfirm { targets, .. } = bulk_confirm(&s, Action::Unpause) else { panic!() };
    assert_eq!(names(&targets), ["web"]);
    // A paused container is neither restarted nor paused again.
    let c = s.containers.iter().find(|c| c.id == "w1").unwrap();
    assert!(!bulk_applies(Action::Restart, c) && !bulk_applies(Action::Pause, c) && bulk_applies(Action::Stop, c));
}

#[test]
fn a_bulk_action_only_runs_after_an_explicit_yes_and_never_when_empty() {
    let s = snapshot();
    let groups = bulk_offer(&s, Kind::Containers, Some("w1"), &visible(&s)).unwrap();
    let menus = [
        Modal::BulkMenu { groups: groups.clone(), cursor: 0 },
        Modal::BulkActions { group: groups[0].clone(), cursor: 0 },
    ];
    let inputs =
        [MenuInput::Down, MenuInput::Up, MenuInput::Choose, MenuInput::Pick(0), MenuInput::Pick(99), MenuInput::Ignore];
    for input in inputs {
        // Neither menu can build a `BulkConfirmed`.
        assert!(!matches!(bulk_menu_step(menus[0].clone(), input), Outcome::RunBulk(_)));
        assert!(!matches!(bulk_actions_step(&s, menus[1].clone(), input), Outcome::RunBulk(_)));
    }
    let shown = bulk_confirm(&s, Action::Stop);
    assert_eq!(confirm_step(shown.clone(), false), Outcome::Close);
    assert_eq!(confirm_step(menus[0].clone(), true), Outcome::Close);
    assert_eq!(confirm_step(Modal::BulkNote(BulkNote::NothingToDo), true), Outcome::Close);
    let empty = Modal::BulkConfirm { group: groups[0].clone(), action: Action::Stop, targets: Vec::new() };
    assert_eq!(confirm_step(empty, true), Outcome::Close);
    let Outcome::RunBulk(done) = confirm_step(shown.clone(), true) else { panic!("must run") };
    let Modal::BulkConfirm { targets, .. } = shown else { panic!() };
    assert_eq!((done.action, done.targets), (Action::Stop, targets));
}

#[test]
fn the_bulk_menus_move_within_their_bounds() {
    let s = snapshot();
    let groups = bulk_offer(&s, Kind::Containers, Some("w1"), &visible(&s)).unwrap();
    let mut m = Modal::BulkMenu { groups, cursor: 0 };
    for _ in 0..9 {
        m = keep(bulk_menu_step(m, MenuInput::Down));
    }
    assert!(matches!(m, Modal::BulkMenu { cursor: 2, .. }));
    assert_eq!(bulk_menu_step(m, MenuInput::Cancel), Outcome::Close);
    let group = BulkGroup { scope: BulkScope::Visible, name: String::new(), members: Vec::new() };
    let mut m = Modal::BulkActions { group, cursor: 0 };
    for _ in 0..9 {
        m = keep(bulk_actions_step(&s, m, MenuInput::Down));
    }
    assert!(matches!(m, Modal::BulkActions { cursor: 4, .. }));
    // A group with nothing in it cannot reach a confirmation.
    assert_eq!(keep(bulk_actions_step(&s, m, MenuInput::Choose)), Modal::BulkNote(BulkNote::NothingToDo));
}

fn echo_command(kinds: &[Kind], attach: bool) -> CustomCommand {
    CustomCommand {
        name: "Echo".into(),
        kinds: kinds.to_vec(),
        command: vec!["echo".into(), "{{name}}".into()],
        attach,
    }
}

#[test]
fn custom_commands_come_after_the_built_in_actions_in_file_order() {
    let s = snapshot();
    let mut second = echo_command(&[Kind::Containers], false);
    second.name = "Second".into();
    let all = [echo_command(&[Kind::Containers, Kind::Services], false), second, echo_command(&[Kind::Images], false)];
    let entries = entries_of(&open(&s, Kind::Containers, "w1", &all, None, None).unwrap());
    let custom: Vec<&str> = entries
        .iter()
        .filter_map(|e| if let MenuEntry::Custom(c) = e { Some(c.name.as_str()) } else { None })
        .collect();
    assert_eq!(custom, ["Echo", "Second"]);
    // The custom ones are the last entries, after the built-in actions.
    assert!(entries[..entries.len() - 2].iter().all(|e| !matches!(e, MenuEntry::Custom(_))));
    assert_eq!(entries.iter().filter(|e| is_action(e)).count(), 7);
    // A custom command for another kind is not offered.
    let for_networks = entries_of(&open(&s, Kind::Networks, "n2", &all, None, None).unwrap());
    assert!(!for_networks.iter().any(|e| matches!(e, MenuEntry::Custom(_))));
    // Not for an element that does not exist.
    assert!(open(&s, Kind::Services, "nope", &all, None, None).is_none());
}

#[test]
fn choosing_a_custom_command_shows_the_expanded_command_and_runs_only_after_a_yes() {
    let s = snapshot();
    let all = [echo_command(&[Kind::Containers], true)];
    let menu = open(&s, Kind::Containers, "w1", &all, None, None).unwrap();
    // The custom one is the last entry; the ones before it are built-in.
    let last = entries_of(&menu).len() - 1;
    let shown = keep(menu_step(&s, menu.clone(), MenuInput::Pick(last)));
    assert_eq!(
        shown,
        Modal::CustomConfirm { name: "Echo".into(), command: vec!["echo".into(), "web".into()], attach: true }
    );
    assert!(matches!(keep(menu_step(&s, menu.clone(), MenuInput::Pick(last + 1))), Modal::Menu { .. }));
    let mut m = menu;
    for _ in 0..=last + 2 {
        m = keep(menu_step(&s, m, MenuInput::Down));
    }
    assert!(matches!(&m, Modal::Menu { cursor, .. } if *cursor == last));
    assert!(matches!(keep(menu_step(&s, m, MenuInput::Choose)), Modal::CustomConfirm { .. }));
    assert_eq!(confirm_step(shown.clone(), false), Outcome::Close);
    let Outcome::RunCustom(done) = confirm_step(shown, true) else { panic!("must run") };
    assert_eq!((done.command, done.attach), (vec!["echo".to_owned(), "web".to_owned()], true));
}

#[test]
fn no_path_from_the_menu_runs_a_custom_command_without_the_confirmation() {
    let s = snapshot();
    let all = [echo_command(&[Kind::Services], false)];
    let inputs =
        [MenuInput::Down, MenuInput::Up, MenuInput::Choose, MenuInput::Pick(0), MenuInput::Pick(99), MenuInput::Ignore];
    for input in inputs {
        let menu = open(&s, Kind::Services, "shop/web", &all, None, None).unwrap();
        assert!(!matches!(menu_step(&s, menu, input), Outcome::RunCustom(_)));
    }
    let menu = open(&s, Kind::Services, "shop/web", &all, None, None).unwrap();
    assert_eq!(confirm_step(menu, true), Outcome::Close);
    let empty = Modal::CustomConfirm { name: "x".into(), command: Vec::new(), attach: false };
    assert_eq!(confirm_step(empty, true), Outcome::Close);
}

#[test]
fn an_empty_compose_command_is_never_run() {
    let empty = Modal::ComposeConfirm {
        action: ComposeAction::Down,
        project: "p".into(),
        command: Vec::new(),
        env: Vec::new(),
        volumes: Vec::new(),
        armed: false,
    };
    assert_eq!(confirm_step(empty, true), Outcome::Close);
    let shown = Modal::ComposeConfirm {
        action: ComposeAction::Down,
        project: "p".into(),
        command: vec!["docker".into(), "compose".into(), "down".into()],
        env: vec![("DOCKER_HOST".into(), "ssh://box".into())],
        volumes: Vec::new(),
        armed: false,
    };
    assert_eq!(confirm_step(shown.clone(), false), Outcome::Close);
    let Outcome::RunCompose(done) = confirm_step(shown, true) else { panic!("must run") };
    assert_eq!(done.command, ["docker", "compose", "down"]);
    assert_eq!(done.env, [("DOCKER_HOST".to_owned(), "ssh://box".to_owned())]);
}

#[test]
fn the_output_keeps_only_the_last_lines() {
    let mut output = ComposeOutput::new("t".into());
    for i in 0..OUTPUT_LINES + 10 {
        output.push(i.to_string());
    }
    assert_eq!((output.lines.len(), output.lines[0].as_str()), (OUTPUT_LINES, "10"));
}

#[test]
fn one_menu_holds_every_prune_and_every_tool() {
    let s = snapshot();
    for kind in PRUNE_KINDS {
        assert!(CLEAN_ENTRIES.contains(&CleanEntry::Prune(kind)));
    }
    for tool in crate::tools::CLEAN_TOOLS {
        assert!(CLEAN_ENTRIES.contains(&CleanEntry::Tool(tool)));
    }
    // A tool picked in the same menu goes to its confirmation, naming the daemon.
    let i = CLEAN_ENTRIES.iter().position(|e| *e == CleanEntry::Tool(CleanTool::SystemPruneAll)).unwrap();
    let m = keep(clean_menu_step(&s, Some("ssh://box"), open_clean(), MenuInput::Pick(i)));
    assert!(matches!(m, Modal::ToolConfirm { tool: CleanTool::SystemPruneAll, host: Some(_), armed: false, .. }));
}

#[test]
fn down_with_volumes_needs_two_yes_and_lists_the_volumes() {
    use crate::model::Container;
    let mut c = Container::default();
    c.labels.insert("com.docker.compose.project".into(), "shop".into());
    c.volumes = vec!["shop_db".into(), "shop_cache".into()];
    let mut other = Container::default();
    other.labels.insert("com.docker.compose.project".into(), "blog".into());
    other.volumes = vec!["blog_data".into()];
    let mut twice = Container::default();
    twice.labels.insert("com.docker.compose.project".into(), "shop".into());
    twice.volumes = vec!["shop_db".into()];
    let snapshot = Snapshot::new(Vec::new(), vec![c, other, twice], Vec::new());
    assert_eq!(crate::compose::project_volumes(&snapshot, "shop"), ["shop_cache", "shop_db"]);
    assert!(crate::compose::project_volumes(&snapshot, "none").is_empty());

    let first = Modal::ComposeConfirm {
        action: ComposeAction::DownVolumes,
        project: "shop".into(),
        command: vec!["docker".into(), "compose".into(), "down".into(), "--volumes".into()],
        env: Vec::new(),
        volumes: vec!["shop_db".into()],
        armed: false,
    };
    // The first yes only arms it, the second runs it; a no at any point cancels.
    assert_eq!(confirm_step(first.clone(), false), Outcome::Close);
    let Outcome::Keep(armed) = confirm_step(first, true) else { panic!("first yes must only arm") };
    assert!(matches!(armed, Modal::ComposeConfirm { armed: true, .. }));
    assert_eq!(confirm_step(armed.clone(), false), Outcome::Close);
    let Outcome::RunCompose(done) = confirm_step(armed, true) else { panic!("second yes must run") };
    assert_eq!(done.command.last().map(String::as_str), Some("--volumes"));
    // The plain down is confirmed once.
    let plain = Modal::ComposeConfirm {
        action: ComposeAction::Down,
        project: "shop".into(),
        command: vec!["docker".into(), "compose".into(), "down".into()],
        env: Vec::new(),
        volumes: Vec::new(),
        armed: false,
    };
    assert!(matches!(confirm_step(plain, true), Outcome::RunCompose(_)));
}
