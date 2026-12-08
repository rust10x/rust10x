# Backend Model Controllers

A backend model controller (BMC) exposes typed operations for one entity. It applies model rules, owns entity-specific queries, and coordinates persistence. The private database layer manages connections and transactions, executes SQL, and maps rows generically. Callers use `model::{ChatBmc, MessageBmc}` without accessing the database handle.

Expose public queries and commands as `async fn`, including those backed by a synchronous driver such as `rusqlite`. Await database operations and let the store handle blocking work. With this API in place, the store can later await connection checkout from an async pool or use an async driver without changing BMC signatures or exposing pool handles. Pure helpers that do not perform I/O, such as `list_limit`, can stay synchronous.

These examples follow `pack/samples/sqlite-design`, where `ModelManager::db()` gives model code access to an entity-agnostic database handle. See [Data Model Entities](data-model-entities.md) for the read and write types.

## Module Wiring

Declare `mod bmc;` in `model/mod.rs`. Put each controller in its own file under `bmc/`. Reexport the controllers from `bmc/mod.rs` and then from `model/mod.rs`. Keep `base` and `support` private.

Use `model/bmc/` when placing the example files below. Their existing file-label comments still show `model/bmcs/`.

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

`base.rs` turns a missing row into an entity-specific error and centralizes list limits. The default is 100, the cap is 1,000, and an explicit zero is preserved. Query and decode errors propagate unchanged.

The private `support/` module handles shared SQLite CRUD:

- `db_bmc.rs` maps each controller to its read type, static table name, and entity kind. The read type provides select columns via `HasSqliteFields` and decodes rows via `SqliteFromRow`.

- `crud_fns.rs` builds inserts and updates from the field set supplied by the controller. It uses the same fields for SQL generation and parameter order, and converts values to owned SQLite parameters for the blocking task. It builds primary-key lookups from the read type's explicit column list.

- `prep_fields.rs` generates a UUID v7 `id` and uses one timestamp for both `ctime` and `mtime` on insert. On update, it adds only `mtime`, after the CRUD helper has confirmed the patch is not empty.

Use only static table names and columns derived from model types. Bind IDs and other values rather than interpolating them into SQL.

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

const DEFAULT_LIST_LIMIT: u32 = 100;
const MAX_LIST_LIMIT: u32 = 1_000;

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

Keep entity-specific operations on the controller. Public CRUD methods take typed inputs, and controller helpers extract `sqlite_not_none_fields()` before delegating to shared writes. Specialized operations such as `MessageBmc::list_for_chat` build their own queries and take a typed parent ID, not a raw filter or SQL fragment. The excerpts show how the controllers call shared CRUD and the database handle.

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

Keep `Db` visible only within `model`. The sample exposes generic async `exec` for writes and affected-row counts, `fetch_first<T>` for optional reads, and `fetch_all<T>` for lists. `Db` handles SQLite execution and row decoding without methods such as `insert_chat` or `fetch_message`.

On create, omitted columns use their defaults or, if nullable with no explicit default, become `NULL`. On update, `None` means unchanged. For example, a patch with only `Some(description)` updates that column and `mtime` without changing `title` or `ctime`. A patch with both properties updates both in one statement. Clearing a nullable column requires an explicit state and a bound SQL `NULL`; `ChatForUpdate` does not represent that state.

Bind all values, including the limit. Consider an index on `message(chat_id, ctime, id)` for the scoped list. `id` breaks timestamp ties; this order does not promise a strict per-chat sequence. Add a cursor API if callers need to read past the limit, and use a store aggregate rather than a bounded list for totals.

## Atomic Writes and Change Events

- Use one store transaction for writes that must succeed together, such as allocating a per-chat sequence and inserting the associated message, or inserting a batch. For create-if-absent, enforce the invariant with a database constraint and conflict handling rather than a read followed by an insert.
- Return write failures unchanged unless the BMC can add useful domain context. A zero-row update means no row was affected, not a successful change. In this example, an empty update is a no-op: it returns zero and does not change `mtime`.
- If the application publishes change events, publish only after the write has succeeded and its transaction has committed. For a row event, include the entity kind, action, entity ID, and relevant parent IDs such as `chat_id`. Skip events for failed or zero-row writes. If the parent ID is needed for an update event, return it from the write or read it inside the same transaction.
- For atomic batches, let one store transaction own all writes. Publish row events after commit if consumers need individual IDs. If consumers only need to refresh a parent-scoped list, one batch event identifying the affected scope is enough. Do not publish for an empty or rolled-back batch.
- Test create and read round trips, single-field and multi-field patches, empty patches, missing rows, foreign key rejection, and chat-scoped ordering and limits. For transactions or events, test rollback and verify that failed writes do not publish changes.
