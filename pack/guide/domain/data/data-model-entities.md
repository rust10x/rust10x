# Data Model Entities

See [Model Controller Pattern](data-model.md) for the module layout and [Schema Best Practices](data-general.md) for ID and timestamp conventions.

## Structure

- Use one file per entity under `model/entities/`. Order types: read, `EntityForCreate`, `EntityForUpdate`, then supporting types. Add projections (e.g., `ChatShort`) only for callers needing narrower reads. Use aliases (e.g., `ListChatOptions`) to name shared options without defining a new type.

- Exclude generated IDs, managed timestamps, and internal fields from write inputs. Include caller-selected parent IDs on create, optional only for optional relationships. Include them on update only if reassignment is allowed.

- Use `Option<T>` for omittable inputs. Require create fields only if callers must supply them and no valid default exists. Define whether omission uses a model default, a database default, or `NULL`.

- In update inputs, `None` means unchanged. Derive `Default` if the empty patch is valid. Use three states for clearable fields: unchanged, set, and clear.

- Derive Serde traits at serialization boundaries. Keep row mapping in `model/store/` for engine-independent models. For SQLite-only models, see [`modql` for SQLite Models](data-model.md#modql-for-sqlite-models).

- Use enums for closed sets (e.g., authors, execution outcomes). Keep `Display` labels, Serde names, and stored values independent.

## Comment Conventions

- Group declarations and reexports in a `Modules` region in `mod.rs`. In entity files, put imports first and related types between `// region:    --- Types` and `// endregion: --- Types`.

- In read structs, use `// -- Keys` for primary and relationship IDs, `// -- Timestamps` for record timestamps, and `// -- Props` for domain fields (including domain timestamps). Keep that order and leave one blank line between groups.

- Use `///` for domain meaning, constraints, or type roles not evident from the declaration.

## Example

Chat creation requires a title; the description is optional. Messages belong to one chat. Message patches can change content, not the parent or author.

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

Reexport entity types from `model` (e.g., `model::{Chat, Message, Author}`). Require `message.chat_id` to reference `chat.id`. Map authors to `user` and `ai` in the store and reject unknown values. Serde names do not define the SQL mapping.

`ChatForUpdate { title: Some(title) }` sets the title without changing the description. The default patch leaves the row and `mtime` unchanged. Required read fields can be optional on update.

See [Backend Model Controllers](data-model-bmcs.md) for the controllers and store contract for these types.
