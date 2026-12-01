use super::base::{self, Bmc, EntityType};
use crate::model::{Chat, ChatForCreate, ChatForUpdate, Id, ModelManager, Result};

pub struct ChatBmc;

/// Chat operations
impl ChatBmc {
	pub async fn create(mm: &ModelManager, input: ChatForCreate) -> Result<Id> {
		base::create::<Self>(input, async |input, id, now| {
			mm.store().insert_chat(input, id, now).await
		})
		.await
	}

	pub async fn get(mm: &ModelManager, id: Id) -> Result<Chat> {
		base::get::<Self>(id, async |id| mm.store().fetch_chat(id).await).await
	}

	pub async fn update(mm: &ModelManager, id: Id, input: ChatForUpdate) -> Result<usize> {
		base::update::<Self>(id, input, async |id, input, mtime| {
			mm.store().update_chat(id, input, mtime).await
		})
		.await
	}
}

/// Chat metadata for shared BMC operations
impl Bmc for ChatBmc {
	type Entity = Chat;
	type ForCreate = ChatForCreate;
	type ForUpdate = ChatForUpdate;

	const ENTITY_TYPE: EntityType = EntityType::Chat;
}
