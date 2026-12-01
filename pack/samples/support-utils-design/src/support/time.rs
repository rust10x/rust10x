use std::num::NonZeroU8;
use std::time::{SystemTime, UNIX_EPOCH};
use time::format_description::well_known::Iso8601;
use time::format_description::well_known::iso8601::{Config, EncodedConfig, TimePrecision};
use time::formatting::Formattable;
use time::{Date, Error, OffsetDateTime, UtcOffset};

/// Returns Unix microseconds, clamped to `0..=i64::MAX`.
///
/// This is a wall-clock timestamp, not a monotonic timer.
pub fn now_micro() -> i64 {
	let elapsed = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
	elapsed.as_micros().min(i64::MAX as u128) as i64
}

/// Formats local time with six fractional digits. Fails if the local offset is unavailable.
pub fn now_rfc3339_local_micro() -> Result<String, Error> {
	now_fmt_local(&RFC3339_MICRO)
}

/// Formats UTC with six fractional digits.
pub fn now_rfc3339_utc_micro() -> Result<String, Error> {
	now_fmt_utc(&RFC3339_MICRO)
}

/// Formats local time without fractional seconds. Fails if the local offset is unavailable.
pub fn now_rfc3339_local_sec() -> Result<String, Error> {
	now_fmt_local(&RFC3339_SEC)
}

/// Formats UTC without fractional seconds.
pub fn now_rfc3339_utc_sec() -> Result<String, Error> {
	now_fmt_utc(&RFC3339_SEC)
}

/// Returns the local calendar date as `YYYY-MM-DD`.
pub fn today_local() -> Result<String, Error> {
	Ok(format_date(now_local()?.date()))
}

/// Returns the UTC calendar date as `YYYY-MM-DD`.
pub fn today_utc() -> Result<String, Error> {
	Ok(format_date(OffsetDateTime::now_utc().date()))
}

// region:    --- Ticks

/// Counts whole ticks since the Unix epoch for a finite tick interval.
///
/// Negative timestamps count as zero. Nonpositive intervals use 100 ms;
/// positive intervals round to the nearest microsecond, with a minimum of one.
pub fn tick_count(time_micro: i64, tick_seconds: f64) -> i64 {
	let safe_tick = if tick_seconds <= 0.0 { 0.1 } else { tick_seconds };
	let micros_per_tick = ((safe_tick * 1_000_000.0).round() as i64).max(1);
	time_micro.max(0) / micros_per_tick
}

/// Returns a zero-based position in a `k`-tick cycle. Nonpositive `k` acts as `1`.
pub fn tick_phase(time_micro: i64, tick_seconds: f64, k: i64) -> i64 {
	tick_count(time_micro, tick_seconds) % k.max(1)
}

/// Checks whether the supplied timestamp falls in the first tick of its cycle.
///
/// Calls within the same tick return the same result; this does not track transitions.
pub fn every_kth_tick(time_micro: i64, tick_seconds: f64, k: i64) -> bool {
	tick_phase(time_micro, tick_seconds, k) == 0
}

// endregion: --- Ticks

// region:    --- Support

const RFC3339_SEC_CONFIG: EncodedConfig = Config::DEFAULT
	.set_time_precision(TimePrecision::Second { decimal_digits: None })
	.encode();
const RFC3339_SEC: Iso8601<RFC3339_SEC_CONFIG> = Iso8601;

const RFC3339_MICRO_CONFIG: EncodedConfig = Config::DEFAULT
	.set_time_precision(TimePrecision::Second {
		decimal_digits: NonZeroU8::new(6),
	})
	.encode();
const RFC3339_MICRO: Iso8601<RFC3339_MICRO_CONFIG> = Iso8601;

fn now_local() -> Result<OffsetDateTime, Error> {
	let now_utc = OffsetDateTime::now_utc();
	// Resolve the offset for the captured instant, even at a local offset transition.
	let offset = UtcOffset::local_offset_at(now_utc)?;
	Ok(now_utc.to_offset(offset))
}

fn now_fmt_utc<F: Formattable + ?Sized>(fmt: &F) -> Result<String, Error> {
	OffsetDateTime::now_utc().format(fmt).map_err(Into::into)
}

fn now_fmt_local<F: Formattable + ?Sized>(fmt: &F) -> Result<String, Error> {
	now_local()?.format(fmt).map_err(Into::into)
}

fn format_date(date: Date) -> String {
	format!("{:04}-{:02}-{:02}", date.year(), date.month() as u8, date.day())
}

// endregion: --- Support

// region:    --- Tests

#[cfg(test)]
#[path = "time_tests.rs"]
mod tests;

// endregion: --- Tests
