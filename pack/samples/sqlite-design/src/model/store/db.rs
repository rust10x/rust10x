use crate::model::Result;
use modql::SqliteFromRow;
use rusqlite::{Connection, OptionalExtension, Params, TransactionBehavior};
use simple_fs::SPath;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::task::spawn_blocking;

pub(in crate::model) struct Db {
	conn: Arc<Mutex<Connection>>,
}

/// Connection and schema initialization
impl Db {
	#[allow(unused)]
	pub(in crate::model) async fn new(path: SPath) -> Result<Self> {
		Self::open(move || {
			let conn = Connection::open(path)?;
			conn.busy_timeout(Duration::from_secs(5))?;
			Ok(conn)
		})
		.await
	}

	pub(in crate::model) async fn new_in_memory() -> Result<Self> {
		Self::open(Connection::open_in_memory).await
	}

	pub(in crate::model) async fn init_schema(&self, schema: &'static str) -> Result<()> {
		self.run(move |conn| {
			let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
			tx.execute_batch(schema)?;
			tx.commit()
		})
		.await
	}
}

// region:    --- Support

/// Blocking SQLite connection and query helpers
impl Db {
	async fn open(open: impl FnOnce() -> rusqlite::Result<Connection> + Send + 'static) -> Result<Self> {
		spawn_blocking(move || {
			let conn = open()?;
			conn.pragma_update(None, "foreign_keys", true)?;
			Ok(Self {
				conn: Arc::new(Mutex::new(conn)),
			})
		})
		.await?
	}

	pub(in crate::model) async fn exec(
		&self,
		sql: impl AsRef<str> + Send + 'static,
		params: impl Params + Send + 'static,
	) -> Result<usize> {
		self.run(move |conn| conn.execute(sql.as_ref(), params)).await
	}

	pub(in crate::model) async fn fetch_first<T>(
		&self,
		sql: impl AsRef<str> + Send + 'static,
		params: impl Params + Send + 'static,
	) -> Result<Option<T>>
	where
		T: SqliteFromRow + Send + 'static,
	{
		self.run(move |conn| conn.query_row(sql.as_ref(), params, T::sqlite_from_row).optional())
			.await
	}

	pub(in crate::model) async fn fetch_all<T>(
		&self,
		sql: impl AsRef<str> + Send + 'static,
		params: impl Params + Send + 'static,
	) -> Result<Vec<T>>
	where
		T: SqliteFromRow + Send + 'static,
	{
		self.run(move |conn| {
			let mut stmt = conn.prepare_cached(sql.as_ref())?;
			let rows = stmt.query_map(params, T::sqlite_from_row)?;
			rows.collect()
		})
		.await
	}

	async fn run<T: Send + 'static>(
		&self,
		f: impl FnOnce(&mut Connection) -> rusqlite::Result<T> + Send + 'static,
	) -> Result<T> {
		let conn = Arc::clone(&self.conn);
		spawn_blocking(move || {
			let mut conn = conn.lock()?;
			Ok(f(&mut conn)?)
		})
		.await?
	}
}

// endregion: --- Support
