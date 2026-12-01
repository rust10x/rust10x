// region:    --- Modules

mod support;

// endregion: --- Modules

use crate::support::time as app_time;

fn main() -> Result<(), time::Error> {
	let timestamp = app_time::now_micro();
	let tick_seconds = 0.2;
	let cycle = 2;

	println!("Unix microseconds: {timestamp}");
	println!("UTC: {} ({})", app_time::now_rfc3339_utc_sec()?, app_time::now_rfc3339_utc_micro()?);
	println!("UTC date: {}", app_time::today_utc()?);
	println!("Tick: {}", app_time::tick_count(timestamp, tick_seconds));
	println!("Tick phase: {}", app_time::tick_phase(timestamp, tick_seconds, cycle));
	println!("First tick in cycle: {}", app_time::every_kth_tick(timestamp, tick_seconds, cycle));
	println!("Local: {} ({})", app_time::now_rfc3339_local_sec()?, app_time::now_rfc3339_local_micro()?);
	println!("Local date: {}", app_time::today_local()?);

	Ok(())
}
