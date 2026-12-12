//! Timestamps stored as Unix epoch milliseconds (UTC).
//!
//! This representation maps directly to an `INTEGER` database column.
//!
//! ```
//! use utilkit::time::{DAY, UnixMillis};
//!
//! let created = UnixMillis::new(0);
//! assert_eq!(created.saturating_add(DAY).get(), 86_400_000, "one day later");
//! ```

use std::time::Duration;

use jiff::{Timestamp, civil::Date, tz::TimeZone};

/// One hour.
pub const HOUR: Duration = Duration::from_hours(1);
/// One day of exactly 24 hours.
pub const DAY: Duration = Duration::from_hours(24);

/// An instant in milliseconds since the Unix epoch.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct UnixMillis(i64);

impl UnixMillis {
    /// Wraps a raw millisecond count.
    pub const fn new(millis: i64) -> Self {
        Self(millis)
    }

    /// The current instant according to the system clock.
    pub fn now() -> Self {
        Timestamp::now().into()
    }

    /// The raw millisecond count.
    pub const fn get(self) -> i64 {
        self.0
    }

    /// Adds a duration, saturating at the numeric limit.
    #[must_use]
    pub fn saturating_add(self, delta: Duration) -> Self {
        Self(self.0.saturating_add(duration_millis(delta)))
    }

    /// Subtracts a duration, saturating at the numeric limit.
    #[must_use]
    pub fn saturating_sub(self, delta: Duration) -> Self {
        Self(self.0.saturating_sub(duration_millis(delta)))
    }

    /// Converts to a `jiff` timestamp.
    ///
    /// Values outside the range supported by `jiff` are clamped to its limits.
    pub fn to_timestamp(self) -> Timestamp {
        let limit = if self.0 < 0 { Timestamp::MIN } else { Timestamp::MAX };
        Timestamp::from_millisecond(self.0).unwrap_or(limit)
    }
}

impl From<Timestamp> for UnixMillis {
    /// Sub-millisecond precision is discarded.
    fn from(timestamp: Timestamp) -> Self {
        Self(timestamp.as_millisecond())
    }
}

/// Today's calendar date in UTC.
pub fn today_utc() -> Date {
    Timestamp::now().to_zoned_datetime(TimeZone::UTC).date()
}

/// A duration as whole milliseconds, saturating at [`i64::MAX`].
pub fn duration_millis(duration: Duration) -> i64 {
    i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
}

/// The number of milliseconds in `days` days. Negative values are allowed.
pub fn days_millis(days: i64) -> i64 {
    duration_millis(DAY).saturating_mul(days)
}

#[cfg(test)]
mod tests {
    use super::{HOUR, UnixMillis, days_millis};

    #[test]
    fn arithmetic_saturates() {
        let latest = UnixMillis::new(i64::MAX);
        assert_eq!(latest.saturating_add(HOUR), latest, "must not overflow");
        assert_eq!(days_millis(i64::MIN), i64::MIN, "must not overflow");
    }

    #[test]
    fn out_of_range_values_are_clamped() {
        let timestamp = UnixMillis::new(i64::MAX).to_timestamp();
        assert_eq!(timestamp, jiff::Timestamp::MAX, "clamped to the upper limit");
    }
}
