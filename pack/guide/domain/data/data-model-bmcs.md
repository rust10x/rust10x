# Backend Model Controllers

A backend model controller (BMC) exposes typed operations for one entity, applies model rules, and owns its queries. The private `Db` manages connections and transactions, executes SQL, and decodes rows generically. Callers use `model::{ChatBmc, MessageBmc}`, not `Db`.

Use `async fn` for public queries and commands. Await the store, which handles blocking work and can later await pool checkout or driver I/O without changing BMC signatures or exposing pool handles. Pure helpers such as `list_limit` stay synchronous.

Examples follow `pack/samples/sqlite-design`. See [Data Model Entities](data-model-entities.md) for input and output types.

## Module Wiring

Declare `mod bmc;` in `model/mod.rs`. Use one file per controller in `model/bmc/` (the example labels say `model/bmcs/`). Reexport controllers through `bmc/mod.rs` and `model/mod.rs`; keep `base` and `support` private.

```rust
// file: model/bmcs/mod.rs

// region:    --- Modules

mod base;
mod chat_bmc;
mod message_bmc;
mod support;

pub use chat_bmc::ChatBmc;
pub use message_bmc::MessageBmc;

// endregion: --- Modules
```

## Shared Rules and CRUD

`base.rs` reports entity-specific missing-row errors and propagates query and decode errors. List limits default to 100, cap at 1,000, and preserve zero.

The private `support/` module handles shared SQLite CRUD:

- `db_bmc.rs` defines controller metadata: read type, static table name, and entity kind. The read type supplies columns via `HasSqliteFields` and decoding via `SqliteFromRow`.

- `crud_fns.rs` builds writes and bind order from the same field set. It owns parameters for blocking execution and builds primary-key reads from explicit columns.

- `prep_fields.rs` adds UUID v7 `id` and equal `ctime` and `mtime` on insert. On update, it adds only `mtime` after the empty-patch check.

Use static table names and type-derived columns. Bind all values.

```rust
// file: model/bmcs/base.rs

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

fn not_found(entity_type: EntityType, id: Id) -> Error {
	format!("{entity_type:?} {id} not found").into()
}
```

## Entity Controllers

Controller write helpers pass `sqlite_not_none_fields()` from typed inputs to shared CRUD. Specialized operations own their queries and accept typed filters, such as a parent `Id`, not raw SQL fragments.

```rust
// file: model/bmcs/chat_bmc.rs

use super::base::{self, EntityType};
use super::support::{self, DbBmc};
use crate::model::{Chat, ChatForCreate, ChatForUpdate, Id, ModelManager, Result};
use modql::field::HasSqliteFields;

pub struct ChatBmc;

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

impl DbBmc for ChatBmc {
	type Entity = Chat;

	const TABLE: &'static str = "chat";
	const ENTITY_TYPE: EntityType = EntityType::Chat;
}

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
```

```rust
// file: model/bmcs/message_bmc.rs

use super::base;
use crate::model::{Id, Message, ModelManager, Result};

pub struct MessageBmc;

impl MessageBmc {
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
```

## Database Handle and Write Semantics

Keep `mm.db()` and `Db` inside `model`. Expose generic async `exec` (affected-row count), `fetch_first<T>` (optional row), and `fetch_all<T>` (list), not entity-specific methods.

On create, omission uses the column default (`NULL` if nullable with no default). On update, only supplied fields and `mtime` change, in one statement; `ctime` stays fixed. Clearing requires explicit intent and a bound `NULL`; `ChatForUpdate` cannot clear a description.

Bind the limit. Consider `message(chat_id, ctime, id)` for the scoped list. `id` breaks timestamp ties, not establishes a per-chat sequence. Use cursors to page past the limit and aggregates for totals.

## Atomic Writes and Change Events

- Use one transaction for atomic writes (e.g., sequence allocation plus insert, or a batch). For create-if-absent, use a constraint and conflict handling, not read-then-insert.

- Propagate write failures unless adding domain context. Zero affected rows means no change. An empty patch returns zero without touching `mtime`.

- Publish events only after commit; skip failed and zero-row writes. Row events include entity kind, action, ID, and relevant parent IDs. Return required parent IDs from the write or read them in the same transaction.

- For batches, emit row events if consumers need individual IDs, or one scope event if they only refresh a parent-scoped list. Skip empty and rolled-back batches.

- Test create/read round trips, single-field, multi-field, and empty patches, missing rows, foreign keys, scoped ordering, and limits. Where applicable, test rollback and verify failed writes emit no events.
