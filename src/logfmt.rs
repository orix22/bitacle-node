//! How the time stamps of the logs are shown: the time zone and the strftime format. Everything here is pure, so the
//! zones (daylight saving time included) and the formats are tested without Docker or a terminal.
//!
//! Decision: without `logs.timezone` the zone is the one the `TZ` variable names when that is a valid IANA name, else
//! UTC. The system database (`/etc/localtime`) is not read: a static, dependency-free rule is easier to predict.

use anyhow::{Context, Result};
use chrono::format::{Item, StrftimeItems};
use chrono::{NaiveDateTime, TimeZone, Timelike, Utc};
use chrono_tz::Tz;

/// What the logs showed before the option existed: `2026-12-02 10:11:12`.
pub const DEFAULT_FORMAT: &str = "%Y-%m-%d %H:%M:%S";
/// The longest format accepted; a longer one is as invalid as a wrong specifier.
pub const MAX_FORMAT_LEN: usize = 64;

/// An IANA zone name (`Europe/Madrid`, `UTC`).
pub fn parse_timezone(name: &str) -> Result<Tz> {
    name.trim().parse::<Tz>().map_err(|e| anyhow::anyhow!("{e}")).with_context(|| format!("unknown time zone {name:?}"))
}

/// The zone used when none is configured: `TZ` (a leading `:` is allowed) if valid, else UTC.
pub fn default_timezone(tz_env: Option<&str>) -> Tz {
    tz_env.and_then(|name| name.strip_prefix(':').unwrap_or(name).parse::<Tz>().ok()).unwrap_or(Tz::UTC)
}

/// Checks a strftime format: not empty, not longer than `MAX_FORMAT_LEN` and made only of known specifiers.
pub fn validate_format(format: &str) -> Result<()> {
    anyhow::ensure!(!format.is_empty(), "the format is empty");
    anyhow::ensure!(format.chars().count() <= MAX_FORMAT_LEN, "the format is longer than {MAX_FORMAT_LEN} characters");
    anyhow::ensure!(!StrftimeItems::new(format).any(|item| item == Item::Error), "the format is not valid strftime");
    Ok(())
}

/// The zone and the format of the time stamps.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimeFormat {
    pub tz: Tz,
    pub format: String,
}

impl Default for TimeFormat {
    fn default() -> Self {
        Self { tz: Tz::UTC, format: DEFAULT_FORMAT.to_owned() }
    }
}

impl TimeFormat {
    /// The zone and format of the configuration. An invalid format falls back to the default one, and the second
    /// value says why so the caller can warn; an invalid zone name never gets here (the configuration refuses it).
    pub fn resolve(timezone: Option<&str>, format: &str, tz_env: Option<&str>) -> (Self, Option<String>) {
        let tz = timezone.and_then(|name| parse_timezone(name).ok()).unwrap_or_else(|| default_timezone(tz_env));
        match validate_format(format) {
            Ok(()) => (Self { tz, format: format.to_owned() }, None),
            Err(e) => (Self { tz, ..Self::default() }, Some(format!("{e:#}"))),
        }
    }

    /// A Docker time stamp (`2026-12-02T10:11:12.123456789Z`, without the trailing `Z` check: the caller did it) in
    /// this zone and format.
    pub fn render(&self, docker: &str) -> Option<String> {
        let seconds = NaiveDateTime::parse_from_str(docker.get(..19)?, "%Y-%m-%dT%H:%M:%S").ok()?;
        let fraction = docker.get(20..).unwrap_or("").trim_end_matches('Z');
        let digits: String = fraction.chars().take(9).collect();
        let nanos: u32 = format!("{digits:0<9}").parse().unwrap_or(0);
        let utc = Utc.from_utc_datetime(&seconds.with_nanosecond(nanos).unwrap_or(seconds));
        Some(utc.with_timezone(&self.tz).format_with_items(StrftimeItems::new(&self.format)).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fmt(zone: &str, format: &str) -> TimeFormat {
        TimeFormat { tz: parse_timezone(zone).unwrap(), format: format.to_owned() }
    }

    #[test]
    fn the_default_is_utc_and_the_old_shape() {
        assert_eq!(TimeFormat::default().render("2026-12-02T10:11:12.123456789Z").unwrap(), "2026-12-02 10:11:12");
        assert_eq!(TimeFormat::default().render("2026-12-02T10:11:12Z").unwrap(), "2026-12-02 10:11:12");
    }

    #[test]
    fn a_zone_applies_its_daylight_saving_time() {
        let madrid = fmt("Europe/Madrid", "%H:%M %Z");
        assert_eq!(madrid.render("2026-12-02T10:00:00Z").unwrap(), "11:00 CET");
        assert_eq!(madrid.render("2026-07-01T10:00:00Z").unwrap(), "12:00 CEST");
        // The night the clocks change (2026-03-29 01:00 UTC): 00:59:59Z is still winter time.
        assert_eq!(madrid.render("2026-03-29T00:59:59Z").unwrap(), "01:59 CET");
        assert_eq!(madrid.render("2026-03-29T01:00:00Z").unwrap(), "03:00 CEST");
        // The date can change with the zone.
        assert_eq!(fmt("Asia/Tokyo", "%Y-%m-%d %H").render("2026-12-02T20:00:00Z").unwrap(), "2026-12-03 05");
        assert_eq!(fmt("America/New_York", "%H %Z").render("2026-07-01T10:00:00Z").unwrap(), "06 EDT");
    }

    #[test]
    fn formats_can_show_the_fraction() {
        let f = fmt("UTC", "%H:%M:%S%.3f");
        assert_eq!(f.render("2026-12-02T10:11:12.5Z").unwrap(), "10:11:12.500");
        assert_eq!(f.render("2026-12-02T10:11:12.123456789Z").unwrap(), "10:11:12.123");
    }

    #[test]
    fn invalid_formats_are_found() {
        for bad in ["", "%Q", "%", &"x".repeat(MAX_FORMAT_LEN + 1)] {
            assert!(validate_format(bad).is_err(), "{bad:?}");
        }
        for good in [DEFAULT_FORMAT, "%H:%M", "[%d/%m] %T", &"x".repeat(MAX_FORMAT_LEN)] {
            assert!(validate_format(good).is_ok(), "{good:?}");
        }
    }

    #[test]
    fn an_invalid_format_falls_back_to_the_default_with_a_reason() {
        let (time, warning) = TimeFormat::resolve(Some("Europe/Madrid"), "%Q", None);
        assert_eq!(time.format, DEFAULT_FORMAT);
        assert_eq!(time.tz, Tz::Europe__Madrid);
        assert!(warning.is_some());
        let (time, warning) = TimeFormat::resolve(None, "%H", None);
        assert_eq!((time.format.as_str(), warning), ("%H", None));
    }

    #[test]
    fn the_zone_comes_from_the_option_then_tz_then_utc() {
        assert!(parse_timezone("Mars/Base").is_err());
        assert_eq!(default_timezone(None), Tz::UTC);
        assert_eq!(default_timezone(Some("Europe/Madrid")), Tz::Europe__Madrid);
        assert_eq!(default_timezone(Some(":Asia/Tokyo")), Tz::Asia__Tokyo);
        assert_eq!(default_timezone(Some("nonsense")), Tz::UTC);
        assert_eq!(
            TimeFormat::resolve(Some("Asia/Tokyo"), DEFAULT_FORMAT, Some("Europe/Madrid")).0.tz,
            Tz::Asia__Tokyo
        );
        assert_eq!(TimeFormat::resolve(None, DEFAULT_FORMAT, Some("Europe/Madrid")).0.tz, Tz::Europe__Madrid);
    }

    #[test]
    fn a_text_that_is_not_a_time_stamp_renders_nothing() {
        assert_eq!(TimeFormat::default().render("hello"), None);
    }
}
