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

- `store/` owns connections, schema setup, SQL execution, and transactions. Declare `mod store;` and restrict access to `model`. Do not reexport the store or expose its handles.

- `common` defines shared types (`Id`, `EpochUs`).

- `entities/` groups types by entity: `Run`, `RunForCreate`, `RunForUpdate`, and optionally a projection such as `RunShort`.

- `bmc/` holds entity controllers (e.g., `RunBmc` in `run_bmc.rs`), shared rules in `base.rs` (e.g., missing rows and list limits), and private SQL builders and field preparation in `support/`.

- Reexport public types and controllers from `model`, e.g. `model::{Id, EpochUs, Run, RunBmc}`.

## Optional Crate Split

- Keep entities and BMCs in one crate by default. Entity types do not depend on controllers or the store.

- If other crates need model types without the backend, move entities and shared values (`Id`, `EpochUs`) into a core crate. Keep BMCs, `ModelManager`, and the private store in the backend.

- The backend depends on core, not the reverse. Keep SQL in the backend and database-specific row mapping in its store. Reexport core types alongside controllers (e.g., `model::{Run, RunBmc}`).

## Backend Model Controller

BMCs take typed inputs and return model types, IDs, or affected-row counts. BMCs own entity-specific queries and table metadata; the store executes SQL and manages transactions. In `sqlite-design`, `ModelManager::db()` exposes an entity-agnostic handle within `model`. See [Backend Model Controllers](data-model-bmcs.md) for shared CRUD.

Use `async fn` for public BMC queries and commands, even with a synchronous driver. The store can later await pool checkout or driver I/O without changing signatures or call sites. Keep blocking database work off async executor threads.

Share ID and timestamp preparation across single-row and batch writes. Do not reuse single-row methods that open separate transactions or publish events. For new schemas, use one UUID v7 `id` as primary key and reference target; separate integer `id` and UUID `uid` are a legacy pattern.

## `modql` for SQLite Models

For SQLite-only models, derive `modql::field::Fields` on types used to build queries or bind values:

```rust
use modql::field::Fields;

#[derive(Debug, Clone, Fields)]
pub struct ChatForCreate {
	pub title: String,
	pub description: Option<String>,
}
```

- Derive `modql::SqliteFromRow` on directly decoded read types, not write-only inputs.

- `HasSqliteFields::sqlite_not_none_fields()` drops `None` fields. Omission uses the database default on insert (`NULL` for nullable columns without a default) and leaves columns unchanged on update. To clear a nullable column, represent that intent explicitly and bind `NULL`.

- Derive `modql::SqliteFromValue` and `modql::SqliteToValue` on scalar wrappers if their inner types support conversion. See [`ScalarStruct!`](../../base/pattern-derive-aliases.md).

For engine-independent models, put SQLite-specific derives and row mapping on private types in `model/store/`.

## Frontend Model Controller

- TODO: Define frontend controller structure, responsibilities, and conventions.

## Shared Types and Data Flow

- TODO: Define the backend/frontend controller boundary: shared types, naming, and data flow.
