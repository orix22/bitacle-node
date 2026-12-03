//! What a session that owns the terminal (a shell, an attach) shares: giving the terminal up and taking it back,
//! its size, the raw stdin reader and the detach sequence. The decisions are pure functions; the rest is I/O.

use std::io::Read;
use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tokio::sync::mpsc;

/// How often the size of the terminal is compared with the last one sent (no signal handler needed).
pub const RESIZE_CHECK: Duration = Duration::from_millis(200);
/// How long the stdin reader waits for a byte before checking whether it must stop.
const STDIN_POLL_MS: i32 = 100;
/// Docker's own detach sequence: Ctrl-P then Ctrl-Q.
const CTRL_P: u8 = 0x10;
const CTRL_Q: u8 = 0x11;

/// Finds the detach sequence in what the user types, also when it comes split in two reads. The sequence itself is
/// never sent to the container; a lone Ctrl-P is held back until the next byte shows what it was.
#[derive(Debug, Default)]
pub struct DetachDetector {
    held_ctrl_p: bool,
}

impl DetachDetector {
    /// The bytes to forward and whether the user asked to detach (what follows the sequence is dropped).
    pub fn feed(&mut self, bytes: &[u8]) -> (Vec<u8>, bool) {
        let mut out = Vec::with_capacity(bytes.len() + 1);
        for &byte in bytes {
            match (self.held_ctrl_p, byte) {
                (true, CTRL_Q) => return (out, true),
                (true, CTRL_P) => out.push(CTRL_P), // the first one was real; the new one waits
                (true, _) => {
                    self.held_ctrl_p = false;
                    out.extend([CTRL_P, byte]);
                }
                (false, CTRL_P) => self.held_ctrl_p = true,
                (false, _) => out.push(byte),
            }
        }
        (out, false)
    }
}

/// The new size when it differs from the last one that was sent.
pub fn size_change(last: (u16, u16), now: (u16, u16)) -> Option<(u16, u16)> {
    (last != now && now.0 > 0 && now.1 > 0).then_some(now)
}

/// Gives the terminal to the shell and takes it back: `suspend`, then `body`, then `resume`, and `resume` runs
/// **always**, also when `body` panics (the panic goes on after the terminal is back). Pure: the real terminal
/// calls are closures of the caller, so the order can be tested.
pub fn with_terminal_suspended<R>(suspend: impl FnOnce(), resume: impl FnOnce(), body: impl FnOnce() -> R) -> R {
    suspend();
    let result = catch_unwind(AssertUnwindSafe(body));
    resume();
    match result {
        Ok(value) => value,
        Err(panic) => resume_unwind(panic),
    }
}

pub fn terminal_size() -> (u16, u16) {
    ratatui::crossterm::terminal::size().unwrap_or((80, 24))
}

/// Reads the raw bytes of stdin on a blocking thread until `stop` is set. It polls with a timeout instead of a
/// plain read so it never stays blocked holding a key that belongs to the TUI afterwards.
pub fn read_stdin(tx: mpsc::UnboundedSender<Vec<u8>>, stop: Arc<AtomicBool>) {
    let mut stdin = std::io::stdin().lock();
    let mut buffer = [0u8; 1024];
    while !stop.load(Ordering::Relaxed) {
        let mut fd = libc::pollfd { fd: 0, events: libc::POLLIN, revents: 0 };
        #[allow(unsafe_code, reason = "FFI call, see SAFETY")]
        // SAFETY: `fd` is a valid pollfd and the count is 1.
        let ready = unsafe { libc::poll(&raw mut fd, 1, STDIN_POLL_MS) };
        if ready <= 0 {
            continue;
        }
        match stdin.read(&mut buffer) {
            Ok(0) | Err(_) => return,
            Ok(n) => {
                if tx.send(buffer[..n].to_vec()).is_err() {
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    #[test]
    fn a_size_is_sent_only_when_it_changes_and_is_sane() {
        assert_eq!(size_change((80, 24), (80, 24)), None);
        assert_eq!(size_change((80, 24), (100, 30)), Some((100, 30)));
        assert_eq!(size_change((80, 24), (0, 0)), None);
    }

    #[test]
    fn the_terminal_is_given_back_in_order() {
        let log = RefCell::new(Vec::new());
        let out = with_terminal_suspended(
            || log.borrow_mut().push("suspend"),
            || log.borrow_mut().push("resume"),
            || {
                log.borrow_mut().push("body");
                7
            },
        );
        assert_eq!((out, log.into_inner()), (7, vec!["suspend", "body", "resume"]));
    }

    #[test]
    fn the_terminal_is_given_back_even_when_the_shell_panics() {
        let log = RefCell::new(Vec::new());
        let result = catch_unwind(AssertUnwindSafe(|| {
            with_terminal_suspended(
                || log.borrow_mut().push("suspend"),
                || log.borrow_mut().push("resume"),
                || -> () { panic!("boom") },
            );
        }));
        assert!(result.is_err());
        assert_eq!(log.into_inner(), vec!["suspend", "resume"]);
    }

    #[test]
    fn ctrl_p_ctrl_q_detaches_and_is_not_forwarded() {
        let mut d = DetachDetector::default();
        assert_eq!(d.feed(b"ab"), (b"ab".to_vec(), false));
        assert_eq!(d.feed(&[b'x', CTRL_P, CTRL_Q, b'y']), (b"x".to_vec(), true));
    }

    #[test]
    fn the_sequence_split_in_two_packets_still_detaches() {
        let mut d = DetachDetector::default();
        assert_eq!(d.feed(&[b'a', CTRL_P]), (b"a".to_vec(), false)); // held back
        assert_eq!(d.feed(&[CTRL_Q]), (Vec::new(), true));
    }

    #[test]
    fn a_lone_ctrl_p_is_forwarded_once_the_next_byte_is_known() {
        let mut d = DetachDetector::default();
        assert_eq!(d.feed(&[CTRL_P]), (Vec::new(), false));
        assert_eq!(d.feed(b"z"), (vec![CTRL_P, b'z'], false));
        // Ctrl-P Ctrl-P Ctrl-Q: the first is real, the second starts the sequence.
        assert_eq!(d.feed(&[CTRL_P, CTRL_P, CTRL_Q]), (vec![CTRL_P], true));
    }
}
