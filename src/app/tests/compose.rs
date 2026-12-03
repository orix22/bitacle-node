//! The Compose menu, its confirmation, the editor and the output panel.

use super::*;

#[test]
fn u_says_why_when_compose_cannot_be_used() {
    let mut app = app(); // no tool detected yet, and no labels
    press(&mut app, "u");
    assert!(matches!(app.modal, Some(Modal::ComposeNote(Unavailable::NoTool))));
    confirm(&mut app);
    assert!(app.modal.is_none() && app.take_compose().is_none());
    app.compose_tool = Some(Tool::Plugin);
    press(&mut app, "u");
    assert!(matches!(app.modal, Some(Modal::ComposeNote(Unavailable::NoProject))));
    press(&mut app, "yR"); // the first key closes the note
    assert!(matches!(app.modal, Some(Modal::ComposeNote(Unavailable::NoProject))));
    let mut remote = compose_app("/nonexistent/bitacle-node-test-dir");
    press(&mut remote, "u");
    assert!(matches!(remote.modal, Some(Modal::ComposeNote(Unavailable::NoDirectory))));
    assert!(remote.take_compose().is_none());
}

#[test]
fn with_a_remote_daemon_u_offers_only_restart_and_down_and_runs_them_with_docker_host() {
    // The directory of the labels does not exist here, and that is fine: it is on the other machine.
    let mut app = compose_app("/nonexistent/bitacle-node-test-dir");
    app.remote_host = Some("ssh://box".into());
    press(&mut app, "u");
    let Some(Modal::ComposeMenu { actions, remote, .. }) = &app.modal else { panic!("menu expected") };
    assert_eq!(
        actions,
        &[
            crate::compose::ComposeAction::Restart,
            crate::compose::ComposeAction::Down,
            crate::compose::ComposeAction::DownVolumes
        ]
    );
    assert_eq!(remote.as_deref(), Some("ssh://box"));
    enter(&mut app);
    confirm(&mut app);
    let done = app.take_compose().expect("confirmed");
    assert_eq!(done.command, ["docker", "compose", "-p", "demo", "restart", "cache"]);
    assert_eq!(done.env, [("DOCKER_HOST".to_owned(), "ssh://box".to_owned())]);
}

#[test]
fn with_a_remote_daemon_r_says_the_file_is_on_the_other_machine() {
    let mut app = compose_app("/tmp");
    app.remote_host = Some("tcp://10.0.0.5:2375".into());
    press(&mut app, "R");
    assert!(matches!(app.modal, Some(Modal::ComposeNote(Unavailable::NeedsFiles))));
    assert!(app.take_compose().is_none());
    // Locally the very same labels do offer the rebuild.
    let mut local = compose_app("/tmp");
    press(&mut local, "R");
    assert_eq!(modal_kind(&local), Some("confirm"));
}

#[test]
fn u_leads_to_a_confirmation_with_the_exact_command_and_only_y_runs_it() {
    let mut app = compose_app("/tmp");
    press(&mut app, "u");
    assert_eq!(modal_kind(&app), Some("compose"));
    enter(&mut app); // first entry: up of the service
    let Some(Modal::ComposeConfirm { command, .. }) = &app.modal else { panic!("confirmation expected") };
    let expected = "docker compose -p demo --project-directory /tmp -f /tmp/a.yaml up -d cache";
    assert_eq!(crate::compose::display_command(command), expected);
    press(&mut app, "n"); // anything but `y` cancels
    assert!(app.modal.is_none() && app.take_compose().is_none());
    press(&mut app, "u");
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert!(app.modal.is_none() && app.take_compose().is_none());
    press(&mut app, "ujjjjj"); // down of the project
    enter(&mut app);
    confirm(&mut app);
    let done = app.take_compose().expect("confirmed");
    assert_eq!(done.command.last().map(String::as_str), Some("down"));
    assert!(!done.command.iter().any(|a| a == "-v" || a == "--rmi"));
    assert_eq!(modal_kind(&app), Some("output"));
    assert!(app.take_compose().is_none()); // taken once
}

#[test]
fn recreate_and_down_with_volumes_are_in_the_menu_and_the_second_one_asks_twice() {
    let mut app = compose_app("/tmp");
    press(&mut app, "ujj"); // recreate of the service
    enter(&mut app);
    let Some(Modal::ComposeConfirm { command, .. }) = &app.modal else { panic!("confirmation expected") };
    assert!(crate::compose::display_command(command).ends_with("up -d --force-recreate cache"));
    press(&mut app, "n");
    press(&mut app, "ujjjjjj"); // down with volumes
    enter(&mut app);
    confirm(&mut app);
    // The first yes only arms: nothing runs yet and the confirmation stays.
    assert!(app.take_compose().is_none());
    assert!(matches!(app.modal, Some(Modal::ComposeConfirm { armed: true, .. })));
    enter(&mut app); // the focus stays on «Yes»
    let done = app.take_compose().expect("confirmed twice");
    assert_eq!(done.command.last().map(String::as_str), Some("--volumes"));
}

#[test]
fn edit_the_compose_file_goes_to_the_main_loop_and_is_never_offered_remotely() {
    let mut app = compose_app("/tmp");
    press(&mut app, "ujjjjjjj"); // the last entry
    enter(&mut app);
    let request = app.take_edit().expect("one file: straight to the editor");
    assert_eq!(request.path, "/tmp/a.yaml");
    assert!(app.modal.is_none() && app.take_edit().is_none() && app.take_compose().is_none());
    let mut remote = compose_app("/nonexistent/bitacle-node-test-dir");
    remote.remote_host = Some("ssh://box".into());
    press(&mut remote, "u");
    let Some(Modal::ComposeMenu { actions, .. }) = &remote.modal else { panic!("menu expected") };
    assert!(!actions.contains(&crate::compose::ComposeAction::Edit));
}

#[test]
fn with_several_files_one_is_chosen_first() {
    let mut app = compose_app("/tmp");
    let labels = &mut app.snapshot.containers.iter_mut().find(|c| c.id == "c1").unwrap().labels;
    labels.insert("com.docker.compose.project.config_files".to_owned(), "/tmp/a.yaml,/tmp/b.yaml".to_owned());
    press(&mut app, "ujjjjjjj");
    enter(&mut app);
    assert_eq!(modal_kind(&app), Some("compose"));
    assert!(app.take_edit().is_none());
    press(&mut app, "j");
    enter(&mut app);
    assert_eq!(app.take_edit().map(|r| r.path), Some("/tmp/b.yaml".to_owned()));
    // Escape cancels the choice.
    press(&mut app, "ujjjjjjj");
    enter(&mut app);
    app.on_key(KeyCode::Esc, KeyModifiers::NONE);
    assert!(app.modal.is_none() && app.take_edit().is_none());
}

#[test]
fn after_the_editor_the_result_decides_what_is_asked() {
    let mut app = compose_app("/tmp");
    let request = EditRequest {
        tool: Tool::Plugin,
        context: crate::compose::context_of(&app.snapshot, Kind::Containers, "c1").unwrap(),
        path: "/tmp/a.yaml".into(),
    };
    // Unchanged: nothing is asked.
    app.on_edit_done(&request, EditResult::Unchanged);
    assert!(app.modal.is_none() && app.action_error.is_none());
    app.on_edit_done(&request, EditResult::NoEditor);
    assert!(matches!(app.modal, Some(Modal::ComposeNote(Unavailable::NoEditor))));
    app.modal = None;
    app.on_edit_done(&request, EditResult::NotEditable("denied".into()));
    assert!(app.action_error.as_deref().is_some_and(|e| e.contains("/tmp/a.yaml") && e.contains("denied")));
    // Invalid: the errors are shown, and nothing can be applied.
    app.on_edit_done(&request, EditResult::Invalid(vec!["line 3: bad".into()]));
    let Some(Modal::ComposeOutput(output)) = &app.modal else { panic!("errors expected") };
    assert_eq!(output.lines, ["line 3: bad"]);
    assert!(output.title.ends_with("config -q"));
    app.modal = None;
    assert!(app.take_compose().is_none());
    // Valid: the usual confirmation of `up -d`, and only a `y` runs it.
    app.on_edit_done(&request, EditResult::Valid);
    let Some(Modal::ComposeConfirm { command, .. }) = &app.modal else { panic!("confirmation expected") };
    assert_eq!(command.last().map(String::as_str), Some("-d"));
    assert!(command.iter().any(|a| a == "up") && !command.iter().any(|a| a == "cache"));
    assert!(app.take_compose().is_none());
    confirm(&mut app);
    assert!(app.take_compose().is_some());
}

#[test]
fn shift_r_asks_to_rebuild_the_service() {
    let mut app = compose_app("/tmp");
    press(&mut app, "R");
    let Some(Modal::ComposeConfirm { action, command, .. }) = &app.modal else { panic!("confirmation expected") };
    assert_eq!(*action, crate::compose::ComposeAction::Rebuild);
    assert_eq!(command[command.len() - 3..], ["up", "-d", "--build", "cache"][1..]);
    confirm(&mut app);
    assert!(app.take_compose().is_some());
}

#[test]
fn the_output_fills_while_it_runs_one_command_at_a_time() {
    let mut app = compose_app("/tmp");
    press(&mut app, "R");
    confirm(&mut app);
    app.on_compose(ComposeEvent::Line("building".into()));
    let Some(Modal::ComposeOutput(output)) = &app.modal else { panic!("output expected") };
    assert_eq!(
        (output.lines.as_slice(), &output.status),
        (["building".to_owned()].as_slice(), &ComposeStatus::Running)
    );
    press(&mut app, "q"); // closes the panel; the command goes on
    assert!(app.modal.is_none() && !app.quit);
    press(&mut app, "u");
    assert!(matches!(app.modal, Some(Modal::ComposeNote(Unavailable::Busy))));
    press(&mut app, "q");
    app.on_compose(ComposeEvent::Line("late".into())); // nobody is looking: dropped
    app.on_compose(ComposeEvent::Done(Ok(2)));
    assert!(app.action_error.as_deref().is_some_and(|e| e.contains('2')));
    press(&mut app, "R"); // a new command can start
    assert_eq!(modal_kind(&app), Some("confirm"));
}

#[test]
fn the_mouse_drives_the_compose_menu_confirmation_and_output() {
    let mut app = compose_app("/tmp");
    app.popup = areas();
    press(&mut app, "u");
    click(&mut app, 12, 7); // second entry: rebuild
    assert_eq!(modal_kind(&app), Some("confirm"));
    click(&mut app, 30, 11); // cancel
    assert!(app.modal.is_none() && app.take_compose().is_none());
    press(&mut app, "u");
    click(&mut app, 0, 0); // outside the menu
    assert!(app.modal.is_none());
    press(&mut app, "u");
    click(&mut app, 12, 6);
    click(&mut app, 12, 11); // confirm
    assert!(app.take_compose().is_some());
    assert_eq!(modal_kind(&app), Some("output"));
    click(&mut app, 12, 9); // any click closes the output
    assert!(app.modal.is_none());
}
