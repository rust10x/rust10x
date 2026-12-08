# Model Manager

`ModelManager` owns the initialized store. Pass `&ModelManager` to backend model controllers (BMCs) so related operations use the same database. BMCs define entity operations; the store executes SQL and manages connections and transactions.

See [Model Controller Pattern](data-model.md) for layout and [Backend Model Controllers](data-model-bmcs.md) for the SQLite sample's `mm.db()` accessor.

## Module Wiring and Visibility

- Define `ModelManager` in `model/model_manager.rs`. Declare the module and reexport the type from `model/mod.rs`.
- Keep `mod store;` private. Restrict the store type and accessor to `model`. Do not expose connection or transaction handles publicly.
- Return the manager only after store initialization succeeds. Propagate initialization errors.

## Explicit Construction

Construct the manager at startup and pass it to callers. Use a fresh manager with an isolated store for each test that needs independent state.

Here `Store::new()` initializes an in-memory database. For persistence, accept a path or configuration and resolve the path with `simple-fs` before passing it to the driver. Use an async constructor when setup needs async I/O.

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

For one manager per process with synchronous initialization, use a private `OnceLock<Result<ModelManager>>`. The getter below converts borrowed errors to owned strings. Use explicit construction or a getter that preserves the error type if callers need typed errors.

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

`OnceLock` caches the first result, including failure. Initialize explicitly at startup to surface errors before serving requests or to allow retries. Pass even a singleton to BMCs; do not fetch it inside controllers.

## Maintenance

Put model-wide maintenance on the manager and delegate database work to the store. For example, `trim()` returns the number of records removed; `db_size()` reports a storage metric in bytes.

- Define retention and trim timing. Clear previous runs at startup only if their records are disposable. Use one transaction for atomic cleanup across tables.
- Define the size metric. SQLite page count times page size measures database pages, not live row data or process memory. Deleting rows may not reduce it.
