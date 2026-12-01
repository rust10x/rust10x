use crate::model::{EpochUs, Id};
use modql::SqliteFromRow;
use modql::field::Fields;

// region:    --- Types

#[derive(Debug, Clone, Fields, SqliteFromRow)]
pub struct Chat {
	// -- Keys
	pub id: Id,

	// -- Timestamps
	pub ctime: EpochUs,
	pub mtime: EpochUs,

	// -- Props
	pub title: String,
	pub description: Option<String>,
}

#[derive(Debug, Clone, Fields)]
pub struct ChatForCreate {
	pub title: String,
	pub description: Option<String>,
}

#[derive(Debug, Default, Clone, Fields)]
pub struct ChatForUpdate {
	pub title: Option<String>,
	pub description: Option<String>,
}

// endregion: --- Types
