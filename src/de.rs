//! Lenient deserializers for query strings, forms and JSON.
//!
//! Use them with `#[serde(default, deserialize_with = "...")]`. They inspect the
//! input to decide its type, so they need a self-describing format.
//!
//! ```
//! #[derive(serde::Deserialize)]
//! struct Filter {
//!     #[serde(default, deserialize_with = "utilkit::de::comma_separated_or_seq")]
//!     tags: Vec<String>,
//!     #[serde(default, deserialize_with = "utilkit::de::empty_as_none")]
//!     year: Option<u16>,
//! }
//! ```

use std::{fmt, str::FromStr};

use serde::{
    Deserialize, Deserializer,
    de::{self, SeqAccess, Visitor},
};

// Bounds the preallocation requested by an untrusted size hint.
const MAX_PREALLOCATION: usize = 1024;

struct StringList(Vec<String>);

impl<'de> Deserialize<'de> for StringList {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(StringListVisitor).map(Self)
    }
}

struct StringListVisitor;

impl<'de> Visitor<'de> for StringListVisitor {
    type Value = Vec<String>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("a comma-separated string or an array of strings")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<Self::Value, E> {
        Ok(value
            .split(',')
            .map(str::trim)
            .filter(|item| !item.is_empty())
            .map(ToOwned::to_owned)
            .collect())
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Self::Value, A::Error> {
        let capacity = seq.size_hint().unwrap_or(0).min(MAX_PREALLOCATION);
        let mut items = Vec::with_capacity(capacity);
        while let Some(item) = seq.next_element()? {
            items.push(item);
        }
        Ok(items)
    }
}

/// Accepts `"a, b"` or `["a", "b"]`.
///
/// String input is split on commas, trimmed, and stripped of empty items.
/// Array items are kept unchanged.
///
/// # Errors
///
/// Returns an error for any other kind of value.
pub fn comma_separated_or_seq<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    StringList::deserialize(deserializer).map(|list| list.0)
}

/// Like [`comma_separated_or_seq`], but maps `null` to `None`.
///
/// # Errors
///
/// Returns an error for any other kind of value.
pub fn opt_comma_separated_or_seq<'de, D>(
    deserializer: D,
) -> Result<Option<Vec<String>>, D::Error>
where
    D: Deserializer<'de>,
{
    Ok(Option::<StringList>::deserialize(deserializer)?.map(|list| list.0))
}

/// Parses a string field, treating `null` and blank strings as `None`.
///
/// Browser forms submit `status=` to mean "no filter".
///
/// # Errors
///
/// Returns an error if the value is not a string or cannot be parsed as `T`.
pub fn empty_as_none<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: Deserializer<'de>,
    T: FromStr,
    T::Err: fmt::Display,
{
    let raw = Option::<String>::deserialize(deserializer)?;
    match raw.as_deref().map(str::trim) {
        None | Some("") => Ok(None),
        Some(value) => value.parse().map(Some).map_err(de::Error::custom),
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;

    #[derive(Deserialize)]
    struct Filter {
        #[serde(default, deserialize_with = "super::opt_comma_separated_or_seq")]
        tags: Option<Vec<String>>,
        #[serde(default, deserialize_with = "super::empty_as_none")]
        year: Option<u16>,
    }

    #[test]
    fn accepts_form_and_json_shapes() {
        let filter: Filter =
            serde_json::from_str(r#"{"tags":"a, ,b","year":""}"#).expect("valid input");
        assert_eq!(filter.tags.expect("present"), ["a", "b"], "split and trimmed");
        assert_eq!(filter.year, None, "blank means none");
    }

    #[test]
    fn null_list_is_none() {
        let filter: Filter = serde_json::from_str(r#"{"tags":null}"#).expect("valid input");
        assert!(filter.tags.is_none(), "null is accepted");
    }
}
