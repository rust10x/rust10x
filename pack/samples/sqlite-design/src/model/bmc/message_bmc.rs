//! BMC for the Message object.
//!
//! - Chat-scoped lists use IDs to break timestamp ties, not to guarantee a per-chat sequence.

use super::base::{self, EntityType};
use super::support::{self, DbBmc};
use crate::model::{Id, Message, MessageForCreate, MessageForUpdate, ModelManager, Result};
use modql::field::HasSqliteFields;

pub struct MessageBmc;

/// Message operations
impl MessageBmc {
	pub async fn create(mm: &ModelManager, input: MessageForCreate) -> Result<Id> {
		Self::insert_message(mm, input).await
	}

	pub async fn get(mm: &ModelManager, id: Id) -> Result<Message> {
		Self::fetch_message(mm, id).await
	}

	pub async fn update(mm: &ModelManager, id: Id, input: MessageForUpdate) -> Result<usize> {
		Self::update_message(mm, id, input).await
	}

	pub async fn list_for_chat(mm: &ModelManager, chat_id: Id, limit: Option<u32>) -> Result<Vec<Message>> {
		mm.db()
			.fetch_all(
				"SELECT id, chat_id, ctime, mtime, author, content
				 FROM message WHERE chat_id = ?1 ORDER BY ctime ASC, id ASC LIMIT ?2",
				(chat_id, base::list_limit(limit)),
			)
			.await
	}
}

/// Message metadata for shared BMC operations
impl DbBmc for MessageBmc {
	type Entity = Message;

	const TABLE: &'static str = "message";
	const ENTITY_TYPE: EntityType = EntityType::Message;
}


// region:    --- Support

/// Message queries and writes
impl MessageBmc {
	async fn insert_message(mm: &ModelManager, input: MessageForCreate) -> Result<Id> {
		support::create::<Self>(mm, input.sqlite_not_none_fields()).await
	}

	async fn fetch_message(mm: &ModelManager, id: Id) -> Result<Message> {
		base::get::<Self>(mm, id).await
	}

	async fn update_message(mm: &ModelManager, id: Id, input: MessageForUpdate) -> Result<usize> {
		support::update::<Self>(mm, id, input.sqlite_not_none_fields()).await
	}
}

// endregion: --- Support
