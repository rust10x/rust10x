use super::base::{self, Bmc, EntityType};
use crate::model::{Id, Message, MessageForCreate, MessageForUpdate, ModelManager, Result};

pub struct MessageBmc;

/// Message operations
impl MessageBmc {
	pub async fn create(mm: &ModelManager, input: MessageForCreate) -> Result<Id> {
		base::create::<Self>(input, async |input, id, now| {
			mm.store().insert_message(input, id, now).await
		})
		.await
	}

	pub async fn get(mm: &ModelManager, id: Id) -> Result<Message> {
		base::get::<Self>(id, async |id| mm.store().fetch_message(id).await).await
	}

	pub async fn update(mm: &ModelManager, id: Id, input: MessageForUpdate) -> Result<usize> {
		base::update::<Self>(id, input, async |id, input, mtime| {
			mm.store().update_message(id, input, mtime).await
		})
		.await
	}

	pub async fn list_for_chat(mm: &ModelManager, chat_id: Id, limit: Option<u32>) -> Result<Vec<Message>> {
		mm.store().list_messages_for_chat(chat_id, base::list_limit(limit)).await
	}
}

/// Message metadata for shared BMC operations
impl Bmc for MessageBmc {
	type Entity = Message;
	type ForCreate = MessageForCreate;
	type ForUpdate = MessageForUpdate;

	const ENTITY_TYPE: EntityType = EntityType::Message;
}
