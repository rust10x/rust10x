use crate::model::Result;
use derive_more::{Display, From};
use modql::{SqliteFromValue, SqliteToValue};
use std::time::{SystemTime, UNIX_EPOCH};
use uuid::Uuid;

// region:    --- Types

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Display, From, SqliteFromValue, SqliteToValue)]
pub struct Id(Uuid);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Display, From, SqliteFromValue, SqliteToValue)]
pub struct EpochUs(i64);

// endregion: --- Types

/// Wall-clock timestamps
impl EpochUs {
	pub fn now() -> Result<Self> {
		let micros = SystemTime::now().duration_since(UNIX_EPOCH)?.as_micros();
		Ok(Self(micros.try_into()?))
	}
}
