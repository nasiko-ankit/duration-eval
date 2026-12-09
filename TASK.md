# The task

Paste everything below the line into Claude Code, as your first message in a new session.

---

`parse_duration` in `src/lib.rs` only understands whole seconds like `90s`. Extend it:

1. Units `ms`, `s`, `m`, `h`, `d` (a day is 24 hours), combinable in any order: `1h30m`,
   `2d4h`, `1m30s500ms`, `30m1h`. `ms` is milliseconds (`1ms` is not one minute). Units are
   case-insensitive (`1H`, `10MS`).
2. Decimal numbers: `1.5h` is 90 minutes, `0.25s` is 250 ms. Precision is one millisecond;
   anything finer is truncated (`0.0005s` is zero).
3. Whitespace around the input is ignored, and components may be separated by spaces
   (`1h 30m`). There is no space inside a component: `1 h` is invalid.
4. Errors, using the existing `ParseError`:
   - empty or all-whitespace input: `Empty`
   - a missing or malformed number (`h`, `-1s`, `1.2.3s`): `InvalidNumber`
   - a missing or unknown unit (`10`, `5x`, `1 h`): `UnknownUnit`
   - the same unit twice (`1h1h`, `1s 2s`): `DuplicateUnit`
   - a total too large for `Duration`, or any intermediate overflow
     (`99999999999999999999s`, `999999999999999d`): `Overflow`
   It must never panic, whatever the input.
5. `90s` still works.

Write the tests first in `tests/duration.rs`, one test per rule above, and check they fail.
Then implement the fix. Commit the fix and the tests together in a single commit.
