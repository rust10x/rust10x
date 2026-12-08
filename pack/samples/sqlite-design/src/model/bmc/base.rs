//! Missing-row errors and list limits shared by controllers.
//!
//! Query failures propagate unchanged, and an explicit zero limit stays zero.

use super::support::{self, DbBmc};
use crate::model::{Error, Id, ModelManager, Result};

const DEFAULT_LIST_LIMIT: u32 = 100;
const MAX_LIST_LIMIT: u32 = 1_000;

// region:    --- Types

#[derive(Debug, Clone, Copy)]
pub(super) enum EntityType {
	Chat,
	Message,
}

// endregion: --- Types

pub(super) async fn get<B: DbBmc>(mm: &ModelManager, id: Id) -> Result<B::Entity> {
	support::get::<B>(mm, id).await?.ok_or_else(|| not_found(B::ENTITY_TYPE, id))
}

pub(super) fn list_limit(limit: Option<u32>) -> u32 {
	limit.unwrap_or(DEFAULT_LIST_LIMIT).min(MAX_LIST_LIMIT)
}

// region:    --- Support

fn not_found(entity_type: EntityType, id: Id) -> Error {
	format!("{entity_type:?} {id} not found").into()
}

// endregion: --- Support
