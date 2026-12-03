//! The STATUS column of the containers as a compact icon: pure functions from a container to a symbol, a color and a
//! short text. Docker's own text («Exited (0) 5 minutes ago», «Up 16 minutes (unhealthy)») is still what the filter
//! looks in and what the "text" style shows; the detail panel keeps the long text.
//!
//! Format: `> 16 min` (symbol, duration) for what runs, `x 5 min` for what exited cleanly and `x 137 | 5 min` when the
//! exit code is not 0. Symbols are plain ASCII and differ by shape and not only by color, so they read the same on any
//! terminal and without colors.

use ratatui::style::Color;

use crate::i18n::t;
use crate::model::Container;

/// How the STATUS column is drawn (`[ui] status`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StatusStyle {
    #[default]
    Icon,
    Text,
}

impl StatusStyle {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "icon" => Some(Self::Icon),
            "text" => Some(Self::Text),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Icon => "icon",
            Self::Text => "text",
        }
    }
}

/// The logical states, in the order the column sorts them: what runs first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    Running,
    Paused,
    Restarting,
    Created,
    Exited,
    Dead,
}

/// Health reported by Docker inside the status text, when the container has a health check.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Health {
    Healthy,
    Unhealthy,
    Starting,
}

pub fn state_of(c: &Container) -> State {
    match c.state.as_str() {
        "running" => State::Running,
        "paused" => State::Paused,
        "restarting" => State::Restarting,
        "created" => State::Created,
        "exited" => State::Exited,
        "dead" => State::Dead,
        // No state (older data): fall back to the flags.
        _ if c.paused => State::Paused,
        _ if c.running => State::Running,
        _ if c.exited => State::Exited,
        _ => State::Dead,
    }
}

/// Position of the container in the STATUS sort: the logical state, not the text.
pub fn sort_rank(c: &Container) -> u64 {
    state_of(c) as u64
}

pub fn health_of(status: &str) -> Option<Health> {
    if status.contains("(unhealthy)") {
        Some(Health::Unhealthy)
    } else if status.contains("(healthy)") {
        Some(Health::Healthy)
    } else if status.contains("(health: starting)") {
        Some(Health::Starting)
    } else {
        None
    }
}

/// The code in «Exited (137) 5 minutes ago».
pub fn exit_code(status: &str) -> Option<i64> {
    let rest = status.strip_prefix("Exited (")?;
    rest.split_once(')')?.0.parse().ok()
}

/// The duration in Docker's text as a short one («Up 16 minutes» → `16 min`, «Up About an hour» → `1 h`).
pub fn short_duration(status: &str) -> Option<String> {
    let words: Vec<&str> = status.split_whitespace().collect();
    // «Up <duration> ...», «Exited (n) <duration> ago», «Paused», «Created»: the duration sits after these.
    let start = match words.first().copied() {
        Some("Up") => 1,
        Some("Exited") => 2,
        _ => return None,
    };
    let words = words.get(start..)?;
    if words.len() >= 3 && words[..3] == ["Less", "than", "a"] {
        return Some(t("status-under-second"));
    }
    let words = if words.first() == Some(&"About") { &words[1..] } else { words };
    let (n, unit) = match words {
        [article, unit, ..] if matches!(*article, "a" | "an") => (1, *unit),
        [n, unit, ..] => (n.parse::<u64>().ok()?, *unit),
        _ => return None,
    };
    let unit_key = match unit.trim_end_matches('s') {
        "second" => "status-unit-second",
        "minute" => "status-unit-minute",
        "hour" => "status-unit-hour",
        "day" => "status-unit-day",
        "week" => "status-unit-week",
        "month" => "status-unit-month",
        "year" => "status-unit-year",
        _ => return None,
    };
    Some(format!("{n} {}", t(unit_key)))
}

/// The symbol (plain ASCII, so it is the same on any terminal and without colors), its color and the short text.
pub fn state_symbol(c: &Container) -> (&'static str, Color, String) {
    let state = state_of(c);
    let health = (state == State::Running).then(|| health_of(&c.status)).flatten();
    let code = exit_code(&c.status);
    let theme = crate::theme::get();
    let (symbol, color) = match (state, health) {
        (State::Running, Some(Health::Unhealthy)) => ("!", theme.unhealthy),
        (State::Running, Some(Health::Starting)) => ("?", theme.starting),
        (State::Running, Some(Health::Healthy)) => (">", theme.healthy),
        (State::Running, _) => (">", theme.running),
        (State::Paused, _) => ("=", theme.paused),
        (State::Restarting, _) => ("~", theme.restarting),
        (State::Created, _) => ("o", theme.created),
        (State::Exited, _) if code.is_some_and(|code| code != 0) => ("x", theme.exited_error),
        (State::Exited, _) => ("x", theme.exited),
        (State::Dead, _) => ("X", theme.dead),
    };
    let duration = short_duration(&c.status);
    let text = match (code.filter(|code| *code != 0), duration) {
        (Some(code), Some(d)) => format!("{code} | {d}"),
        (Some(code), None) => code.to_string(),
        (None, d) => d.unwrap_or_default(),
    };
    (symbol, color, text)
}

/// The cell as text: symbol and short text.
pub fn cell_text(c: &Container) -> (String, Color) {
    let (symbol, color, text) = state_symbol(c);
    (if text.is_empty() { symbol.to_owned() } else { format!("{symbol} {text}") }, color)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(state: &str, status: &str) -> Container {
        Container { state: state.into(), status: status.into(), running: state == "running", ..Default::default() }
    }

    #[test]
    fn every_state_has_its_symbol_and_color() {
        let cases = [
            ("running", "Up 16 minutes", ">", Color::Green, "16 min"),
            ("exited", "Exited (0) 5 minutes ago", "x", Color::DarkGray, "5 min"),
            ("paused", "Up 2 hours (Paused)", "=", Color::Yellow, "2 h"),
            ("restarting", "Restarting (1) 3 seconds ago", "~", Color::Yellow, ""),
            ("created", "Created", "o", Color::Gray, ""),
            ("dead", "Dead", "X", Color::Red, ""),
        ];
        for (state, status, symbol, color, text) in cases {
            assert_eq!(state_symbol(&c(state, status)), (symbol, color, text.to_owned()), "{state}");
        }
    }

    #[test]
    fn health_changes_a_running_container_only() {
        let (s, color, text) = state_symbol(&c("running", "Up 3 days (unhealthy)"));
        assert_eq!((s, color, text.as_str()), ("!", Color::Red, "3 d"));
        assert_eq!(state_symbol(&c("running", "Up 3 days (healthy)")).0, ">");
        let (s, color, _) = state_symbol(&c("running", "Up 1 second (health: starting)"));
        assert_eq!((s, color), ("?", Color::Yellow));
        assert_eq!(health_of("Up 1 hour"), None);
        // A stopped container is not "unhealthy" any more.
        assert_eq!(state_symbol(&c("exited", "Exited (1) 1 hour ago (unhealthy)")).0, "x");
    }

    #[test]
    fn the_exit_code_shows_only_when_it_is_not_zero() {
        let (_, color, text) = state_symbol(&c("exited", "Exited (137) 5 minutes ago"));
        assert_eq!((color, text.as_str()), (Color::Red, "137 | 5 min"));
        assert_eq!(state_symbol(&c("exited", "Exited (0) 5 minutes ago")).2, "5 min");
        assert_eq!(exit_code("Exited (255) 2 days ago"), Some(255));
        assert_eq!(exit_code("Up 1 hour"), None);
        assert_eq!(cell_text(&c("exited", "Exited (137) 5 minutes ago")).0, "x 137 | 5 min");
    }

    #[test]
    fn durations_are_short() {
        let d = |s| short_duration(s);
        assert_eq!(d("Up 16 minutes").as_deref(), Some("16 min"));
        assert_eq!(d("Up About an hour").as_deref(), Some("1 h"));
        assert_eq!(d("Up About a minute").as_deref(), Some("1 min"));
        assert_eq!(d("Up 1 second").as_deref(), Some("1 s"));
        assert_eq!(d("Up 2 days").as_deref(), Some("2 d"));
        assert_eq!(d("Up 3 weeks").as_deref(), Some("3 w"));
        assert_eq!(d("Up 5 months").as_deref(), Some("5 mo"));
        assert_eq!(d("Up 2 years").as_deref(), Some("2 y"));
        assert_eq!(d("Up Less than a second").as_deref(), Some("<1 s"));
        assert_eq!(d("Exited (0) About an hour ago").as_deref(), Some("1 h"));
        assert_eq!(d("Created"), None);
        assert_eq!(d(""), None);
    }

    #[test]
    fn ascii_symbols_differ_by_shape() {
        let all = [
            c("running", "Up 1 hour"),
            c("exited", "Exited (0) 1 hour ago"),
            c("paused", "Up 1 hour (Paused)"),
            c("restarting", "Restarting (1) 1 second ago"),
            c("created", "Created"),
            c("dead", "Dead"),
            c("running", "Up 1 hour (unhealthy)"),
            c("running", "Up 1 hour (health: starting)"),
        ];
        let plain: Vec<&str> = all.iter().map(|x| state_symbol(x).0).collect();
        assert_eq!(plain, [">", "x", "=", "~", "o", "X", "!", "?"]);
        assert!(plain.iter().all(|s| s.is_ascii()));
        let mut unique = plain.clone();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), plain.len());
        assert_eq!(cell_text(&all[0]).0, "> 1 h");
    }

    #[test]
    fn sort_rank_puts_what_runs_first() {
        let ranks: Vec<u64> =
            ["running", "paused", "restarting", "created", "exited", "dead"].map(|s| sort_rank(&c(s, ""))).to_vec();
        assert!(ranks.windows(2).all(|w| w[0] < w[1]), "{ranks:?}");
        // Without a state the flags decide.
        let legacy = Container { running: true, ..Default::default() };
        assert_eq!(sort_rank(&legacy), 0);
    }

    #[test]
    fn the_style_names_round_trip() {
        for style in [StatusStyle::Icon, StatusStyle::Text] {
            assert_eq!(StatusStyle::parse(style.name()), Some(style));
        }
        assert_eq!(StatusStyle::parse("fancy"), None);
        assert_eq!(StatusStyle::default(), StatusStyle::Icon);
    }
}
