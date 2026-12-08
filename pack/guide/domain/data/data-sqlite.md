# SQLite

For shared conventions, see [Schema Best Practices](data-general.md).

## Cargo Dependencies

```toml
# -- DB
rusqlite = { version = "0.43", features = ["bundled", "uuid", "serde_json", "serialize"] }
modql = { version = "0.9.0", features = ["with-rusqlite"] }
```

- `bundled` builds SQLite from bundled source rather than relying on the system library. `uuid` enables binding and reading `Uuid` values as BLOBs.

- `serde_json` supports binding and reading JSON values. `serialize` exposes SQLite database serialization APIs; it is not needed for JSON columns.

- `modql`'s `with-rusqlite` feature enables SQLite field, row, and scalar mapping. Use `Fields` for writable inputs, `SqliteFromRow` for read types, and `SqliteFromValue` and `SqliteToValue` for wrappers such as `Id` and `EpochUs`.

## Scalar Enums and Write Inputs

For a SQLite-only model, derive `SqliteFromValue` and `SqliteToValue` on an enum used in a row or a `Fields` struct. This is the SQLite portion of the `ScalarEnum!` derive alias used in AIPack and zcoder. An alias is useful when several types share the same derives; a small sample can list the derives directly.

Treat the derived enum text as part of the schema. Choose variant names that match the stored labels and verify both encoding and decoding against those labels. In `sqlite-design`, the variant names preserve the existing lowercase `user` and `ai` values, while `Author::User` and `Author::Ai` are caller-facing constants. Display and Serde naming are separate concerns.

Use optional properties for partial updates. In `sqlite-design`, the BMC passes `HasSqliteFields::sqlite_not_none_fields()` to shared CRUD helpers. Omitted update fields stay unchanged, and the helper checks for an empty patch before generating `mtime`. On create, an omitted column uses its database default if one exists. The sample omits a missing chat description, which becomes `NULL` because the column is nullable and has no explicit default. To clear an existing description, represent that intent explicitly and bind SQL `NULL`; the sample's patch type does not support clearing it.

## Storage

- IDs and references: `BLOB` with 16 raw UUID bytes, not text. Bind and read via `Id`, and generate new IDs with `Uuid::now_v7()`.

- `ctime` and `mtime`: `INTEGER NOT NULL` where tracked. Bind and read via `EpochUs`.

- For UUID-keyed tables, use `id BLOB PRIMARY KEY` with `STRICT, WITHOUT ROWID` for type enforcement and no separate rowid.

For example, a message belongs to a chat. Create the `chat` table before using this schema. `STRICT` enforces the BLOB type, not the byte length, so use `CHECK` constraints if SQLite must enforce the 16-byte representation.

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

- Keep connections, schema setup, and SQL execution helpers in `model/store/`. In `sqlite-design`, BMCs use `mm.db()` to call generic `exec`, `fetch_first`, and `fetch_all` methods without accessing raw connections. BMCs own specialized queries and provide the table and field metadata for shared CRUD. See [Model Manager](data-model-manager.md) for ownership and initialization.

- For a shared in-memory store, open one `Connection::open_in_memory()`, initialize it, and share it via `Arc<Mutex<Connection>>`. Independent in-memory connections do not share their data, and the mutex serializes access. Persistent stores do not require this single-connection pattern.

- For a persistent store, use `simple-fs` to construct and resolve the database file path, then pass it to `rusqlite` to open the connection.

- Set `PRAGMA foreign_keys = ON` on each connection before starting transactions that rely on foreign keys. Propagate setup failures before returning the initialized store. `CREATE TABLE IF NOT EXISTS` can make initial setup repeatable, but it does not migrate an existing schema.

- For persistent stores, set a bounded busy timeout on each connection. It helps with short lock contention but does not resolve every `SQLITE_BUSY` case.

- Consider WAL for local files when readers and writers need to overlap. WAL still allows only one writer; it does not replace short write transactions.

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

- Use `execute` for writes that return an affected-row count. Use `INSERT ... RETURNING id` with a typed scalar helper when the caller needs the inserted `Id`.

- Use `query_row` with `OptionalExtension::optional()` for optional single-row or scalar results. Only the no-row case becomes `None`; SQL and decoding errors still propagate. For an ordered first-row lookup, use `ORDER BY ... LIMIT 1` rather than fetching the full result set.

- Select explicit columns for typed reads and use `SqliteFromRow` to decode them. For shared lookups, the BMC can generate the column list with `HasSqliteFields::sqlite_columns_for_select()`. For lists, collect the mapped rows into a `Result<Vec<_>>` so a bad row fails the query instead of being silently dropped.

- Bind every value, including IDs, filter values, limits, and offsets. Build identifiers and sort expressions only from trusted, static metadata. When using `Fields` to build writes, derive columns, placeholders, and bound values from the same field set. The sample converts the field values into owned SQLite parameters before passing them to `Db`, so the blocking task does not borrow from the input.

- Use a single-row `RETURNING` helper only when the statement can affect at most one row. Reading one returned row does not limit the write to one row.

- Use `prepare_cached` for frequently repeated SQL with stable text, and check hot queries with `EXPLAIN QUERY PLAN` before adding indexes.

These store helpers assume `Message` derives `SqliteFromRow` and `Id` supports SQLite binding. Only a missing row becomes `None`; a decode error fails either query.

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

Keep BMC queries and commands async even though `rusqlite` is synchronous. Let BMCs await the store's generic database operations, and keep synchronous SQLite calls and connection locking inside the store's blocking task or dedicated database thread. See [Backend Model Controllers](data-model-bmcs.md) for the public API convention.

This boundary matters when the store later adopts an async pool: connection checkout can wait for an available connection without changing the BMC API. An async checkout does not make `rusqlite` queries nonblocking. If the pool still supplies `rusqlite` connections, run SQL and transaction work off async executor threads.

- For atomic writes, acquire the connection once and pass a transaction-scoped handle to a synchronous closure. Run all statements through that handle. Calling the outer store from inside the closure can try to reacquire the same mutex.

- Commit only if the closure succeeds, and roll back on error. Return success only after commit succeeds. Publish any model change events after commit, as described in [Backend Model Controllers](data-model-bmcs.md).

- `rusqlite` and `std::sync::Mutex` block even inside `async fn`. In an async service, put lock acquisition, SQL execution, and commit or rollback on a blocking executor or dedicated database thread. Never hold a connection lock across `.await`.

- Keep network calls and unrelated work outside the transaction. Consider `TransactionBehavior::Immediate` for a read-then-write transaction that should acquire the writer lock before reading.

- Dropping the async caller does not necessarily stop started SQLite work. A timed-out write can still commit; retry only when safe against duplicate effects.

Run this helper after acquiring the connection inside the blocking task. An error from `write` returns before commit; dropping the uncommitted transaction rolls it back. Use explicit `rollback()` if rollback failures must be reported.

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

- Track the schema version with `PRAGMA user_version` or a migration table. Apply migrations in order before serving queries.

- When a migration can run in a transaction, update the schema version in that same transaction. Do not record a version before its changes succeed.

- Test fresh creation and upgrades from supported versions. After rebuilding tables, run `PRAGMA foreign_key_check` and treat any returned row as a violation.

## Pending Decisions

- TODO: Define migration file naming, runner conventions, and the supported upgrade window.
