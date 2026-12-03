//! When to reload the lists: which daemon events matter, how bursts are grouped and how reconnecting waits.
//! No Docker client and no clock of its own, so it is all testable.

use std::time::{Duration, Instant};

use bollard::models::{EventMessage, EventMessageTypeEnum};

/// A burst of events (a `docker compose up` makes dozens) is reloaded once, this long after its first event.
pub const DEBOUNCE: Duration = Duration::from_millis(200);
/// Reload anyway this often, in case an event was lost.
pub const SAFETY_REFRESH: Duration = Duration::from_secs(30);
const BACKOFF_START: Duration = Duration::from_secs(1);
const BACKOFF_MAX: Duration = Duration::from_secs(30);

/// Whether an event can change what the lists show. The noise of `docker exec` and attaching does not.
pub fn is_relevant(event: &EventMessage) -> bool {
    use EventMessageTypeEnum::{CONTAINER, IMAGE, NETWORK, SERVICE, VOLUME};
    let kind = matches!(event.typ, Some(CONTAINER | IMAGE | VOLUME | NETWORK | SERVICE));
    let action = event.action.as_deref().unwrap_or_default();
    kind && !["exec_", "attach", "resize"].iter().any(|noise| action.starts_with(noise))
}

/// Groups events: the reload is due `DEBOUNCE` after the first event of a burst. It is counted from the first
/// one, not the last, so a constant flow of events cannot postpone the reload forever.
#[derive(Debug)]
pub struct Debouncer {
    window: Duration,
    first: Option<Instant>,
}

impl Debouncer {
    pub fn new(window: Duration) -> Self {
        Self { window, first: None }
    }

    /// Notes an event; returns whether it matters (and so a reload is pending).
    pub fn observe(&mut self, event: &EventMessage, now: Instant) -> bool {
        let relevant = is_relevant(event);
        if relevant {
            self.first.get_or_insert(now);
        }
        relevant
    }

    /// When the pending reload is due, if there is one.
    pub fn deadline(&self) -> Option<Instant> {
        self.first.map(|first| first + self.window)
    }

    /// Whether the reload is due at `now`; if so, the burst is over.
    pub fn take_due(&mut self, now: Instant) -> bool {
        let due = self.deadline().is_some_and(|d| now >= d);
        if due {
            self.first = None;
        }
        due
    }
}

/// Waits between attempts to reach the daemon: it doubles up to a limit, and starts again once connected.
#[derive(Debug, Default)]
pub struct Backoff {
    failures: u32,
}

impl Backoff {
    pub fn next_delay(&mut self) -> Duration {
        let delay = BACKOFF_START.saturating_mul(1u32 << self.failures.min(8)).min(BACKOFF_MAX);
        self.failures = self.failures.saturating_add(1);
        delay
    }

    pub fn reset(&mut self) {
        self.failures = 0;
    }
}

/// How the link with the daemon events is doing, for the footer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Link {
    Connecting,
    Live,
    /// Waiting this long before trying again.
    Reconnecting(Duration),
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(typ: EventMessageTypeEnum, action: &str) -> EventMessage {
        EventMessage { typ: Some(typ), action: Some(action.into()), ..Default::default() }
    }

    #[test]
    fn only_events_that_change_the_lists_matter() {
        use EventMessageTypeEnum::*;
        for typ in [CONTAINER, IMAGE, VOLUME, NETWORK, SERVICE] {
            assert!(is_relevant(&event(typ, "create")));
        }
        assert!(is_relevant(&event(CONTAINER, "health_status: healthy")));
        assert!(!is_relevant(&event(CONTAINER, "exec_start: sh")));
        assert!(!is_relevant(&event(CONTAINER, "attach")));
        assert!(!is_relevant(&event(DAEMON, "reload")));
        assert!(!is_relevant(&EventMessage::default()));
    }

    #[test]
    fn a_relevant_event_makes_a_reload_due_after_the_window() {
        let t0 = Instant::now();
        let mut debouncer = Debouncer::new(DEBOUNCE);
        assert_eq!(debouncer.deadline(), None);
        assert!(!debouncer.take_due(t0));
        assert!(debouncer.observe(&event(EventMessageTypeEnum::CONTAINER, "start"), t0));
        assert_eq!(debouncer.deadline(), Some(t0 + DEBOUNCE));
        assert!(!debouncer.take_due(t0 + DEBOUNCE / 2));
        assert!(debouncer.take_due(t0 + DEBOUNCE));
        assert_eq!(debouncer.deadline(), None); // one reload per burst
        assert!(!debouncer.take_due(t0 + DEBOUNCE * 2));
    }

    #[test]
    fn a_burst_is_one_reload_and_cannot_postpone_it_forever() {
        let t0 = Instant::now();
        let mut debouncer = Debouncer::new(DEBOUNCE);
        for ms in [0, 50, 100, 150, 190] {
            debouncer.observe(&event(EventMessageTypeEnum::CONTAINER, "die"), t0 + Duration::from_millis(ms));
        }
        assert_eq!(debouncer.deadline(), Some(t0 + DEBOUNCE)); // counted from the first event
        assert!(debouncer.take_due(t0 + DEBOUNCE));
        assert!(!debouncer.take_due(t0 + DEBOUNCE)); // the whole burst was one reload
    }

    #[test]
    fn an_irrelevant_event_never_reloads() {
        let t0 = Instant::now();
        let mut debouncer = Debouncer::new(DEBOUNCE);
        assert!(!debouncer.observe(&event(EventMessageTypeEnum::CONTAINER, "exec_create"), t0));
        assert_eq!(debouncer.deadline(), None);
    }

    #[test]
    fn backoff_doubles_up_to_the_limit_and_resets() {
        let mut backoff = Backoff::default();
        let secs: Vec<u64> = (0..8).map(|_| backoff.next_delay().as_secs()).collect();
        assert_eq!(secs, [1, 2, 4, 8, 16, 30, 30, 30]);
        for _ in 0..1000 {
            assert_eq!(backoff.next_delay(), BACKOFF_MAX); // no overflow after many failures
        }
        backoff.reset();
        assert_eq!(backoff.next_delay(), BACKOFF_START);
    }
}
