//! Byte sizes using binary (1024-based) multiples.
//!
//! Symbols follow the common `KB`, `MB` convention rather than `KiB`, `MiB`.
//!
//! ```
//! use utilkit::size::ByteSize;
//!
//! assert_eq!(ByteSize::from_kb(1536).to_string(), "1.5 MB", "best-fit unit");
//! ```

use std::{fmt, str::FromStr};

/// A unit of digital storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum SizeUnit {
    /// 1 byte.
    Byte,
    /// 1024 bytes.
    Kilobyte,
    /// 1024² bytes.
    Megabyte,
    /// 1024³ bytes.
    Gigabyte,
    /// 1024⁴ bytes.
    Terabyte,
    /// 1024⁵ bytes.
    Petabyte,
}

/// The string is not a known unit symbol.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("unknown size unit: {0:?}")]
pub struct ParseSizeUnitError(String);

impl SizeUnit {
    /// Every unit, from smallest to largest.
    pub const ALL: [Self; 6] = [
        Self::Byte,
        Self::Kilobyte,
        Self::Megabyte,
        Self::Gigabyte,
        Self::Terabyte,
        Self::Petabyte,
    ];

    /// The number of bytes in one of this unit.
    pub const fn bytes(self) -> u64 {
        match self {
            Self::Byte => 1,
            Self::Kilobyte => 1 << 10,
            Self::Megabyte => 1 << 20,
            Self::Gigabyte => 1 << 30,
            Self::Terabyte => 1 << 40,
            Self::Petabyte => 1 << 50,
        }
    }

    /// The short symbol, such as `MB`.
    pub const fn symbol(self) -> &'static str {
        match self {
            Self::Byte => "B",
            Self::Kilobyte => "KB",
            Self::Megabyte => "MB",
            Self::Gigabyte => "GB",
            Self::Terabyte => "TB",
            Self::Petabyte => "PB",
        }
    }

    /// The largest unit in which `bytes` is at least 1.
    pub fn best_fit(bytes: u64) -> Self {
        Self::ALL
            .into_iter()
            .rev()
            .find(|unit| bytes >= unit.bytes())
            .unwrap_or(Self::Byte)
    }

    /// The next larger unit, if any.
    pub fn larger(self) -> Option<Self> {
        Self::ALL.into_iter().find(|unit| *unit > self)
    }
}

impl fmt::Display for SizeUnit {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.symbol())
    }
}

impl FromStr for SizeUnit {
    type Err = ParseSizeUnitError;

    /// Parses a symbol, ignoring ASCII case.
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        Self::ALL
            .into_iter()
            .find(|unit| unit.symbol().eq_ignore_ascii_case(input))
            .ok_or_else(|| ParseSizeUnitError(input.to_owned()))
    }
}

/// A number of bytes.
///
/// [`Display`](fmt::Display) picks the best unit and keeps up to two decimals.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(feature = "serde", serde(transparent))]
pub struct ByteSize(u64);

impl ByteSize {
    /// Creates a size from raw bytes.
    pub const fn from_bytes(bytes: u64) -> Self {
        Self(bytes)
    }

    /// Creates a size from a count of `unit`, saturating at [`u64::MAX`] bytes.
    pub const fn from_unit(value: u64, unit: SizeUnit) -> Self {
        Self(value.saturating_mul(unit.bytes()))
    }

    /// Creates a size from kilobytes.
    pub const fn from_kb(value: u64) -> Self {
        Self::from_unit(value, SizeUnit::Kilobyte)
    }

    /// Creates a size from megabytes.
    pub const fn from_mb(value: u64) -> Self {
        Self::from_unit(value, SizeUnit::Megabyte)
    }

    /// Creates a size from gigabytes.
    pub const fn from_gb(value: u64) -> Self {
        Self::from_unit(value, SizeUnit::Gigabyte)
    }

    /// Creates a size from terabytes.
    pub const fn from_tb(value: u64) -> Self {
        Self::from_unit(value, SizeUnit::Terabyte)
    }

    /// The size in bytes.
    pub const fn as_bytes(self) -> u64 {
        self.0
    }

    /// The size as a fractional count of `unit`. Intended for display.
    pub const fn as_unit(self, unit: SizeUnit) -> f64 {
        to_f64(self.0) / to_f64(unit.bytes())
    }

    /// The largest unit in which this size is at least 1.
    pub fn best_unit(self) -> SizeUnit {
        SizeUnit::best_fit(self.0)
    }

    /// The percentage of `total` that this size represents, within `0.0..=100.0`.
    ///
    /// Returns `0.0` when `total` is zero.
    pub const fn percent_of(self, total: Self) -> f64 {
        if total.0 == 0 {
            return 0.0;
        }
        (to_f64(self.0) / to_f64(total.0) * 100.0).clamp(0.0, 100.0)
    }

    /// The trimmed number and its best-fit unit, such as `("1.5", Megabyte)`.
    pub fn to_parts(self) -> (String, SizeUnit) {
        let unit = self.best_unit();
        let number = format_number(self.as_unit(unit));
        // Rounding can reach 1024, which reads better in the next unit.
        if number == "1024"
            && let Some(larger) = unit.larger()
        {
            return (format_number(self.as_unit(larger)), larger);
        }
        (number, unit)
    }
}

impl fmt::Display for ByteSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (number, unit) = self.to_parts();
        write!(f, "{number} {unit}")
    }
}

#[expect(
    clippy::as_conversions,
    clippy::cast_precision_loss,
    reason = "no lossless u64 to f64 conversion exists; values are only displayed"
)]
const fn to_f64(value: u64) -> f64 {
    value as f64
}

fn format_number(value: f64) -> String {
    format!("{value:.2}")
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::{ByteSize, SizeUnit};

    #[test]
    fn displays_in_best_unit() {
        assert_eq!(ByteSize::from_bytes(900).to_string(), "900 B", "bytes");
        assert_eq!(ByteSize::from_kb(1536).to_string(), "1.5 MB", "fraction");
        assert_eq!(ByteSize::from_gb(5).to_string(), "5 GB", "whole");
        assert_eq!(ByteSize::from_bytes(1_048_575).to_string(), "1 MB", "rounds up");
    }

    #[test]
    fn parses_units_ignoring_case() {
        assert_eq!("gb".parse(), Ok(SizeUnit::Gigabyte), "lowercase");
        assert!("XB".parse::<SizeUnit>().is_err(), "unknown unit");
    }

    #[test]
    fn percentage_is_bounded() {
        let over = ByteSize::from_gb(2).percent_of(ByteSize::from_gb(1));
        assert!((over - 100.0).abs() < f64::EPSILON, "clamped to 100");
        let empty = ByteSize::from_gb(1).percent_of(ByteSize::default());
        assert!(empty.abs() < f64::EPSILON, "zero total");
    }
}
