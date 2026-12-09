//! Parse human-written durations such as `90s`.
//!
//! This is the starting point of an eval task: see `TASK.md`.

use std::time::Duration;

/// Why a duration could not be parsed.
#[derive(Debug, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ParseError {
    /// The input is empty or only whitespace.
    Empty,
    /// A number is missing or malformed.
    InvalidNumber,
    /// A unit is missing or not one this parser knows.
    UnknownUnit,
    /// The same unit appears more than once.
    DuplicateUnit,
    /// The duration is too large to represent.
    Overflow,
}

/// Parse a human-written duration. Currently only whole seconds, like `90s`.
pub fn parse_duration(input: &str) -> Result<Duration, ParseError> {
    let number = input.strip_suffix('s').ok_or(ParseError::UnknownUnit)?;
    number
        .parse::<u64>()
        .map(Duration::from_secs)
        .map_err(|_| ParseError::InvalidNumber)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_seconds() {
        assert_eq!(parse_duration("90s"), Ok(Duration::from_secs(90)));
    }
}
