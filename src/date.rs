//! Human-readable date formatting in a fixed time zone.
//!
//! The year is omitted for dates in the current year: `4 Nov` rather than
//! `4 Nov 2025`.

use jiff::{Timestamp, ZonedDateTime, civil::Date, tz::TimeZone};

use crate::time::UnixMillis;

const SHORT: &str = "%-d %b"; // 4 Nov
const MEDIUM: &str = "%-d %b %Y"; // 4 Nov 2025
const ISO: &str = "%Y-%m-%d"; // 2026-11-04
const LONG: &str = "%A, %-d %B %Y"; // Wednesday, 4 November 2026

/// Formats dates for display.
///
/// The current year is captured at construction, so create one per request or
/// render pass instead of keeping it in a long-lived static.
///
/// ```
/// use jiff::tz::TimeZone;
/// use utilkit::{date::DateFormatter, time::UnixMillis};
///
/// let formatter = DateFormatter::with_time_zone(TimeZone::UTC);
/// assert_eq!(formatter.format_iso(UnixMillis::new(0)), "1970-01-01", "epoch");
/// ```
#[derive(Debug, Clone)]
pub struct DateFormatter {
    time_zone: TimeZone,
    current_year: i16,
}

impl Default for DateFormatter {
    fn default() -> Self {
        Self::new()
    }
}

impl DateFormatter {
    /// Creates a formatter for the system time zone.
    ///
    /// On a server this is the server's zone, not the visitor's.
    pub fn new() -> Self {
        Self::with_time_zone(TimeZone::system())
    }

    /// Creates a formatter for a specific zone, such as
    /// `TimeZone::get("Asia/Kolkata")`.
    pub fn with_time_zone(time_zone: TimeZone) -> Self {
        Self::at(time_zone, Timestamp::now())
    }

    /// Creates a formatter that treats `now` as the present, useful in tests.
    pub fn at(time_zone: TimeZone, now: Timestamp) -> Self {
        let current_year = now.to_zoned_datetime(time_zone.clone()).year();
        Self {
            time_zone,
            current_year,
        }
    }

    /// Formats an instant as `4 Nov` or `4 Nov 2025`.
    pub fn format_date(&self, instant: UnixMillis) -> String {
        let local = self.localize(instant.to_timestamp());
        local.strftime(self.day_format(local.year())).to_string()
    }

    /// Formats an instant as `2026-11-04`.
    pub fn format_iso(&self, instant: UnixMillis) -> String {
        self.localize(instant.to_timestamp()).strftime(ISO).to_string()
    }

    /// Formats today as `Wednesday, 4 November 2026`.
    pub fn format_today_long(&self) -> String {
        self.localize(Timestamp::now()).strftime(LONG).to_string()
    }

    /// Reformats a `YYYY-MM-DD` calendar date as `4 Nov` or `4 Nov 2025`.
    ///
    /// Calendar dates have no time zone, so none is applied.
    /// Returns `None` if the input cannot be parsed.
    pub fn format_iso_date(&self, raw: &str) -> Option<String> {
        let date: Date = raw.parse().ok()?;
        Some(date.strftime(self.day_format(date.year())).to_string())
    }

    fn localize(&self, timestamp: Timestamp) -> ZonedDateTime {
        timestamp.to_zoned_datetime(self.time_zone.clone())
    }

    const fn day_format(&self, year: i16) -> &'static str {
        if year == self.current_year { SHORT } else { MEDIUM }
    }
}

#[cfg(test)]
mod tests {
    use jiff::{Timestamp, tz::TimeZone};

    use super::DateFormatter;

    #[test]
    fn year_is_shown_only_when_it_differs() {
        let now: Timestamp = "2026-06-01T00:00:00Z".parse().expect("valid timestamp");
        let formatter = DateFormatter::at(TimeZone::UTC, now);
        let same = formatter.format_iso_date("2026-11-04");
        let other = formatter.format_iso_date("2025-11-04");
        assert_eq!(same.as_deref(), Some("4 Nov"), "current year is hidden");
        assert_eq!(other.as_deref(), Some("4 Nov 2025"), "other years are shown");
        assert_eq!(formatter.format_iso_date("soon"), None, "invalid input");
    }
}
