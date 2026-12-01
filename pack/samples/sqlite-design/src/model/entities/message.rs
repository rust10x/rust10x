use crate::model::{EpochUs, Id};
use modql::field::Fields;
use modql::{SqliteFromRow, SqliteFromValue, SqliteToValue};

// region:    --- Types

#[derive(Debug, Clone, Fields, SqliteFromRow)]
pub struct Message {
	// -- Keys
	pub id: Id,
	pub chat_id: Id,

	// -- Timestamps
	pub ctime: EpochUs,
	pub mtime: EpochUs,

	// -- Props
	pub author: Author,
	pub content: String,
}

#[derive(Debug, Clone, Fields)]
pub struct MessageForCreate {
	pub chat_id: Id,

	pub author: Author,
	pub content: String,
}

#[derive(Debug, Default, Clone, Fields)]
pub struct MessageForUpdate {
	pub content: Option<String>,
}

/// The variant names match the existing SQLite text values.
#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, SqliteFromValue, SqliteToValue)]
pub enum Author {
	user,
	ai,
}

/// Idiomatic aliases for the stored author labels
#[allow(non_upper_case_globals)]
impl Author {
	pub const User: Self = Self::user;
	pub const Ai: Self = Self::ai;
}

// endregion: --- Types
