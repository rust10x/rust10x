//! Supplies UUID v7 IDs and matching timestamps on insert, and only `mtime` on update.

use crate::model::{EpochUs, Id, Result};
use modql::field::{SqliteField, SqliteFields};
use uuid::Uuid;

pub(super) fn prep_fields_for_create(fields: &mut SqliteFields) -> Result<Id> {
	let id = Id::from(Uuid::now_v7());
	let now = EpochUs::now()?;
	fields.push(SqliteField::new("id", id));
	fields.push(SqliteField::new("ctime", now));
	fields.push(SqliteField::new("mtime", now));
	Ok(id)
}

pub(super) fn prep_fields_for_update(fields: &mut SqliteFields) -> Result<()> {
	fields.push(SqliteField::new("mtime", EpochUs::now()?));
	Ok(())
}
