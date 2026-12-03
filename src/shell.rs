//! An interactive shell inside a container (`docker exec -it`). The decisions (which shell, when to fall back,
//! when it ended) are pure functions; the terminal handling shared with attach is in `terminal.rs`.

use std::io::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use bollard::Docker;
use bollard::container::LogOutput;
use bollard::exec::{StartExecOptions, StartExecResults};
use bollard::models::ExecConfig;
use bollard::query_parameters::ResizeExecOptionsBuilder;
use futures_util::StreamExt;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;

use crate::i18n::t;
use crate::terminal::{RESIZE_CHECK, read_stdin, size_change, terminal_size};

/// Shells to try, in order: bash when the image has it, the POSIX one otherwise.
pub const SHELLS: [&str; 2] = ["/bin/bash", "/bin/sh"];

/// What the runtime answers when the program is not found (126: not executable, 127: not found).
/// A shell that ends sooner than this with «not found» never started.
const QUICK_END: Duration = Duration::from_secs(1);
const NOT_FOUND_CODES: [i64; 2] = [126, 127];

/// Whether the next shell of `SHELLS` must be tried: the exec could not even start, or it ended at once with
/// «not found». The runtime's own error message comes through the tty like any output, so the time is what tells
/// it from a shell the user left with `exit 127`.
pub fn fallback_needed(start_failed: bool, exit_code: Option<i64>, lasted: Duration) -> bool {
    start_failed || (lasted < QUICK_END && exit_code.is_some_and(|c| NOT_FOUND_CODES.contains(&c)))
}

/// How an attempt ended.
struct Attempt {
    exit_code: Option<i64>,
    lasted: Duration,
    start_failed: bool,
}

async fn attempt(docker: &Docker, id: &str, shell: &str, stdin: &mut mpsc::UnboundedReceiver<Vec<u8>>) -> Attempt {
    let failed = Attempt { exit_code: None, lasted: Duration::ZERO, start_failed: true };
    let (columns, rows) = terminal_size();
    let config = ExecConfig {
        attach_stdin: Some(true),
        attach_stdout: Some(true),
        attach_stderr: Some(true),
        tty: Some(true),
        cmd: Some(vec![shell.to_owned()]),
        console_size: Some(vec![rows.into(), columns.into()]),
        ..Default::default()
    };
    let Ok(created) = docker.create_exec(id, config).await else { return failed };
    let options = StartExecOptions { detach: false, tty: true, output_capacity: None };
    let Ok(StartExecResults::Attached { mut output, mut input }) = docker.start_exec(&created.id, Some(options)).await
    else {
        return failed;
    };
    let mut last_size = (columns, rows);
    let began = Instant::now();
    let mut resize = tokio::time::interval(RESIZE_CHECK);
    let mut stdout = std::io::stdout();
    loop {
        tokio::select! {
            item = output.next() => match item {
                Some(Ok(LogOutput::StdOut { message } | LogOutput::StdErr { message } | LogOutput::Console { message })) => {
                    let _ = stdout.write_all(&message);
                    let _ = stdout.flush();
                }
                Some(Ok(LogOutput::StdIn { .. })) => {}
                _ => break,
            },
            bytes = stdin.recv() => match bytes {
                Some(bytes) => {
                    if input.write_all(&bytes).await.is_err() || input.flush().await.is_err() {
                        break;
                    }
                }
                None => break,
            },
            _ = resize.tick() => {
                let now = terminal_size();
                if let Some((columns, rows)) = size_change(last_size, now) {
                    last_size = now;
                    let options = ResizeExecOptionsBuilder::new().w(columns.into()).h(rows.into()).build();
                    let _ = docker.resize_exec(&created.id, options).await;
                }
            }
        }
    }
    let exit_code = docker.inspect_exec(&created.id).await.ok().and_then(|e| e.exit_code);
    Attempt { exit_code, lasted: began.elapsed(), start_failed: false }
}

/// Runs the shell until the user leaves it. The terminal must already be in raw mode and out of the TUI.
pub async fn run(docker: &Docker, id: &str) -> Result<()> {
    let (tx, mut rx) = mpsc::unbounded_channel();
    let stop = Arc::new(AtomicBool::new(false));
    let reader = tokio::task::spawn_blocking({
        let stop = stop.clone();
        move || read_stdin(tx, stop)
    });
    let mut last = Attempt { exit_code: None, lasted: Duration::ZERO, start_failed: true };
    for shell in SHELLS {
        last = attempt(docker, id, shell, &mut rx).await;
        if !fallback_needed(last.start_failed, last.exit_code, last.lasted) {
            break;
        }
    }
    stop.store(true, Ordering::Relaxed);
    let _ = reader.await;
    // Still «not found» after the last shell: there is nothing to talk to.
    if fallback_needed(last.start_failed, last.exit_code, last.lasted) {
        return Err(anyhow::anyhow!(t("error-shell"))).context(t("action-shell"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bash_is_tried_first_and_sh_is_the_fallback() {
        assert_eq!(SHELLS, ["/bin/bash", "/bin/sh"]);
        // With bash: it starts and the user leaves it normally, whatever the code.
        let (quick, long) = (Duration::from_millis(100), Duration::from_secs(30));
        assert!(!fallback_needed(false, Some(0), long));
        assert!(!fallback_needed(false, Some(127), long)); // `exit 127` after a session is the user's business
        assert!(!fallback_needed(false, Some(0), quick));
        // Without bash: the exec does not start, or ends at once with «not found».
        assert!(fallback_needed(true, None, Duration::ZERO));
        assert!(fallback_needed(false, Some(127), quick));
        assert!(fallback_needed(false, Some(126), quick));
        assert!(!fallback_needed(false, None, quick));
    }
}
