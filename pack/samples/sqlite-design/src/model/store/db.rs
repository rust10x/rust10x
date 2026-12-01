use crate::model::{
	Chat, ChatForCreate, ChatForUpdate, EpochUs, Id, Message, MessageForCreate, MessageForUpdate, Result,
};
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

/// Chat queries and writes
impl Db {
	pub(in crate::model) async fn insert_chat(&self, input: ChatForCreate, id: Id, now: EpochUs) -> Result<()> {
		self.exec(
			"INSERT INTO chat (id, ctime, mtime, title, description) VALUES (?1, ?2, ?2, ?3, ?4)",
			(id, now, input.title, input.description),
		)
		.await?;
		Ok(())
	}

	pub(in crate::model) async fn fetch_chat(&self, id: Id) -> Result<Option<Chat>> {
		self.fetch_first(
			"SELECT id, ctime, mtime, title, description FROM chat WHERE id = ?1",
			[id],
		)
		.await
	}

	pub(in crate::model) async fn update_chat(&self, id: Id, input: ChatForUpdate, mtime: EpochUs) -> Result<usize> {
		let Some(title) = input.title else {
			return Ok(0);
		};
		self.exec(
			"UPDATE chat SET title = ?1, mtime = ?2 WHERE id = ?3",
			(title, mtime, id),
		)
		.await
	}
}

/// Message queries and writes
impl Db {
	pub(in crate::model) async fn insert_message(&self, input: MessageForCreate, id: Id, now: EpochUs) -> Result<()> {
		self.exec(
			"INSERT INTO message (id, chat_id, ctime, mtime, author, content)
			 VALUES (?1, ?2, ?3, ?3, ?4, ?5)",
			(id, input.chat_id, now, input.author, input.content),
		)
		.await?;
		Ok(())
	}

	pub(in crate::model) async fn fetch_message(&self, id: Id) -> Result<Option<Message>> {
		self.fetch_first(
			"SELECT id, chat_id, ctime, mtime, author, content FROM message WHERE id = ?1",
			[id],
		)
		.await
	}

	pub(in crate::model) async fn update_message(
		&self,
		id: Id,
		input: MessageForUpdate,
		mtime: EpochUs,
	) -> Result<usize> {
		let Some(content) = input.content else {
			return Ok(0);
		};
		self.exec(
			"UPDATE message SET content = ?1, mtime = ?2 WHERE id = ?3",
			(content, mtime, id),
		)
		.await
	}

	pub(in crate::model) async fn list_messages_for_chat(&self, chat_id: Id, limit: u32) -> Result<Vec<Message>> {
		self.fetch_all(
			"SELECT id, chat_id, ctime, mtime, author, content
			 FROM message WHERE chat_id = ?1 ORDER BY ctime ASC, id ASC LIMIT ?2",
			(chat_id, limit),
		)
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
