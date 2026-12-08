use super::Result;
use super::store::{Db, SCHEMA};
use simple_fs::SPath;

pub struct ModelManager {
	db: Db,
}

/// Constructor
impl ModelManager {
	pub async fn new(db_path: Option<SPath>) -> Result<Self> {
		let db = match db_path {
			Some(path) => Db::new(path).await?,
			None => Db::new_in_memory().await?,
		};
		let db = init_db(db).await?;
		Ok(Self { db })
	}
}

/// Accessors
impl ModelManager {
	pub(in crate::model) fn store(&self) -> &Db {
		&self.db
	}
}


// region:    --- Support

async fn init_db(db: Db) -> Result<Db> {
	db.init_schema(SCHEMA).await?;
	Ok(db)
}

// endregion: --- Support
