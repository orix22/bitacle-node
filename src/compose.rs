//! Docker Compose actions (up, down, rebuild, restart). Bollard knows nothing of Compose, so the `docker compose`
//! (or `docker-compose`) binary is run with its arguments as a list, never through a shell. Building the arguments
//! and deciding what is available are pure functions; only `detect` and `run` start processes.

use std::collections::BTreeMap;
use std::process::Stdio;
use std::sync::Arc;

use tokio::io::{AsyncBufReadExt, AsyncRead, BufReader};
use tokio::process::Command;
use tokio::sync::mpsc;

use crate::model::{Kind, Snapshot};

const LABEL_PROJECT: &str = "com.docker.compose.project";
const LABEL_SERVICE: &str = "com.docker.compose.service";
const LABEL_WORKING_DIR: &str = "com.docker.compose.project.working_dir";
const LABEL_CONFIG_FILES: &str = "com.docker.compose.project.config_files";

/// How Compose is invoked on this machine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    /// The `docker compose` plugin.
    Plugin,
    /// The old standalone `docker-compose`.
    Standalone,
}

impl Tool {
    /// The program and its fixed leading arguments.
    fn prefix(self) -> &'static [&'static str] {
        match self {
            Tool::Plugin => &["docker", "compose"],
            Tool::Standalone => &["docker-compose"],
        }
    }
}

/// The plugin wins when both work.
pub fn pick_tool(plugin_works: bool, standalone_works: bool) -> Option<Tool> {
    if plugin_works {
        Some(Tool::Plugin)
    } else if standalone_works {
        Some(Tool::Standalone)
    } else {
        None
    }
}

/// What the labels of a container say about its Compose project.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Context {
    pub project: String,
    pub working_dir: String,
    pub config_files: Vec<String>,
    pub service: Option<String>,
}

/// The Compose context of a container, or `None` when it was not created by Compose (or the labels lack what
/// is needed to find the project again).
pub fn context_from_labels(labels: &BTreeMap<String, String>) -> Option<Context> {
    let value = |key: &str| labels.get(key).map(|v| v.trim()).filter(|v| !v.is_empty());
    Some(Context {
        project: value(LABEL_PROJECT)?.to_owned(),
        working_dir: value(LABEL_WORKING_DIR)?.to_owned(),
        config_files: value(LABEL_CONFIG_FILES).map_or_default(|files| {
            files.split(',').map(str::trim).filter(|f| !f.is_empty()).map(str::to_owned).collect()
        }),
        service: value(LABEL_SERVICE).map(str::to_owned),
    })
}

/// The Compose context of the selected element: a container, or a Compose service (through one of its containers).
pub fn context_of(snapshot: &Snapshot, kind: Kind, id: &str) -> Option<Context> {
    let container = match kind {
        Kind::Containers => snapshot.containers.iter().find(|c| c.id == id),
        Kind::Services => snapshot.containers.iter().find(|c| c.service.as_deref() == Some(id)),
        _ => None,
    }?;
    context_from_labels(&container.labels)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComposeAction {
    /// `up -d` for the whole project.
    UpProject,
    /// `up -d <service>`.
    UpService,
    /// `up -d --build <service>`.
    Rebuild,
    /// `up -d --force-recreate <service>`: new container from the same image, nothing rebuilt.
    Recreate,
    /// `restart <service>`.
    Restart,
    /// `down` for the whole project: never removes volumes or images.
    Down,
    /// `down --volumes`: also removes the named volumes of the project, so it is confirmed twice.
    DownVolumes,
    /// Open a Compose file in the editor. Not a command: the editor and the validation are run by the main loop.
    Edit,
}

impl ComposeAction {
    pub fn label_key(self) -> &'static str {
        match self {
            ComposeAction::UpProject => "compose-up-project",
            ComposeAction::UpService => "compose-up-service",
            ComposeAction::Rebuild => "compose-rebuild",
            ComposeAction::Recreate => "compose-recreate",
            ComposeAction::Restart => "compose-restart",
            ComposeAction::Down => "compose-down",
            ComposeAction::DownVolumes => "compose-down-volumes",
            ComposeAction::Edit => "compose-edit",
        }
    }

    pub fn confirm_key(self) -> &'static str {
        match self {
            ComposeAction::UpProject => "compose-confirm-up-project",
            ComposeAction::UpService => "compose-confirm-up-service",
            ComposeAction::Rebuild => "compose-confirm-rebuild",
            ComposeAction::Recreate => "compose-confirm-recreate",
            ComposeAction::Restart => "compose-confirm-restart",
            ComposeAction::Down => "compose-confirm-down",
            ComposeAction::DownVolumes => "compose-confirm-down-volumes",
            // Editing is never confirmed (the editor is the confirmation); the entry's own text stands in.
            ComposeAction::Edit => "compose-edit",
        }
    }

    /// Whether the action needs the Compose files, which a remote daemon keeps on the other machine.
    pub fn needs_files(self) -> bool {
        matches!(
            self,
            ComposeAction::UpProject
                | ComposeAction::UpService
                | ComposeAction::Rebuild
                | ComposeAction::Recreate
                | ComposeAction::Edit
        )
    }

    pub fn needs_service(self) -> bool {
        matches!(
            self,
            ComposeAction::UpService | ComposeAction::Rebuild | ComposeAction::Recreate | ComposeAction::Restart
        )
    }

    /// Stopping and removing the project is the one that deserves the red border.
    pub fn destructive(self) -> bool {
        matches!(self, ComposeAction::Down | ComposeAction::DownVolumes)
    }

    /// Data is lost for good: the confirmation needs a second yes, like the reinforced cleaning tools.
    pub fn reinforced(self) -> bool {
        self == ComposeAction::DownVolumes
    }
}

/// The actions offered for a context, in menu order: the ones for the service only when the labels name it. With
/// a remote daemon only the ones that need no files are offered (the files are on the other machine).
pub fn actions_for(context: &Context, remote: bool) -> Vec<ComposeAction> {
    let all = if context.service.is_some() {
        vec![
            ComposeAction::UpService,
            ComposeAction::Rebuild,
            ComposeAction::Recreate,
            ComposeAction::Restart,
            ComposeAction::UpProject,
            ComposeAction::Down,
            ComposeAction::DownVolumes,
        ]
    } else {
        vec![ComposeAction::UpProject, ComposeAction::Down, ComposeAction::DownVolumes]
    };
    let mut all = all;
    // The file of the labels is edited only when the labels name one.
    if !context.config_files.is_empty() {
        all.push(ComposeAction::Edit);
    }
    all.into_iter().filter(|a| !(remote && a.needs_files())).collect()
}

/// The named volumes that `down --volumes` will remove: the ones mounted by the containers of the project. Volumes
/// that only the Compose file declares are not known here (they would be removed too).
pub fn project_volumes(snapshot: &Snapshot, project: &str) -> Vec<String> {
    let mut names: Vec<String> = snapshot
        .containers
        .iter()
        .filter(|c| c.labels.get(LABEL_PROJECT).map(|p| p.trim()) == Some(project))
        .flat_map(|c| c.volumes.iter().cloned())
        .collect();
    names.sort();
    names.dedup();
    names
}

/// The arguments after the Compose program, in a list (no shell ever sees them). Every name stays one argument,
/// spaces or not. An action for a service on a context without one gives an empty list, which is never run.
///
/// With a remote daemon the paths of the labels exist only over there, so only the project name is passed
/// (`-p`): Compose finds the project by its labels on the daemon. The actions that need the files give an empty
/// list.
pub fn compose_command(context: &Context, action: ComposeAction, remote: bool) -> Vec<String> {
    let service = context.service.as_deref();
    if action == ComposeAction::Edit
        || (action.needs_service() && service.is_none())
        || (remote && action.needs_files())
    {
        return Vec::new();
    }
    let mut args: Vec<String> = vec!["-p".to_owned(), context.project.clone()];
    if !remote {
        args.extend(["--project-directory".to_owned(), context.working_dir.clone()]);
        for file in &context.config_files {
            args.extend(["-f".to_owned(), file.clone()]);
        }
    }
    let tail: &[&str] = match action {
        ComposeAction::UpProject | ComposeAction::UpService => &["up", "-d"],
        ComposeAction::Rebuild => &["up", "-d", "--build"],
        ComposeAction::Recreate => &["up", "-d", "--force-recreate"],
        ComposeAction::Restart => &["restart"],
        ComposeAction::Down => &["down"],
        ComposeAction::DownVolumes => &["down", "--volumes"],
        ComposeAction::Edit => return Vec::new(),
    };
    args.extend(tail.iter().map(|a| (*a).to_owned()));
    if action.needs_service() {
        args.extend(service.map(str::to_owned));
    }
    args
}

/// `config -q` for the project of a context (local daemon): it only validates the files, and prints errors if any.
pub fn validate_command(tool: Tool, context: &Context) -> Vec<String> {
    let mut args = compose_command(context, ComposeAction::Down, false);
    args.pop(); // the `down` of the shared head: only the project and the files are wanted
    args.extend(["config".to_owned(), "-q".to_owned()]);
    tool.prefix().iter().map(|a| (*a).to_owned()).chain(args).collect()
}

/// What to run: the program with its arguments, and the environment variables to add to the child process.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Invocation {
    /// Empty when there is nothing to run.
    pub command: Vec<String>,
    pub env: Vec<(String, String)>,
}

/// The whole command to run. For a remote daemon (`remote` is its `DOCKER_HOST`) the child gets `DOCKER_HOST` in
/// its environment, never through a shell, and the standalone `docker-compose` is not used: it cannot find a
/// project without its files.
pub fn full_command(tool: Tool, context: &Context, action: ComposeAction, remote: Option<&str>) -> Invocation {
    let args = compose_command(context, action, remote.is_some());
    if args.is_empty() || (remote.is_some() && tool != Tool::Plugin) {
        return Invocation::default();
    }
    Invocation {
        command: tool.prefix().iter().map(|a| (*a).to_owned()).chain(args).collect(),
        env: remote.map(|host| ("DOCKER_HOST".to_owned(), host.to_owned())).into_iter().collect(),
    }
}

/// The command as the confirmation shows it. Only for reading: an argument with a space or a quote is shown in
/// single quotes, but what is run is the list.
pub fn display_command(command: &[String]) -> String {
    let plain = |a: &str| !a.is_empty() && a.chars().all(|c| c.is_alphanumeric() || "-_./:=@,+".contains(c));
    let shown: Vec<String> =
        command.iter().map(|a| if plain(a) { a.clone() } else { format!("'{}'", a.replace('\'', "'\\''")) }).collect();
    shown.join(" ")
}

/// Why the Compose actions are not offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unavailable {
    /// Neither `docker compose` nor `docker-compose` runs here.
    NoTool,
    /// The selected element was not created by Compose.
    NoProject,
    /// The project directory of the labels is not on this machine.
    NoDirectory,
    /// The action needs the Compose files, and the daemon is remote: they are on the other machine.
    NeedsFiles,
    /// A remote daemon needs the `docker compose` plugin: the standalone program cannot find a project without files.
    RemoteNeedsPlugin,
    /// Neither `$VISUAL` nor `$EDITOR` is defined.
    NoEditor,
    /// A Compose command is still running: one at a time, so their outputs do not mix.
    Busy,
}

/// What can be done for the selected element: the tool and the context, or the reason there is nothing. With a
/// remote daemon the directory is not looked for (it is on the other machine).
pub fn availability(
    tool: Option<Tool>,
    context: Option<Context>,
    remote: bool,
    dir_exists: impl Fn(&str) -> bool,
) -> Result<(Tool, Context), Unavailable> {
    let tool = tool.ok_or(Unavailable::NoTool)?;
    let context = context.ok_or(Unavailable::NoProject)?;
    if remote {
        return if tool == Tool::Plugin { Ok((tool, context)) } else { Err(Unavailable::RemoteNeedsPlugin) };
    }
    if !dir_exists(&context.working_dir) {
        return Err(Unavailable::NoDirectory);
    }
    Ok((tool, context))
}

/// What a running command reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ComposeEvent {
    Line(String),
    /// The exit code, or why the process could not be run (or was killed by a signal).
    Done(Result<i32, String>),
}

/// Makes a line of output safe for the screen: control characters (escape sequences, carriage returns) go.
pub fn clean_line(line: &str) -> String {
    line.chars().filter_map(|c| if c == '\t' { Some(' ') } else { (!c.is_control()).then_some(c) }).collect()
}

async fn works(program: &str, args: &[&str]) -> bool {
    Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .await
        .is_ok_and(|s| s.success())
}

/// Looks for `docker compose` and then `docker-compose`.
pub async fn detect() -> Option<Tool> {
    let plugin = works("docker", &["compose", "version"]).await;
    pick_tool(plugin, !plugin && works("docker-compose", &["version"]).await)
}

fn forward(stream: impl AsyncRead + Unpin + Send + 'static, lines: mpsc::UnboundedSender<String>) {
    tokio::spawn(async move {
        let mut reader = BufReader::new(stream).lines();
        while let Ok(Some(line)) = reader.next_line().await {
            if lines.send(clean_line(&line)).is_err() {
                break;
            }
        }
    });
}

/// The lines of a failed validation: the error output first (that is where Compose writes), then the rest.
pub fn error_lines(stderr: &str, stdout: &str) -> Vec<String> {
    stderr.lines().chain(stdout.lines()).map(clean_line).filter(|l| !l.trim().is_empty()).collect()
}

/// Runs a validation command to its end: `Ok` when it succeeds, otherwise what it printed (or why it did not run).
pub async fn check_config(command: Vec<String>) -> Result<(), Vec<String>> {
    let Some((program, args)) = command.split_first() else { return Err(Vec::new()) };
    let output = Command::new(program)
        .args(args)
        .env("COMPOSE_ANSI", "never")
        .stdin(Stdio::null())
        .output()
        .await
        .map_err(|e| vec![e.to_string()])?;
    if output.status.success() {
        return Ok(());
    }
    let mut lines = error_lines(&String::from_utf8_lossy(&output.stderr), &String::from_utf8_lossy(&output.stdout));
    if lines.is_empty() {
        lines.push(output.status.to_string());
    }
    Err(lines)
}

/// Runs the confirmed command and reports its output line by line, then how it ended.
pub async fn run(command: Vec<String>, env: Vec<(String, String)>, emit: Arc<dyn Fn(ComposeEvent) + Send + Sync>) {
    let Some((program, args)) = command.split_first() else {
        return emit(ComposeEvent::Done(Err(String::new())));
    };
    let spawned = Command::new(program)
        .args(args)
        .envs(env)
        // Plain progress: the output is shown in a panel, not in a terminal.
        .env("COMPOSE_ANSI", "never")
        .env("COMPOSE_PROGRESS", "plain")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(e) => return emit(ComposeEvent::Done(Err(e.to_string()))),
    };
    let (tx, mut rx) = mpsc::unbounded_channel();
    if let Some(out) = child.stdout.take() {
        forward(out, tx.clone());
    }
    if let Some(err) = child.stderr.take() {
        forward(err, tx.clone());
    }
    drop(tx);
    while let Some(line) = rx.recv().await {
        emit(ComposeEvent::Line(line));
    }
    let done = match child.wait().await {
        Ok(status) => status.code().ok_or_else(|| status.to_string()),
        Err(e) => Err(e.to_string()),
    };
    emit(ComposeEvent::Done(done));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn context(service: Option<&str>, files: &[&str]) -> Context {
        Context {
            project: "shop".into(),
            working_dir: "/srv/shop".into(),
            config_files: files.iter().map(|f| (*f).to_owned()).collect(),
            service: service.map(str::to_owned),
        }
    }

    fn strs(args: &[String]) -> Vec<&str> {
        args.iter().map(String::as_str).collect()
    }

    #[test]
    fn every_action_builds_its_arguments() {
        let c = context(Some("web"), &["/srv/shop/compose.yaml"]);
        let head = ["-p", "shop", "--project-directory", "/srv/shop", "-f", "/srv/shop/compose.yaml"];
        let expect = |tail: &'static [&'static str]| head.iter().chain(tail).copied().collect::<Vec<_>>();
        assert_eq!(strs(&compose_command(&c, ComposeAction::UpProject, false)), expect(&["up", "-d"]));
        assert_eq!(strs(&compose_command(&c, ComposeAction::UpService, false)), expect(&["up", "-d", "web"]));
        assert_eq!(strs(&compose_command(&c, ComposeAction::Rebuild, false)), expect(&["up", "-d", "--build", "web"]));
        assert_eq!(strs(&compose_command(&c, ComposeAction::Restart, false)), expect(&["restart", "web"]));
        assert_eq!(strs(&compose_command(&c, ComposeAction::Down, false)), expect(&["down"]));
    }

    #[test]
    fn recreate_forces_the_new_container_without_building() {
        let c = context(Some("web"), &["/srv/shop/compose.yaml"]);
        let args = compose_command(&c, ComposeAction::Recreate, false);
        assert_eq!(strs(&args)[6..], ["up", "-d", "--force-recreate", "web"]);
        assert!(!args.contains(&"--build".to_owned()));
        // It needs the files and a service, like the other `up` of a service.
        assert!(compose_command(&context(None, &[]), ComposeAction::Recreate, false).is_empty());
        assert!(full_command(Tool::Plugin, &c, ComposeAction::Recreate, Some("ssh://box")).command.is_empty());
        assert!(actions_for(&c, true).iter().all(|a| *a != ComposeAction::Recreate));
        assert!(actions_for(&c, false).contains(&ComposeAction::Recreate));
    }

    #[test]
    fn down_volumes_adds_the_flag_and_is_reinforced() {
        let c = context(Some("web"), &["/srv/shop/compose.yaml"]);
        let args = compose_command(&c, ComposeAction::DownVolumes, false);
        assert_eq!(strs(&args)[6..], ["down", "--volumes"]);
        assert!(ComposeAction::DownVolumes.destructive() && ComposeAction::DownVolumes.reinforced());
        assert!(!ComposeAction::Down.reinforced());
        // No files needed, so a remote daemon gets it with only the project name.
        let remote = full_command(Tool::Plugin, &c, ComposeAction::DownVolumes, Some("ssh://box"));
        assert_eq!(strs(&remote.command), ["docker", "compose", "-p", "shop", "down", "--volumes"]);
        assert!(actions_for(&c, true).contains(&ComposeAction::DownVolumes));
        // The validation still builds from the plain `down` head.
        assert_eq!(strs(&validate_command(Tool::Plugin, &c))[8..], ["config", "-q"]);
    }

    #[test]
    fn several_files_each_get_their_own_flag_in_order() {
        let c = context(None, &["/a/compose.yaml", "/a/override.yaml"]);
        let args = compose_command(&c, ComposeAction::Down, false);
        assert_eq!(
            strs(&args),
            [
                "-p",
                "shop",
                "--project-directory",
                "/srv/shop",
                "-f",
                "/a/compose.yaml",
                "-f",
                "/a/override.yaml",
                "down"
            ]
        );
        let none = compose_command(&context(None, &[]), ComposeAction::Down, false);
        assert!(!none.contains(&"-f".to_owned()));
    }

    #[test]
    fn nothing_ever_removes_volumes_or_images() {
        let all = [
            ComposeAction::UpProject,
            ComposeAction::UpService,
            ComposeAction::Rebuild,
            ComposeAction::Restart,
            ComposeAction::Down,
        ];
        let c = context(Some("web"), &["/srv/shop/compose.yaml"]);
        for action in all {
            for arg in compose_command(&c, action, false) {
                assert!(arg != "-v" && arg != "--volumes" && arg != "--rmi", "{action:?} has {arg}");
            }
        }
    }

    #[test]
    fn names_with_spaces_stay_one_argument() {
        let c = Context {
            project: "my shop".into(),
            working_dir: "/srv/my shop".into(),
            config_files: vec!["/srv/my shop/compose file.yaml".into()],
            service: Some("web app".into()),
        };
        let args = compose_command(&c, ComposeAction::Rebuild, false);
        assert_eq!(args.len(), 10);
        assert!(args.contains(&"my shop".to_owned()));
        assert!(args.contains(&"/srv/my shop/compose file.yaml".to_owned()));
        assert_eq!(args.last().map(String::as_str), Some("web app"));
        // A shell metacharacter is just text, and the confirmation shows it quoted.
        let evil = Context { service: Some("x; rm -rf /".into()), ..c };
        let args = compose_command(&evil, ComposeAction::Restart, false);
        assert_eq!(args.last().map(String::as_str), Some("x; rm -rf /"));
        assert!(display_command(&args).ends_with("'x; rm -rf /'"));
    }

    #[test]
    fn a_service_action_without_a_service_builds_nothing() {
        let c = context(None, &[]);
        for action in [ComposeAction::UpService, ComposeAction::Rebuild, ComposeAction::Restart] {
            assert!(compose_command(&c, action, false).is_empty());
            assert!(full_command(Tool::Plugin, &c, action, None).command.is_empty());
            assert!(!actions_for(&c, false).contains(&action));
        }
        assert_eq!(actions_for(&c, false), [ComposeAction::UpProject, ComposeAction::Down, ComposeAction::DownVolumes]);
        assert!(actions_for(&context(Some("web"), &[]), false).contains(&ComposeAction::Rebuild));
    }

    #[test]
    fn the_full_command_starts_with_the_tool() {
        let c = context(Some("web"), &[]);
        let plugin = full_command(Tool::Plugin, &c, ComposeAction::Down, None).command;
        assert_eq!(strs(&plugin)[..3], ["docker", "compose", "-p"]);
        let standalone = full_command(Tool::Standalone, &c, ComposeAction::Down, None).command;
        assert_eq!(strs(&standalone)[..2], ["docker-compose", "-p"]);
        assert_eq!(display_command(&plugin), "docker compose -p shop --project-directory /srv/shop down");
    }

    #[test]
    fn the_tool_is_the_plugin_first() {
        assert_eq!(pick_tool(true, true), Some(Tool::Plugin));
        assert_eq!(pick_tool(false, true), Some(Tool::Standalone));
        assert_eq!(pick_tool(true, false), Some(Tool::Plugin));
        assert_eq!(pick_tool(false, false), None);
    }

    fn labels(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect()
    }

    #[test]
    fn the_context_comes_from_the_labels() {
        let l = labels(&[
            (LABEL_PROJECT, "shop"),
            (LABEL_SERVICE, "web"),
            (LABEL_WORKING_DIR, "/srv/shop"),
            (LABEL_CONFIG_FILES, "/srv/shop/a.yaml, /srv/shop/b.yaml"),
        ]);
        let c = context_from_labels(&l).expect("a Compose container");
        assert_eq!(c.service.as_deref(), Some("web"));
        assert_eq!(c.config_files, ["/srv/shop/a.yaml", "/srv/shop/b.yaml"]);
        // Without the files the directory still finds the project; without project or directory nothing does.
        let l = labels(&[(LABEL_PROJECT, "shop"), (LABEL_WORKING_DIR, "/srv/shop")]);
        let c = context_from_labels(&l).unwrap();
        assert_eq!((c.service, c.config_files.len()), (None, 0));
        assert!(context_from_labels(&labels(&[(LABEL_PROJECT, "shop")])).is_none());
        assert!(context_from_labels(&labels(&[(LABEL_WORKING_DIR, "/srv/shop")])).is_none());
        assert!(context_from_labels(&labels(&[(LABEL_PROJECT, " "), (LABEL_WORKING_DIR, "/x")])).is_none());
        assert!(context_from_labels(&BTreeMap::new()).is_none());
    }

    #[test]
    fn availability_depends_on_the_tool_the_labels_and_the_directory() {
        let c = context(Some("web"), &[]);
        let there = |_: &str| true;
        assert_eq!(availability(Some(Tool::Plugin), Some(c.clone()), false, there), Ok((Tool::Plugin, c.clone())));
        assert_eq!(availability(None, Some(c.clone()), false, there), Err(Unavailable::NoTool));
        assert_eq!(availability(Some(Tool::Plugin), None, false, there), Err(Unavailable::NoProject));
        assert_eq!(availability(Some(Tool::Plugin), Some(c), false, |_| false), Err(Unavailable::NoDirectory));
    }

    #[test]
    fn output_lines_lose_their_control_characters() {
        assert_eq!(clean_line("\u{1b}[31mred\u{1b}[0m done\r"), "[31mred[0m done");
        assert_eq!(clean_line("a\tb"), "a b");
        assert_eq!(clean_line(""), "");
    }

    #[test]
    fn a_remote_daemon_gets_only_the_project_name_and_docker_host_in_the_environment() {
        let c = context(Some("web"), &["/srv/shop/compose.yaml"]);
        let host = Some("ssh://box");
        let down = full_command(Tool::Plugin, &c, ComposeAction::Down, host);
        assert_eq!(strs(&down.command), ["docker", "compose", "-p", "shop", "down"]);
        assert_eq!(down.env, [("DOCKER_HOST".to_owned(), "ssh://box".to_owned())]);
        let restart = full_command(Tool::Plugin, &c, ComposeAction::Restart, host);
        assert_eq!(strs(&restart.command), ["docker", "compose", "-p", "shop", "restart", "web"]);
        for action in [ComposeAction::Down, ComposeAction::Restart] {
            let args = full_command(Tool::Plugin, &c, action, host).command;
            assert!(!args.iter().any(|a| a == "-f" || a == "--project-directory" || a.contains("/srv")), "{args:?}");
        }
        // The host is never part of the arguments (no shell, no argument injection), and local has no env.
        assert!(!display_command(&down.command).contains("ssh://"));
        assert!(full_command(Tool::Plugin, &c, ComposeAction::Down, None).env.is_empty());
    }

    #[test]
    fn a_remote_daemon_cannot_run_what_needs_the_files() {
        let c = context(Some("web"), &["/srv/shop/compose.yaml"]);
        for action in [ComposeAction::UpProject, ComposeAction::UpService, ComposeAction::Rebuild] {
            assert!(action.needs_files());
            assert_eq!(full_command(Tool::Plugin, &c, action, Some("tcp://h:2375")), Invocation::default());
        }
        assert_eq!(actions_for(&c, true), [ComposeAction::Restart, ComposeAction::Down, ComposeAction::DownVolumes]);
        assert!(ComposeAction::Edit.needs_files() && !actions_for(&c, true).contains(&ComposeAction::Edit));
        assert!(full_command(Tool::Plugin, &c, ComposeAction::Edit, None).command.is_empty());
        assert_eq!(actions_for(&context(None, &[]), true), [ComposeAction::Down, ComposeAction::DownVolumes]);
        // The standalone program cannot find a project by its labels.
        assert!(full_command(Tool::Standalone, &c, ComposeAction::Down, Some("ssh://box")).command.is_empty());
    }

    #[test]
    fn remote_availability_skips_the_directory_but_needs_the_plugin() {
        let c = context(Some("web"), &[]);
        let nowhere = |_: &str| false;
        assert_eq!(availability(Some(Tool::Plugin), Some(c.clone()), true, nowhere), Ok((Tool::Plugin, c.clone())));
        assert_eq!(
            availability(Some(Tool::Standalone), Some(c.clone()), true, nowhere),
            Err(Unavailable::RemoteNeedsPlugin)
        );
        assert_eq!(availability(None, Some(c), true, nowhere), Err(Unavailable::NoTool));
    }

    #[test]
    fn edit_is_offered_last_and_only_when_the_labels_name_a_file() {
        let with_files = context(Some("web"), &["/srv/shop/compose.yaml"]);
        assert_eq!(actions_for(&with_files, false).last(), Some(&ComposeAction::Edit));
        assert!(!actions_for(&context(Some("web"), &[]), false).contains(&ComposeAction::Edit));
        assert_eq!(
            actions_for(&context(None, &["/a.yaml"]), false),
            [ComposeAction::UpProject, ComposeAction::Down, ComposeAction::DownVolumes, ComposeAction::Edit]
        );
    }

    #[test]
    fn validation_is_config_quiet_with_the_same_project_and_files() {
        let c = context(Some("web"), &["/srv/shop/a.yaml", "/srv/shop/o v.yaml"]);
        let command = validate_command(Tool::Plugin, &c);
        assert_eq!(
            strs(&command),
            [
                "docker",
                "compose",
                "-p",
                "shop",
                "--project-directory",
                "/srv/shop",
                "-f",
                "/srv/shop/a.yaml",
                "-f",
                "/srv/shop/o v.yaml",
                "config",
                "-q"
            ]
        );
        assert_eq!(strs(&validate_command(Tool::Standalone, &c))[..2], ["docker-compose", "-p"]);
    }

    #[test]
    fn error_lines_keep_the_text_and_drop_the_blanks() {
        assert_eq!(
            error_lines("bad \u{1b}[31mfile\u{1b}[0m\n\nline 2\n", "out\n"),
            ["bad [31mfile[0m", "line 2", "out"]
        );
        assert!(error_lines("", "").is_empty());
    }

    #[tokio::test]
    async fn the_validation_reports_success_or_what_failed() {
        assert_eq!(check_config(vec!["true".into()]).await, Ok(()));
        let failed = check_config(vec!["sh".into(), "-c".into(), "echo broken >&2; exit 1".into()]).await;
        assert_eq!(failed, Err(vec!["broken".to_owned()]));
        let silent = check_config(vec!["false".into()]).await.unwrap_err();
        assert_eq!(silent.len(), 1);
        assert!(check_config(vec!["/nonexistent/bitacle-node-test-bin".into()]).await.is_err());
    }
}
