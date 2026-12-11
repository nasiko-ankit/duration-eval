//! Parse human-written durations such as `90s`, `1h30m` or `1.5h`.
//!
//! This is the starting point of an eval task: see `TASK.md`.

use std::time::Duration;

/// Why a duration could not be parsed.
#[derive(Debug, PartialEq, Eq)]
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

const MS_PER_SECOND: u128 = 1_000;
const NANOS_PER_MS: u32 = 1_000_000;

/// The units this parser knows, with their length in milliseconds.
const UNITS: [(&str, u128); 5] = [
    ("ms", 1),
    ("s", MS_PER_SECOND),
    ("m", 60 * MS_PER_SECOND),
    ("h", 60 * 60 * MS_PER_SECOND),
    ("d", 24 * 60 * 60 * MS_PER_SECOND),
];

/// Parse a human-written duration.
///
/// A duration is one or more components, each a number followed directly by a unit
/// (`ms`, `s`, `m`, `h`, `d`, case-insensitive), in any order, optionally separated by
/// whitespace. Numbers may have a decimal part; the result is truncated to milliseconds.
pub fn parse_duration(input: &str) -> Result<Duration, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }

    let mut seen = [false; UNITS.len()];
    let mut total_ms: u128 = 0;
    for chunk in trimmed.split_whitespace() {
        let mut rest = chunk;
        while !rest.is_empty() {
            let (number, unit, after) = split_component(rest);
            let unit_ms = parse_number_and_unit(number, unit, &mut seen)?;
            total_ms = total_ms.checked_add(unit_ms).ok_or(ParseError::Overflow)?;
            rest = after;
        }
    }
    ms_to_duration(total_ms)
}

/// Split `text` into its leading number (digits and dots), the unit letters after it,
/// and whatever follows.
fn split_component(text: &str) -> (&str, &str, &str) {
    let number_end = text
        .find(|c: char| !(c.is_ascii_digit() || c == '.'))
        .unwrap_or(text.len());
    let (number, rest) = text.split_at(number_end);
    let unit_end = rest
        .find(|c: char| !c.is_alphabetic())
        .unwrap_or(rest.len());
    let (unit, after) = rest.split_at(unit_end);
    (number, unit, after)
}

/// Validate one component and return its length in milliseconds, marking its unit as
/// seen. The number is checked first, then the unit, then repetition.
fn parse_number_and_unit(
    number: &str,
    unit: &str,
    seen: &mut [bool; UNITS.len()],
) -> Result<u128, ParseError> {
    let (whole, fraction) = split_number(number)?;
    let index = UNITS
        .iter()
        .position(|(name, _)| unit.eq_ignore_ascii_case(name))
        .ok_or(ParseError::UnknownUnit)?;
    if std::mem::replace(&mut seen[index], true) {
        return Err(ParseError::DuplicateUnit);
    }
    let unit_ms = UNITS[index].1;
    parse_whole(whole)?
        .checked_mul(unit_ms)
        .and_then(|ms| ms.checked_add(fraction_ms(fraction, unit_ms)))
        .ok_or(ParseError::Overflow)
}

/// Split `digits[.digits]` into its whole and fractional digits.
fn split_number(number: &str) -> Result<(&str, &str), ParseError> {
    let (whole, fraction) = match number.split_once('.') {
        Some((_, "")) => return Err(ParseError::InvalidNumber),
        Some(parts) => parts,
        None => (number, ""),
    };
    let is_digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || !is_digits(whole) || !is_digits(fraction) {
        return Err(ParseError::InvalidNumber);
    }
    Ok((whole, fraction))
}

/// Parse a string of ASCII digits, reporting `Overflow` rather than wrapping.
fn parse_whole(digits: &str) -> Result<u128, ParseError> {
    digits.bytes().try_fold(0u128, |acc, b| {
        acc.checked_mul(10)
            .and_then(|acc| acc.checked_add(u128::from(b - b'0')))
            .ok_or(ParseError::Overflow)
    })
}

/// `floor(0.<digits> * unit_ms)`, exact for any number of digits.
///
/// Working from the last digit back, `floor((d * unit + carry) / 10)` with an integer
/// `carry` equals the same expression with the exact real carry, so no precision is
/// lost and the carry always stays below `unit_ms`.
fn fraction_ms(digits: &str, unit_ms: u128) -> u128 {
    digits
        .bytes()
        .rev()
        .fold(0, |carry, b| (u128::from(b - b'0') * unit_ms + carry) / 10)
}

fn ms_to_duration(total_ms: u128) -> Result<Duration, ParseError> {
    let secs = u64::try_from(total_ms / MS_PER_SECOND).map_err(|_| ParseError::Overflow)?;
    // The remainder is below 1000, so it always fits in a u32.
    let sub_ms = (total_ms % MS_PER_SECOND) as u32;
    Ok(Duration::new(secs, sub_ms * NANOS_PER_MS))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_seconds() {
        assert_eq!(parse_duration("90s"), Ok(Duration::from_secs(90)));
    }

    #[test]
    fn fraction_ms_is_exact() {
        assert_eq!(fraction_ms("5", 1_000), 500);
        assert_eq!(fraction_ms("0005", 1_000), 0);
        assert_eq!(
            fraction_ms("999999999999999999999999", 86_400_000),
            86_399_999
        );
    }
}
