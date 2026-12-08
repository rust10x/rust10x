# SQLite

For shared conventions, see [Schema Best Practices](data-general.md).

## Cargo Dependencies

```toml
# -- DB
rusqlite = { version = "0.43", features = ["bundled", "uuid", "serde_json", "serialize"] }
modql = { version = "0.9.0", features = ["with-rusqlite"] }
```

- `bundled` builds SQLite instead of linking the system library. `uuid` binds and reads `Uuid` as BLOBs.

- `serde_json` binds and reads JSON. `serialize` exposes database serialization APIs and is not required for JSON.

- `with-rusqlite` enables `modql` SQLite mapping: `Fields` for inputs, `SqliteFromRow` for reads, and `SqliteFromValue`/`SqliteToValue` for scalar wrappers.

## Scalar Enums and Write Inputs

For SQLite-only models, derive `SqliteFromValue` and `SqliteToValue` on enums used in rows or `Fields` structs. List the derives directly or group them in a shared alias such as AIPack and zcoder's `ScalarEnum!`.

Derived enum text is part of the schema. Match variant names to stored labels and test both conversion directions. In `sqlite-design`, `user` and `ai` are stored labels; `Author::User` and `Author::Ai` are caller-facing constants. Display and Serde names are independent.

Use optional patch fields. The sample passes `HasSqliteFields::sqlite_not_none_fields()` to shared CRUD. Omitted updates leave columns unchanged; empty patches skip `mtime`. Omitted inserts use column defaults (`NULL` for the nullable chat description). Clearing requires explicit intent and a bound `NULL`; the sample patch does not support it.

## Storage

- IDs and references: `BLOB` with 16 raw UUID bytes, not text. Bind and read via `Id`, and generate new IDs with `Uuid::now_v7()`.

- `ctime` and `mtime`: `INTEGER NOT NULL` where tracked. Bind and read via `EpochUs`.

- For UUID-keyed tables, use `id BLOB PRIMARY KEY` with `STRICT, WITHOUT ROWID` for type enforcement and no separate rowid.

Create `chat` before `message`. `STRICT` enforces BLOB type; `CHECK` enforces the 16-byte length.

```sql
CREATE TABLE message (
    id      BLOB PRIMARY KEY CHECK (length(id) = 16),
    chat_id BLOB NOT NULL REFERENCES chat(id) CHECK (length(chat_id) = 16),
    ctime   INTEGER NOT NULL,
    mtime   INTEGER NOT NULL,
    author  TEXT NOT NULL,
    content TEXT NOT NULL
) STRICT, WITHOUT ROWID;

CREATE INDEX message_chat_id_ctime_id ON message (chat_id, ctime, id);
```

The index supports listing messages by `chat_id` in `ctime, id` order.

## Store Setup

- Keep connections, schema setup, and execution in `model/store/`. BMCs use generic `mm.db()` methods without accessing raw connections. BMCs supply specialized queries and CRUD metadata. See [Model Manager](data-model-manager.md).

- For a shared in-memory store, initialize one `Connection::open_in_memory()` and share it via `Arc<Mutex<Connection>>`. Separate in-memory connections hold separate data. The mutex serializes access. Persistent stores can use multiple connections.

- Resolve persistent file paths with `simple-fs` before opening them with `rusqlite`.

- Enable `PRAGMA foreign_keys = ON` per connection before transactions. Propagate setup failures. `CREATE TABLE IF NOT EXISTS` permits repeatable setup, not migrations.

- For persistent stores, set a bounded busy timeout per connection. It helps with short contention but does not prevent every `SQLITE_BUSY`.

- Consider WAL for concurrent reads and writes on local files. It still allows one writer; keep writes short.

Initialize the connection before sharing it. `SCHEMA` is static SQL that creates `chat` before `message`.

```rust
use rusqlite::{Connection, Result};
use std::sync::{Arc, Mutex};

fn open_in_memory() -> Result<Arc<Mutex<Connection>>> {
	let conn = Connection::open_in_memory()?;
	conn.pragma_update(None, "foreign_keys", true)?;
	conn.execute_batch(SCHEMA)?;
	Ok(Arc::new(Mutex::new(conn)))
}
```

## Query Helpers

- Use `execute` for affected-row counts. To read an inserted `Id` from SQL, use `INSERT ... RETURNING id` with a typed scalar helper.

- Use `query_row` with `OptionalExtension::optional()` for optional rows or scalars. Only absence becomes `None`. Use `ORDER BY ... LIMIT 1` for ordered first-row lookups.

- Select explicit columns and decode with `SqliteFromRow`. Shared lookups can use `HasSqliteFields::sqlite_columns_for_select()`. Collect lists into `Result<Vec<_>>` to propagate row errors.

- Bind IDs, filters, limits, offsets, and all other values. Use trusted static metadata for identifiers and sorting. Derive write columns, placeholders, and bind order from one field set. Own parameter values before handing them to the blocking task.

- Use single-row `RETURNING` helpers only for statements that can affect at most one row. Reading one result does not limit the write.

- Cache stable, repeated SQL with `prepare_cached`. Check hot queries with `EXPLAIN QUERY PLAN` before adding indexes.

The examples require `Message: SqliteFromRow` and SQLite binding for `Id`.

```rust
use crate::model::{Id, Message};
use modql::SqliteFromRow;
use rusqlite::{Connection, OptionalExtension, Result, params};

fn fetch_message(conn: &Connection, id: Id) -> Result<Option<Message>> {
	conn.query_row(
		"SELECT id, chat_id, ctime, mtime, author, content
		 FROM message WHERE id = ?1",
		params![id],
		Message::sqlite_from_row,
	)
	.optional()
}

fn list_messages_for_chat(conn: &Connection, chat_id: Id, limit: u32) -> Result<Vec<Message>> {
	let mut stmt = conn.prepare_cached(
		"SELECT id, chat_id, ctime, mtime, author, content
		 FROM message WHERE chat_id = ?1 ORDER BY ctime, id LIMIT ?2",
	)?;
	let rows = stmt.query_map(params![chat_id, limit], Message::sqlite_from_row)?;
	rows.collect()
}
```

## Transactions and Async Execution

Keep [BMC operations](data-model-bmcs.md) async so the store can later await pool checkout without changing the public API. Async checkout does not make `rusqlite` nonblocking.

- For atomic writes, acquire one connection and run all statements through a transaction-scoped handle in a synchronous closure. Do not call the outer store from the closure; it can reacquire the same mutex.

- Roll back on closure error. Return success and publish change events only after commit succeeds.

- Run lock acquisition, SQL, and commit or rollback on a blocking executor or database thread, even with an async pool. Never hold the connection lock across `.await`.

- Keep network calls and unrelated work outside transactions. Use `TransactionBehavior::Immediate` when a read-then-write transaction needs the writer lock before reading.

- Cancellation may not stop SQLite work already running. A timed-out write can commit; retry only if duplicate effects are safe.

Run after acquiring the connection on the blocking thread. Dropping the uncommitted transaction rolls it back; call `rollback()` explicitly if rollback failures must surface.

```rust
use rusqlite::{Connection, Result, Transaction};

fn in_transaction<T>(
	conn: &mut Connection,
	write: impl FnOnce(&Transaction<'_>) -> Result<T>,
) -> Result<T> {
	let tx = conn.transaction()?;
	let value = write(&tx)?;
	tx.commit()?;
	Ok(value)
}
```

## Persistent Schema Changes

- Track versions with `PRAGMA user_version` or a migration table. Migrate in order before serving queries.

- Update the version only after its changes succeed, in the same transaction when possible.

- Test fresh creation and supported upgrades. After table rebuilds, run `PRAGMA foreign_key_check`; any returned row is a violation.

## Pending Decisions

- Migration filenames, runner conventions, and supported upgrade window.
