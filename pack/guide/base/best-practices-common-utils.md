# Rust Commons: Time

`aipack-cli/src/support/time.rs` keeps clock reads, timestamp formatting, calendar dates, and tick math in one place. Callers choose the result they need without repeating time zone or precision decisions.

## Choose the right representation

- **Unix microseconds:** `now_micro()` returns an `i64` for numeric wall-clock timestamps. A time before the Unix epoch maps to zero, and a value too large for `i64` saturates. Wall clocks can jump; use `std::time::Instant` to measure elapsed time.
- **RFC 3339 timestamps:** Use UTC for logs or values exchanged across systems, and local time for display. Choose whole seconds for readability or six fractional digits when microsecond precision matters. Local offset lookup and formatting are fallible; don't silently substitute UTC for a failed local lookup.
- **Calendar dates:** `today_utc()` and `today_local()` return `YYYY-MM-DD`. Choose the zone before extracting the date: the same instant can fall on different days near midnight.
- **Ticks:** `tick_count()` divides a supplied timestamp by a fixed interval, yielding the number of whole intervals since the epoch. The interval is rounded to whole microseconds with a minimum of one microsecond; nonpositive intervals use 100 ms. `tick_phase()` gives the position within a cycle, and `every_kth_tick()` checks whether that position is zero. These are queries, not a scheduler: repeated calls in the same tick can all return `true`.

## Keep the shared API small

Keep time helpers in a domain module such as `time`. If they're only used inside an application, keep them under `support`, as `aipack-cli` does. Reexport only the helpers that belong in the public API of a reusable library. Keep clock reads out of tick calculations so callers can reuse one timestamp and tests can supply fixed values.

The [standalone Rust sample](../samples/commons-design/) shows this split and uses typed `time` errors rather than depending on the CLI's error type. Run its tests from the repository root:

```sh
cargo test --manifest-path pack/samples/commons-design/Cargo.toml
```
