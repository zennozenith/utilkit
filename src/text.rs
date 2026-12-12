//! Helpers for user-supplied text.

/// The input is not a recognised boolean.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("invalid boolean value {0:?}: expected true/false, yes/no, 1/0 or on/off")]
pub struct ParseBoolError(String);

/// Parses the boolean spellings common in forms and environment variables.
///
/// Matching ignores ASCII case and surrounding whitespace.
///
/// ```
/// assert_eq!(utilkit::text::parse_bool(" Yes "), Ok(true), "yes is true");
/// ```
///
/// # Errors
///
/// Returns [`ParseBoolError`] for any other input.
pub fn parse_bool(input: &str) -> Result<bool, ParseBoolError> {
    match input.trim().to_ascii_lowercase().as_str() {
        "true" | "yes" | "1" | "on" => Ok(true),
        "false" | "no" | "0" | "off" => Ok(false),
        _ => Err(ParseBoolError(input.to_owned())),
    }
}

/// Escapes `%`, `_` and `\` so that `LIKE` matches them literally.
///
/// The query must declare `ESCAPE '\'`. This is not protection against SQL
/// injection, so still pass the result as a bound parameter.
pub fn escape_like(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len());
    for character in input.chars() {
        if matches!(character, '%' | '_' | '\\') {
            escaped.push('\\');
        }
        escaped.push(character);
    }
    escaped
}

/// Builds a `LIKE` pattern matching any value that contains `input`.
///
/// ```
/// assert_eq!(utilkit::text::like_contains_pattern("50%"), r"%50\%%", "escaped");
/// ```
pub fn like_contains_pattern(input: &str) -> String {
    format!("%{}%", escape_like(input))
}

#[cfg(test)]
mod tests {
    use super::{like_contains_pattern, parse_bool};

    #[test]
    fn like_pattern_escapes_wildcards() {
        assert_eq!(like_contains_pattern(r"a%b_c\d"), r"%a\%b\_c\\d%", "escaped");
    }

    #[test]
    fn unknown_boolean_is_rejected() {
        assert!(parse_bool("maybe").is_err(), "not a boolean");
        assert_eq!(parse_bool("OFF"), Ok(false), "case is ignored");
    }
}
