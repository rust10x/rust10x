# Model Controller Pattern

For schema conventions, see [Schema Best Practices](data-general.md).

## Module Layout

```text
model/
  mod.rs
  store/
    mod.rs
    ...
  common.rs          (or common/mod.rs)
  entities/
    mod.rs
    run.rs
    ...
  bmc/
    mod.rs
    base.rs
    run_bmc.rs
    ...
```

- `store/` owns connections, schema setup, SQL execution, and transactions. Declare it with `mod store;` in `model/mod.rs`. Restrict its entry points to `model` and its descendants. Never reexport the store or expose its handles publicly.

- `common` defines shared types (`Id`, `EpochUs`).

- `entities/` groups types by entity. In `run.rs`: `Run`, `RunForCreate`, `RunForUpdate`, and optionally `RunShort` for lists that need only a few fields.

- `bmc/` contains shared backend model controller code and entity-specific controllers. Put shared model rules such as missing-row errors and list limits in `base.rs`, and `RunBmc` in `run_bmc.rs`. When controllers share SQL builders and field preparation, group those helpers in a private `bmc/support/` module.

- Reexport public types and controllers from `model`, e.g. `model::{Id, EpochUs, Run, RunBmc}`.

## Optional Crate Split

- Keep `model/entities/` and `model/bmc/` in the same crate by default. These are responsibility boundaries, not crate boundaries. Keep entity types independent of controllers and the store.

- If other crates need the model types without depending on the backend, move `model/entities/` and shared value types such as `Id` and `EpochUs` into a core crate. Keep `model/bmc/`, `ModelManager`, and the private `model/store/` in the backend crate.

- The backend depends on core, not the reverse. Keep database-specific row mapping and SQL in the backend store. The backend can reexport core types alongside its controllers so backend callers can still use `model::{Run, RunBmc}`.

## Backend Model Controller

Expose entity operations through the BMC. Accept entity-specific inputs such as `RunForCreate` and `RunForUpdate`. Return model types or IDs. Keep entity-specific queries and table mappings in the BMC layer, and leave SQL execution and transaction mechanics to `model/store/`. In `sqlite-design`, `ModelManager::db()` gives model code access to a private database handle that does not know about concrete entities. See [Backend Model Controllers](data-model-bmcs.md) for the shared CRUD pattern.

Make public BMC queries and commands `async fn`, even when the underlying database driver is synchronous. An async connection pool may need to await a connection when all connections are in use, and an async driver may also need to await query execution. The store can adopt either later without changing BMC signatures or requiring existing callers to add `.await`. Until then, the store is responsible for moving blocking database work off async executor threads.

Reuse shared ID and timestamp preparation across single-row and batch writes. Reuse the rules, not a single-row controller method that opens its own transaction or publishes an event. For new schemas, use one UUID v7 `id` as both the primary key and the reference target. A separate integer `id` and UUID `uid` are an existing-schema pattern, not the default.

## `modql` for SQLite Models

For a SQLite-only model, derive `modql::field::Fields` on types whose fields the store uses to build queries or bind values. For example, `ChatForCreate` requires a title and accepts an optional description:

```rust
use modql::field::Fields;

#[derive(Debug, Clone, Fields)]
pub struct ChatForCreate {
	pub title: String,
	pub description: Option<String>,
}
```

- Derive `modql::SqliteFromRow` on read types such as `Chat` when the store decodes query results directly into them. A write-only input does not need this derive.

- `HasSqliteFields::sqlite_not_none_fields()` omits optional fields set to `None`. Use it only when omission is intended: on insert, an omitted column uses its database default (or `NULL` if nullable and no default is set); on update, it is left unchanged. To clear a nullable column, represent that intent separately and have the store write `NULL`.

- For scalar wrappers such as `Id` and `EpochUs`, use `modql::SqliteFromValue` and `modql::SqliteToValue` when their inner types support SQLite conversion. See [Derive Aliases Best Practices](../../base/pattern-derive-aliases.md) for the `ScalarStruct!` example.

If the model needs to work across database engines, keep SQLite-specific derives and row mapping on private types in `model/store/`.

## Frontend Model Controller

- TODO: Define the frontend model controller structure, responsibilities, and conventions.

## Shared Types and Data Flow

- TODO: Define how the backend and frontend controllers relate, including shared types, naming, and data flow.
