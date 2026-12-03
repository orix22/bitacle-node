//! The real terminal: reading its events on a thread, the mouse capture, and handing it over to something else (a
//! shell, an attach, an editor, a custom command) and taking it back, always.

use std::io;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use anyhow::Result;
use bollard::Docker;
use ratatui::DefaultTerminal;
use ratatui::crossterm::event::{self, DisableMouseCapture, EnableMouseCapture};
use ratatui::crossterm::execute;
use tokio::sync::mpsc::UnboundedSender;

use crate::actions::{Action, EditRequest};
use crate::app::TerminalCommand;
use crate::editor::{self, EditResult};
use crate::tasks::Msg;
use crate::{attach, compose, shell, terminal};

/// How often the input thread checks whether the app has quit.
const TICK: Duration = Duration::from_millis(200);

/// Whether the mouse is captured (the `mouse` option); when off, the terminal keeps its own mouse behavior.
static MOUSE: AtomicBool = AtomicBool::new(true);
/// Set while a shell owns the terminal: the input thread must not read a single key meanwhile.
static INPUT_PAUSED: AtomicBool = AtomicBool::new(false);
/// Held by the input thread during each read; taking it means the thread is not reading.
static INPUT_READING: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Captures the mouse if the option says so.
pub fn enable_mouse() -> io::Result<()> {
    if MOUSE.load(Ordering::SeqCst) { execute!(io::stdout(), EnableMouseCapture) } else { Ok(()) }
}

/// Releases the mouse, whatever the option says: on the way out, and before a panic message.
pub fn release_mouse() {
    let _ = execute!(io::stdout(), DisableMouseCapture);
}

/// Turns the capture on or off now and remembers it, so a shell or an attach puts it back the same way.
pub fn set_mouse(command: TerminalCommand) {
    let on = command == TerminalCommand::EnableMouse;
    MOUSE.store(on, Ordering::SeqCst);
    if on {
        let _ = execute!(io::stdout(), EnableMouseCapture);
    } else {
        release_mouse();
    }
}

/// Whether the mouse is captured at start-up, before the terminal is set up.
pub fn init_mouse(on: bool) {
    MOUSE.store(on, Ordering::SeqCst);
}

/// Reads terminal events on its own thread, since crossterm's reads block.
pub fn spawn_input(tx: UnboundedSender<Msg>) {
    std::thread::spawn(move || {
        while !tx.is_closed() {
            if INPUT_PAUSED.load(Ordering::SeqCst) {
                std::thread::sleep(Duration::from_millis(20));
                continue;
            }
            let _reading = INPUT_READING.lock();
            let event = match event::poll(TICK) {
                Ok(false) => continue,
                Ok(true) => event::read(),
                Err(e) => Err(e),
            };
            let failed = event.is_err();
            if tx.send(Msg::Input(event)).is_err() || failed {
                break;
            }
        }
    });
}

/// Leaves the TUI, runs `body` and comes back, always. `raw` puts the terminal in raw mode meanwhile.
pub fn suspended<R>(terminal: &mut DefaultTerminal, raw: bool, body: impl FnOnce() -> R) -> R {
    terminal::with_terminal_suspended(
        || {
            INPUT_PAUSED.store(true, Ordering::SeqCst);
            // Wait for the input thread to leave its current read (at most one `TICK`).
            drop(INPUT_READING.lock());
            release_mouse();
            ratatui::restore();
            if raw {
                let _ = ratatui::crossterm::terminal::enable_raw_mode();
            }
        },
        || {
            if raw {
                let _ = ratatui::crossterm::terminal::disable_raw_mode();
            }
            if let Ok(new) = ratatui::try_init() {
                *terminal = new;
            }
            let _ = enable_mouse();
            INPUT_PAUSED.store(false, Ordering::SeqCst);
        },
        body,
    )
}

/// Leaves the TUI (alternate screen, mouse capture) for a raw terminal, runs the session (a shell or an attach)
/// and comes back, always.
pub fn open_session(terminal: &mut DefaultTerminal, docker: &Docker, id: &str, action: Action) -> Result<()> {
    suspended(terminal, true, || {
        tokio::task::block_in_place(|| {
            tokio::runtime::Handle::current().block_on(async {
                match action {
                    Action::Attach => attach::run(docker, id).await,
                    _ => shell::run(docker, id).await,
                }
            })
        })
    })
}

/// Runs a confirmed custom command that needs a terminal, with the TUI left meanwhile, and returns its exit code.
/// The terminal stays in its normal (cooked) mode: the command is a normal program, not a session of ours.
pub fn run_in_terminal(terminal: &mut DefaultTerminal, command: &[String]) -> Result<i32, String> {
    let Some((program, args)) = command.split_first() else { return Err(String::new()) };
    suspended(terminal, false, || {
        let status = std::process::Command::new(program).args(args).status().map_err(|e| e.to_string())?;
        status.code().ok_or_else(|| status.to_string())
    })
}

/// The editor command for a file, from `$VISUAL` or `$EDITOR`.
pub fn editor_for(file: &str) -> Option<Vec<String>> {
    let (visual, editor_env) = (std::env::var("VISUAL").ok(), std::env::var("EDITOR").ok());
    editor::editor_command(visual.as_deref(), editor_env.as_deref(), file)
}

/// Opens a Compose file in `$VISUAL`/`$EDITOR` and, when it changed, validates it with `compose config -q`. Nothing
/// is written by bitacle-node: only the editor modifies the file.
pub async fn edit_compose(terminal: &mut DefaultTerminal, request: &EditRequest) -> EditResult {
    let path = std::path::Path::new(&request.path);
    let Some(command) = editor_for(&request.path) else { return EditResult::NoEditor };
    if let Err(why) = editor::check_editable(path) {
        return EditResult::NotEditable(why);
    }
    let before = editor::fingerprint(path);
    if let Err(why) = run_in_terminal(terminal, &command) {
        return EditResult::Failed(why);
    }
    if !editor::changed(before, editor::fingerprint(path)) {
        return EditResult::Unchanged;
    }
    match compose::check_config(compose::validate_command(request.tool, &request.context)).await {
        Ok(()) => EditResult::Valid,
        Err(lines) => EditResult::Invalid(lines),
    }
}
