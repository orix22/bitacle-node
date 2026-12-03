//! Attaching to the main process of a container (`docker attach`). The I/O is the same as in a shell; what changes
//! is that Ctrl-P Ctrl-Q lets go without stopping the process (see `terminal::DetachDetector`).

use std::io::Write;
use std::time::Duration;

use anyhow::{Context, Result};
use bollard::Docker;
use bollard::container::LogOutput;
use bollard::query_parameters::{
    AttachContainerOptionsBuilder, InspectContainerOptions, ResizeContainerTTYOptionsBuilder,
};
use futures_util::StreamExt;
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;

use crate::i18n::{t, t_args};
use crate::terminal::{DetachDetector, RESIZE_CHECK, read_stdin, size_change, terminal_size};

/// Connects to the container until the user detaches or the process ends. The terminal must already be raw.
pub async fn run(docker: &Docker, id: &str) -> Result<()> {
    let (tx, mut rx) = mpsc::unbounded_channel();
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let reader = tokio::task::spawn_blocking({
        let stop = stop.clone();
        move || read_stdin(tx, stop)
    });
    let result = session(docker, id, &mut rx).await;
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    let _ = reader.await;
    result.context(t("action-attach"))
}

async fn session(docker: &Docker, id: &str, stdin: &mut mpsc::UnboundedReceiver<Vec<u8>>) -> Result<()> {
    // Without `logs` only what the process writes from now on is shown, not its whole history.
    // A failed inspect only costs the header: the attach itself goes on.
    let (name, tty) = match docker.inspect_container(id, None::<InspectContainerOptions>).await {
        Ok(c) => (
            c.name.map_or_else(|| id.to_owned(), |n| n.trim_start_matches('/').to_owned()),
            c.config.and_then(|c| c.tty).unwrap_or(false),
        ),
        Err(_) => (id.to_owned(), true),
    };
    let mut stdout = std::io::stdout();
    // The terminal is raw: lines end with \r\n.
    for line in header_lines(&name, tty) {
        let _ = write!(stdout, "{line}\r\n");
    }
    let _ = stdout.flush();
    let started = tokio::time::Instant::now();
    let mut received = false;
    let mut notice_shown = false;
    let mut silence = tokio::time::interval(Duration::from_millis(250));
    let options = AttachContainerOptionsBuilder::new().stdin(true).stdout(true).stderr(true).stream(true).logs(false);
    let mut attached = docker.attach_container(id, Some(options.build())).await.with_context(|| t("error-attach"))?;
    let mut last_size = terminal_size();
    let mut resize = tokio::time::interval(RESIZE_CHECK);
    let mut detach = DetachDetector::default();
    loop {
        tokio::select! {
            item = attached.output.next() => match item {
                // Without a TTY the output is multiplexed (StdOut/StdErr); with one it is raw (Console).
                Some(Ok(LogOutput::StdOut { message } | LogOutput::StdErr { message } | LogOutput::Console { message })) => {
                    received = true;
                    let _ = stdout.write_all(&message);
                    let _ = stdout.flush();
                }
                Some(Ok(LogOutput::StdIn { .. })) => {}
                _ => break,
            },
            bytes = stdin.recv() => {
                let Some(bytes) = bytes else { break };
                let (forward, detached) = detach.feed(&bytes);
                if !forward.is_empty()
                    && (attached.input.write_all(&forward).await.is_err() || attached.input.flush().await.is_err())
                {
                    break;
                }
                if detached {
                    break;
                }
            },
            _ = silence.tick(), if !notice_shown => {
                if show_silence_notice(started.elapsed(), received) {
                    notice_shown = true;
                    let _ = write!(stdout, "{}\r\n", t("attach-silence"));
                    let _ = stdout.flush();
                }
            }
            _ = resize.tick() => {
                let now = terminal_size();
                if let Some((columns, rows)) = size_change(last_size, now) {
                    last_size = now;
                    let options = ResizeContainerTTYOptionsBuilder::new().w(columns.into()).h(rows.into()).build();
                    let _ = docker.resize_container_tty(id, options).await;
                }
            }
        }
    }
    // Dropping the connection is all «detach» is: the process goes on.
    Ok(())
}

/// How long the main process may stay silent before the user is told that this is normal.
const SILENCE_AFTER: Duration = Duration::from_secs(2);

/// Whether to explain the blank screen: nothing has arrived after `SILENCE_AFTER`.
pub fn show_silence_notice(elapsed: Duration, received_output: bool) -> bool {
    !received_output && elapsed >= SILENCE_AFTER
}

/// The lines shown on entering: who we are attached to and how to leave, plus a warning when there is no TTY.
fn header_lines(name: &str, tty: bool) -> Vec<String> {
    let mut lines = vec![t_args("attach-header", &[("name", name.into())])];
    lines.extend((!tty).then(|| t("attach-no-tty")));
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_silence_notice_needs_two_quiet_seconds() {
        assert!(!show_silence_notice(Duration::from_millis(1999), false));
        assert!(show_silence_notice(Duration::from_secs(2), false));
        assert!(!show_silence_notice(Duration::from_secs(10), true));
    }

    #[test]
    fn the_header_names_the_container_and_warns_without_tty() {
        let with_tty = header_lines("web", true);
        assert_eq!(with_tty.len(), 1);
        assert!(with_tty[0].contains("web") && with_tty[0].contains("Ctrl-P Ctrl-Q"));
        assert_eq!(header_lines("web", false).len(), 2);
    }
}
