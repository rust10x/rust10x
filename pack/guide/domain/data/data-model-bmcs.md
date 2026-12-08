# Backend Model Controllers

A backend model controller (BMC) exposes typed operations for one entity. It applies model rules and coordinates persistence. The private store owns SQL, connections, row mapping, and transactions. Callers use `model::{ChatBmc, MessageBmc}` without accessing the store.

Expose public queries and commands as `async fn`, including those backed by a synchronous driver such as `rusqlite`. Await typed store operations and let the store handle blocking work. With this API in place, the store can later await connection checkout from an async pool or use an async driver without changing BMC signatures or exposing pool handles. Pure helpers that do not perform I/O, such as `list_limit`, can stay synchronous.

This example uses the types in [Data Model Entities](data-model-entities.md). It assumes `model::Result` uses an application error that accepts `String`, `Id` implements `From<Uuid>` and `Display`, and `ModelManager::store()` gives model code access to the private store.

## Module Wiring

Declare `mod bmc;` in `model/mod.rs`. Keep shared controller code in `bmc/base.rs` and put each controller in its own file under `bmc/`. Reexport the controllers from `bmc/mod.rs` and then from `model/mod.rs`. Keep `base` private.

Use `model/bmc/` when placing the example files below. Their existing file-label comments still show `model/bmcs/`.

```rust
// file: model/bmcs/mod.rs

// region:    --- Modules

mod base;
mod chat_bmc;
mod message_bmc;

pub use chat_bmc::ChatBmc;
pub use message_bmc::MessageBmc;

// endregion: --- Modules
```

## Shared BMC Base

The `Bmc` trait connects an entity to its read, create, and update types. Its entity kind identifies the model in errors and can also identify it in change events. The shared functions enforce ID and timestamp rules without knowing the database engine.

If a store uses generic SQL builders, give those builders static table and column metadata with an explicit mapping from entity to table. Never derive SQL identifiers from caller input. The typed store in this example already knows the table for each operation, so the trait does not repeat table names.

```rust
// file: model/bmcs/base.rs

use crate::model::{EpochUs, Id, Result};
use uuid::Uuid;

// region:    --- Types

pub(super) trait Bmc {
	type Entity;
	type ForCreate;
	type ForUpdate;

	const ENTITY_TYPE: EntityType;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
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
	let now = EpochUs::now();
	insert(input, id, now).await?;
	Ok(id)
}

pub(super) async fn update<B: Bmc>(
	id: Id,
	input: B::ForUpdate,
	write: impl AsyncFnOnce(Id, B::ForUpdate, EpochUs) -> Result<usize>,
) -> Result<usize> {
	write(id, input, EpochUs::now()).await
}

pub(super) async fn get<B: Bmc>(
	id: Id,
	fetch: impl AsyncFnOnce(Id) -> Result<Option<B::Entity>>,
) -> Result<B::Entity> {
	let entity_type = B::ENTITY_TYPE;
	fetch(id)
		.await?
		.ok_or_else(|| format!("{entity_type:?} {id} not found").into())
}

pub(super) fn list_limit(limit: Option<u32>) -> u32 {
	limit.unwrap_or(100).min(1_000)
}
```

## Entity Controllers

Keep entity-specific operations on the controller. For example, `MessageBmc::list_for_chat` takes a typed parent ID, not a raw filter or SQL fragment. Group related public methods in an inherent `impl` and keep the `Bmc` trait implementation separate.

```rust
// file: model/bmcs/chat_bmc.rs

use super::base::{self, Bmc, EntityType};
use crate::model::{Chat, ChatForCreate, ChatForUpdate, Id, ModelManager, Result};

pub struct ChatBmc;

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

impl Bmc for ChatBmc {
	type Entity = Chat;
	type ForCreate = ChatForCreate;
	type ForUpdate = ChatForUpdate;

	const ENTITY_TYPE: EntityType = EntityType::Chat;
}
```

```rust
// file: model/bmcs/message_bmc.rs

use super::base::{self, Bmc, EntityType};
use crate::model::{Id, Message, MessageForCreate, MessageForUpdate, ModelManager, Result};

pub struct MessageBmc;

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

impl Bmc for MessageBmc {
	type Entity = Message;
	type ForCreate = MessageForCreate;
	type ForUpdate = MessageForUpdate;

	const ENTITY_TYPE: EntityType = EntityType::Message;
}
```

## Store Contract

Implement the following async operations on the store. Keep them visible only within `model`.

| Store method | Behavior |
| --- | --- |
| `insert_chat(input, id, now) -> Result<()>` | Insert `id`, `title`, nullable `description`, `ctime`, and `mtime`, using `now` for both timestamps. Bind `None` as SQL `NULL`. |
| `insert_message(input, id, now) -> Result<()>` | Insert `id`, `chat_id`, `author`, `content`, `ctime`, and `mtime`. Enforce the foreign key and propagate insertion errors. |
| `fetch_chat(id) -> Result<Option<Chat>>` | Select an explicit column list, including `description`, by primary key. Decode a `NULL` description as `None`. Return no entity only when no row exists. |
| `fetch_message(id) -> Result<Option<Message>>` | Select by primary key and decode `author`. A decoding error is not a missing row. |
| `update_chat(id, input, mtime) -> Result<usize>` | When `input.title` is `Some`, set `title` and `mtime` for the requested ID and return the affected row count. Otherwise return zero without writing. |
| `update_message(id, input, mtime) -> Result<usize>` | When `input.content` is `Some`, set `content` and `mtime` for the requested ID and return the affected row count. Otherwise return zero without writing. |
| `list_messages_for_chat(chat_id, limit) -> Result<Vec<Message>>` | Filter by `chat_id`, order by `ctime ASC, id ASC`, and apply the supplied limit. Return an empty list if no rows match or the limit is zero. |

Bind all values, including the limit. Consider an index on `message(chat_id, ctime, id)` for the scoped list. `id` breaks timestamp ties; this order does not promise a strict per-chat sequence. Add a cursor API if callers need to read past the limit, and use a store aggregate rather than a bounded list for totals.

## Atomic Writes and Change Events

- Use one store transaction for writes that must succeed together, such as allocating a per-chat sequence and inserting the associated message, or inserting a batch. For create-if-absent, enforce the invariant with a database constraint and conflict handling rather than a read followed by an insert.
- Return write failures unchanged unless the BMC can add useful domain context. A zero-row update means no row was affected, not a successful change. In this example, an empty update is a no-op: it returns zero and does not change `mtime`.
- If the application publishes change events, publish only after the write has succeeded and its transaction has committed. For a row event, include the entity kind, action, entity ID, and relevant parent IDs such as `chat_id`. Skip events for failed or zero-row writes. If the parent ID is needed for an update event, return it from the write or read it inside the same transaction.
- For atomic batches, let one store transaction own all writes. Publish row events after commit if consumers need individual IDs. If consumers only need to refresh a parent-scoped list, one batch event identifying the affected scope is enough. Do not publish for an empty or rolled-back batch.
- Test create and read round trips, timestamp changes on update, missing rows, foreign key rejection, and chat-scoped ordering and limits. For transactions or events, test rollback and verify that failed writes do not publish changes.
