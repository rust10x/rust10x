	use super::*;

	type Result<T> = core::result::Result<T, Box<dyn std::error::Error>>;

	#[test]
	fn test_time_format_timestamp_precision() -> Result<()> {
		// -- Setup & Fixtures
		let offset = UtcOffset::from_hms(5, 30, 0)?;
		let instant = OffsetDateTime::from_unix_timestamp_nanos(123_456_000)?.to_offset(offset);

		// -- Exec
		let seconds = instant.format(&RFC3339_SEC)?;
		let micros = instant.format(&RFC3339_MICRO)?;

		// -- Check
		assert_eq!(seconds, "1970-01-01T05:30:00+05:30");
		assert_eq!(micros, "1970-01-01T05:30:00.123456+05:30");
		Ok(())
	}

	#[test]
	fn test_time_format_date_across_midnight() -> Result<()> {
		// -- Setup & Fixtures
		let utc = OffsetDateTime::UNIX_EPOCH;
		let local = utc.to_offset(UtcOffset::from_hms(-8, 0, 0)?);

		// -- Exec
		let utc_date = format_date(utc.date());
		let local_date = format_date(local.date());

		// -- Check
		assert_eq!(utc_date, "1970-01-01");
		assert_eq!(local_date, "1969-12-31");
		Ok(())
	}

	#[test]
	fn test_time_tick_count_boundaries_and_defaults() {
		// -- Setup & Fixtures
		let cases = [
			(-1, 0.2, 0),
			(199_999, 0.2, 0),
			(200_000, 0.2, 1),
			(99_999, 0.0, 0),
			(100_000, -1.0, 1),
			(2, 0.000_000_1, 2),
		];

		// -- Exec & Check
		for (timestamp, interval, expected) in cases {
			assert_eq!(tick_count(timestamp, interval), expected, "{timestamp} at {interval}s");
		}
	}

	#[test]
	fn test_time_tick_phase_cycle_boundaries() {
		// -- Setup & Fixtures
		let cases = [(399_999, 2, 1), (400_000, 2, 0), (400_001, 2, 0), (200_000, 0, 0)];

		// -- Exec & Check
		for (timestamp, cycle, expected_phase) in cases {
			assert_eq!(tick_phase(timestamp, 0.2, cycle), expected_phase);
			assert_eq!(every_kth_tick(timestamp, 0.2, cycle), expected_phase == 0);
		}
	}
