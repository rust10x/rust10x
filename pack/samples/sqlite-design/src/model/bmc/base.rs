use crate::model::{EpochUs, Error, Id, Result};
use uuid::Uuid;

pub(in crate::model) const SCHEMA: &str = include_str!("schema.sql");

// region:    --- Types

pub(super) trait Bmc {
	type Entity;
	type ForCreate;
	type ForUpdate;

	const ENTITY_TYPE: EntityType;
}

#[derive(Debug, Clone, Copy)]
pub(super) enum EntityType {
	Chat,
	Message,
}

// endregion: --- Types

pub(super) async fn create<B: Bmc>(
	input: B::ForCreate,
	insert: impl AsyncFnOnce(B::ForCreate, Id, EpochUs) -> Result<()>,
) -> Result<Id> {
	let id = Id::from(Uuid::now_v7());
	insert(input, id, EpochUs::now()?).await?;
	Ok(id)
}

pub(super) async fn get<B: Bmc>(id: Id, fetch: impl AsyncFnOnce(Id) -> Result<Option<B::Entity>>) -> Result<B::Entity> {
	fetch(id).await?.ok_or_else(|| not_found(B::ENTITY_TYPE, id))
}

pub(super) async fn update<B: Bmc>(
	id: Id,
	input: B::ForUpdate,
	write: impl AsyncFnOnce(Id, B::ForUpdate, EpochUs) -> Result<usize>,
) -> Result<usize> {
	write(id, input, EpochUs::now()?).await
}

pub(super) fn list_limit(limit: Option<u32>) -> u32 {
	limit.unwrap_or(100).min(1_000)
}

// region:    --- Support

fn not_found(entity_type: EntityType, id: Id) -> Error {
	format!("{entity_type:?} {id} not found").into()
}

// endregion: --- Support
