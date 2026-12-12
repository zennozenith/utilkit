//! Normalised `type/subtype` media types.
//!
//! This validates syntax only. It does not inspect file contents, so never
//! trust a client-supplied media type for security decisions.
//!
//! ```
//! use utilkit::mime::MimeType;
//!
//! let mime: MimeType = "Text/HTML; charset=utf-8".parse()?;
//! assert_eq!(mime.as_str(), "text/html", "lowercased, parameters removed");
//! # Ok::<(), utilkit::mime::InvalidMimeType>(())
//! ```

use std::{fmt, str::FromStr};

/// The string is not a valid media type.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid MIME type: {0:?}")]
pub struct InvalidMimeType(String);

/// A lowercase media type without parameters.
///
/// The default is [`MimeType::OCTET_STREAM`].
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MimeType(String);

impl MimeType {
    /// The media type for arbitrary binary data.
    pub const OCTET_STREAM: &'static str = "application/octet-stream";

    /// The full `type/subtype` string.
    pub const fn as_str(&self) -> &str {
        self.0.as_str()
    }

    /// The part before `/`, such as `image`.
    pub fn top_level(&self) -> &str {
        self.0.split_once('/').map_or("", |(top, _)| top)
    }

    /// The part after `/`, such as `png`.
    pub fn subtype(&self) -> &str {
        self.0.split_once('/').map_or("", |(_, sub)| sub)
    }

    /// Whether this is the fallback [`MimeType::OCTET_STREAM`].
    pub fn is_octet_stream(&self) -> bool {
        self.0 == Self::OCTET_STREAM
    }

    /// Deserializes leniently: `null` and invalid strings become the default.
    ///
    /// Use with `#[serde(default, deserialize_with = "MimeType::deserialize_lenient")]`.
    ///
    /// # Errors
    ///
    /// Returns an error if the value is neither a string nor `null`.
    #[cfg(feature = "serde")]
    pub fn deserialize_lenient<'de, D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        use serde::Deserialize as _;

        Ok(Option::<String>::deserialize(deserializer)?.into())
    }
}

impl Default for MimeType {
    fn default() -> Self {
        Self(Self::OCTET_STREAM.to_owned())
    }
}

impl FromStr for MimeType {
    type Err = InvalidMimeType;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        // Parameters such as `; charset=utf-8` are dropped.
        let essence = input
            .split_once(';')
            .map_or(input, |(essence, _)| essence)
            .trim()
            .to_ascii_lowercase();
        match essence.split_once('/') {
            Some((top, sub)) if is_token(top) && is_token(sub) => Ok(Self(essence)),
            _ => Err(InvalidMimeType(input.to_owned())),
        }
    }
}

/// Lenient conversion for nullable database columns:
/// missing or invalid values become the default.
impl From<Option<String>> for MimeType {
    fn from(value: Option<String>) -> Self {
        value.and_then(|text| text.parse().ok()).unwrap_or_default()
    }
}

impl fmt::Display for MimeType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(&self.0)
    }
}

impl AsRef<str> for MimeType {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for MimeType {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for MimeType {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer)?
            .parse()
            .map_err(serde::de::Error::custom)
    }
}

fn is_token(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::MimeType;

    #[test]
    fn rejects_malformed_input() {
        for input in ["", "text", "text/", "/html", "a/b/c", "te xt/html"] {
            assert!(input.parse::<MimeType>().is_err(), "accepted {input:?}");
        }
    }

    #[test]
    fn missing_value_falls_back() {
        assert!(MimeType::from(None).is_octet_stream(), "default is used");
    }
}
