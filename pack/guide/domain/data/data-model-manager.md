# Model Manager

`ModelManager` owns the initialized store for a model. Pass `&ModelManager` to backend model controllers (BMCs) so related operations use the same database. The manager controls the store's lifetime, BMCs implement entity operations, and the store owns SQL, connections, and transactions.

See [Model Controller Pattern](data-model-patterns.md) for the module layout and [Backend Model Controllers](data-model-bmcs.md) for controller examples using `mm.store()`.

## Module Wiring and Visibility

- Define `ModelManager` in `model/model_manager.rs`. Declare `mod model_manager;` and reexport `ModelManager` from `model/mod.rs`.
- Keep `mod store;` private. Make `Store` and the manager's `store()` accessor visible only within `model`. Do not expose a connection or transaction handle through the manager's public API.
- Initialize the store before returning the manager. Propagate initialization failures so callers never receive a partially initialized model.

## Explicit Construction

Construct the manager at application startup and pass it to the code that needs it. Use a fresh manager with an isolated store for each test that needs independent state.

This example assumes `Store::new()` opens and initializes an in-memory database. For a persistent store, accept the path or configuration as a constructor argument and use `simple-fs` to handle the filesystem path before passing it to the database driver. Use an async constructor if initialization requires async I/O.

```rust
// file: model/model_manager.rs

use super::Result;
use super::store::Store;

pub struct ModelManager {
	store: Store,
}

impl ModelManager {
	pub fn new() -> Result<Self> {
		let store = Store::new()?;
		Ok(Self { store })
	}
}

impl ModelManager {
	pub(in crate::model) fn store(&self) -> &Store {
		&self.store
	}
}
```

For how an in-memory SQLite store shares a single connection and handles blocking work, see [SQLite](data-sqlite.md).

## Optional Process-Wide Manager

If the application needs exactly one manager per process and initialization is synchronous, a `OnceLock<Result<ModelManager>>` can initialize it on first access. Keep the static private. The getter below converts a borrowed initialization error to an owned string; callers that need typed initialization errors should use explicit construction or choose a getter that preserves the error type.

```rust
// file: model/model_manager.rs

use std::sync::OnceLock;

static INSTANCE: OnceLock<Result<ModelManager>> = OnceLock::new();

pub fn get_model_manager() -> core::result::Result<&'static ModelManager, String> {
	INSTANCE
		.get_or_init(ModelManager::new)
		.as_ref()
		.map_err(|err| err.to_string())
}
```

This caches the first result, including an error. Use explicit startup initialization if errors should surface before serving requests or if initialization failures must be retryable. Even with a singleton, pass the manager to BMCs rather than having controllers fetch it themselves.

## Maintenance

Put model-wide maintenance on the manager when the application needs it. For example, `trim()` can apply a retention policy and return the number of records removed, while `db_size()` can report a storage metric in bytes. Both delegate database work to the store.

- Define the retention policy and when trimming runs. Clearing prior records at the start of a run is suitable only when those records are disposable. If cleanup spans related tables and must succeed as a unit, use one store transaction.
- Document what any size metric measures. In SQLite, page count times page size reports the bytes represented by database pages, not live row data or process memory. Deleting rows does not necessarily reduce that value.
