//! BMC for the Chat object.

use super::base::{self, EntityType};
use super::support::{self, DbBmc};
use crate::model::{Chat, ChatForCreate, ChatForUpdate, Id, ModelManager, Result};
use modql::field::HasSqliteFields;

pub struct ChatBmc;

/// Chat operations
impl ChatBmc {
	pub async fn create(mm: &ModelManager, input: ChatForCreate) -> Result<Id> {
		Self::insert_chat(mm, input).await
	}

	pub async fn get(mm: &ModelManager, id: Id) -> Result<Chat> {
		Self::fetch_chat(mm, id).await
	}

	pub async fn update(mm: &ModelManager, id: Id, input: ChatForUpdate) -> Result<usize> {
		Self::update_chat(mm, id, input).await
	}
}

/// Chat metadata for shared BMC operations
impl DbBmc for ChatBmc {
	type Entity = Chat;

	const TABLE: &'static str = "chat";
	const ENTITY_TYPE: EntityType = EntityType::Chat;
}

// region:    --- Support

/// Chat queries and writes
impl ChatBmc {
	async fn insert_chat(mm: &ModelManager, input: ChatForCreate) -> Result<Id> {
		support::create::<Self>(mm, input.sqlite_not_none_fields()).await
	}

	async fn fetch_chat(mm: &ModelManager, id: Id) -> Result<Chat> {
		base::get::<Self>(mm, id).await
	}

	async fn update_chat(mm: &ModelManager, id: Id, input: ChatForUpdate) -> Result<usize> {
		support::update::<Self>(mm, id, input.sqlite_not_none_fields()).await
	}
}

// endregion: --- Support
