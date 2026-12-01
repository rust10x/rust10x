# Data Model Entities

See [Model Controller Pattern](data-model.md) for the module layout and [Schema Best Practices](data-general.md) for ID and timestamp conventions.

## Structure

- Put each entity and its related types in one file under `model/entities/`. Put the primary read type first, then `EntityForCreate`, `EntityForUpdate`, and supporting types such as domain enums and list option aliases. Add a projection such as `ChatShort` only when a caller needs a narrower read. An alias such as `ListChatOptions` can give shared list options an entity-specific API name without introducing a new type.

- Keep generated IDs, managed timestamps, and internal fields out of create and update inputs. Include a relationship ID in the create input when the caller chooses the parent; make it optional only if the relationship itself is optional. Include it in the update input only when callers may change the relationship.

- Use `Option<T>` for inputs the caller may omit. For `EntityForCreate`, keep properties required only when there is no valid default and the caller must supply them. An omitted create property can use a model or database default, or become `NULL`, depending on the operation's contract.

- Use `Option<T>` for `EntityForUpdate` properties, with `None` meaning "leave unchanged." Derive `Default` when it produces a valid empty patch. If a nullable property can be cleared, use an explicit three-state type to distinguish unchanged, set, and clear.

- Derive Serde traits when types cross a serialization boundary. For an engine-independent model, keep database row mapping in `model/store/`. For SQLite-only models, see [`modql` for SQLite Models](data-model.md#modql-for-sqlite-models) for when to derive `Fields` and `SqliteFromRow`.

- Use enums for closed sets of domain values, such as authors or execution outcomes. If a domain enum has explicit `Display` labels, treat them separately from Serde names and database values.

## Comment Conventions

- Use a `Modules` region in `mod.rs` for declarations and reexports. In entity files, put imports first, then group the entity and related types between `// region:    --- Types` and `// endregion: --- Types`.

- In read structs, use `// -- Keys`, `// -- Timestamps`, and `// -- Props` in that order, with one blank line between groups. Put the primary key and relationship IDs under `Keys`, record timestamps such as `ctime` and `mtime` under `Timestamps`, and domain fields under `Props`. A domain timestamp, such as when an execution ended, can be a property rather than a record timestamp.

- Use `///` doc comments to explain domain meaning, constraints, or a supporting type's role when the declaration alone does not convey it. Do not repeat what the field or type name already says.

## Example

A `Chat` represents a human and AI conversation. Creating a chat requires a `title` but not a `description`. Each `Message` belongs to one chat and records its author and content. `MessageForUpdate` can optionally change the content, but cannot move the message or change its author.

```rust
// file: model/entities/mod.rs

// region:    --- Modules

mod chat;
mod message;

pub use chat::*;
pub use message::*;

// endregion: --- Modules
```

```rust
// file: model/entities/chat.rs

use crate::model::{EpochUs, Id};
use serde::{Deserialize, Serialize};

// region:    --- Types

/// A conversation between a human and an AI.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chat {
	// -- Keys
	pub id: Id,

	// -- Timestamps
	pub ctime: EpochUs,
	pub mtime: EpochUs,

	// -- Props
	pub title: String,
	pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatForCreate {
	pub title: String,
	pub description: Option<String>,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct ChatForUpdate {
	pub title: Option<String>,
}

// endregion: --- Types
```

```rust
// file: model/entities/message.rs

use crate::model::{EpochUs, Id};
use serde::{Deserialize, Serialize};

// region:    --- Types

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MessageForCreate {
	pub chat_id: Id,
	pub author: Author,
	pub content: String,
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct MessageForUpdate {
	pub content: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Author {
	User,
	Ai,
}

// endregion: --- Types
```

Reexport the entity types from `model` so callers can use `model::{Chat, Message, Author}`. Define `message.chat_id` as a required foreign key to `chat.id`. The store maps `Author::User` and `Author::Ai` to `user` and `ai` and rejects unknown stored values. The Serde attribute defines the wire names, not the SQL mapping.

`ChatForUpdate { title: Some(title) }` replaces the title without changing the description. `ChatForUpdate::default()` leaves the entire row unchanged, including `mtime`. A required column in the read type can still be optional in an update input.

See [Backend Model Controllers](data-model-bmcs.md) for the controllers and store contract for these types.
