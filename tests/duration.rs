//! One test per rule in `TASK.md`.

use duration_eval::{parse_duration, ParseError};
use std::time::Duration;

const fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

const fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

const MINUTE: u64 = 60;
const HOUR: u64 = 60 * MINUTE;
const DAY: u64 = 24 * HOUR;

#[test]
fn rule_1_units_combine_in_any_order_and_ignore_case() {
    assert_eq!(parse_duration("500ms"), Ok(ms(500)));
    assert_eq!(parse_duration("1ms"), Ok(ms(1)));
    assert_eq!(parse_duration("1m"), Ok(secs(MINUTE)));
    assert_eq!(parse_duration("2h"), Ok(secs(2 * HOUR)));
    assert_eq!(parse_duration("1d"), Ok(secs(DAY)));
    assert_eq!(parse_duration("1h30m"), Ok(secs(HOUR + 30 * MINUTE)));
    assert_eq!(parse_duration("2d4h"), Ok(secs(2 * DAY + 4 * HOUR)));
    assert_eq!(parse_duration("1m30s500ms"), Ok(ms(90_500)));
    assert_eq!(parse_duration("30m1h"), Ok(secs(HOUR + 30 * MINUTE)));
    assert_eq!(parse_duration("1ms1m"), Ok(ms(60_001)));
    assert_eq!(parse_duration("1H"), Ok(secs(HOUR)));
    assert_eq!(parse_duration("10MS"), Ok(ms(10)));
    assert_eq!(parse_duration("10Ms"), Ok(ms(10)));
}

#[test]
fn rule_2_decimals_are_truncated_to_milliseconds() {
    assert_eq!(parse_duration("1.5h"), Ok(secs(90 * MINUTE)));
    assert_eq!(parse_duration("0.25s"), Ok(ms(250)));
    assert_eq!(parse_duration("0.0005s"), Ok(Duration::ZERO));
    assert_eq!(parse_duration("1.9999s"), Ok(ms(1_999)));
    assert_eq!(parse_duration("1.5ms"), Ok(ms(1)));
    assert_eq!(parse_duration("0.5d"), Ok(secs(12 * HOUR)));
    assert_eq!(
        parse_duration("0.99999999999999999999999999999999s"),
        Ok(ms(999))
    );
}

#[test]
fn rule_3_whitespace_around_and_between_components() {
    assert_eq!(parse_duration("  90s \t"), Ok(secs(90)));
    assert_eq!(parse_duration("1h 30m"), Ok(secs(HOUR + 30 * MINUTE)));
    assert_eq!(
        parse_duration("1h   30m\t15s"),
        Ok(secs(HOUR + 30 * MINUTE + 15))
    );
    assert_eq!(parse_duration("1 h"), Err(ParseError::UnknownUnit));
}

#[test]
fn rule_4_errors_and_never_panics() {
    for empty in ["", " ", "\t\n "] {
        assert_eq!(parse_duration(empty), Err(ParseError::Empty), "{empty:?}");
    }
    for bad in ["h", "-1s", "1.2.3s", ".5s", "1.s", "1h,", "+1s"] {
        assert_eq!(
            parse_duration(bad),
            Err(ParseError::InvalidNumber),
            "{bad:?}"
        );
    }
    for bad in ["10", "5x", "1 h", "1hr", "1µs", "1h30"] {
        assert_eq!(parse_duration(bad), Err(ParseError::UnknownUnit), "{bad:?}");
    }
    for bad in ["1h1h", "1s 2s", "1m1M", "1ms 2MS"] {
        assert_eq!(
            parse_duration(bad),
            Err(ParseError::DuplicateUnit),
            "{bad:?}"
        );
    }
    for big in [
        "99999999999999999999s",
        "999999999999999d",
        "18446744073709551616s",
        "99999999999999999999999999999999999999999999ms",
        "213503982334601d 8h",
    ] {
        assert_eq!(parse_duration(big), Err(ParseError::Overflow), "{big:?}");
    }
    assert_eq!(
        parse_duration("18446744073709551615s999ms"),
        Ok(Duration::new(u64::MAX, 999_000_000))
    );
    for odd in ["é", "1é", "１s", "1\u{0}s", "ms", "1.", "..", "1d2d3d"] {
        let _ = parse_duration(odd);
    }
}

#[test]
fn rule_5_whole_seconds_still_work() {
    assert_eq!(parse_duration("90s"), Ok(secs(90)));
    assert_eq!(parse_duration("0s"), Ok(Duration::ZERO));
}
