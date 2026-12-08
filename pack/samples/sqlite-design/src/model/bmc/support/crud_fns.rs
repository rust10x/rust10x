//! Field-driven SQLite CRUD shared by entity controllers.
//!
//! - Uses the same fields for write clauses and bind order, and owns values for blocking execution.
//! - Skips empty patches before adding `mtime`.

use super::db_bmc::DbBmc;
use super::prep_fields::{prep_fields_for_create, prep_fields_for_update};
use crate::model::{Id, ModelManager, Result};
use modql::field::{HasSqliteFields, SqliteFields};
use rusqlite::params_from_iter;
use rusqlite::types::{ToSql, ToSqlOutput, Value, ValueRef};

pub(in crate::model::bmc) async fn create<B: DbBmc>(mm: &ModelManager, mut fields: SqliteFields) -> Result<Id> {
	// Prepare fields before deriving the columns and placeholders so both include any fields added here.
	let id = prep_fields_for_create(&mut fields)?;
	let sql = format!(
		"INSERT INTO {} ({}) VALUES ({})",
		B::TABLE,
		fields.sql_columns(),
		fields.sql_placeholders()
	);
	mm.db().exec(sql, params_from_iter(fields_to_values(&fields)?)).await?;
	Ok(id)
}

pub(in crate::model::bmc) async fn get<B: DbBmc>(mm: &ModelManager, id: Id) -> Result<Option<B::Entity>> {
	let sql = format!(
		"SELECT {} FROM {} WHERE id = ?",
		B::Entity::sqlite_columns_for_select(),
		B::TABLE
	);
	mm.db().fetch_first(sql, [id]).await
}

pub(in crate::model::bmc) async fn update<B: DbBmc>(
	mm: &ModelManager,
	id: Id,
	mut fields: SqliteFields,
) -> Result<usize> {
	// Check before preparation adds `mtime`, which would turn an empty patch into a write.
	if fields.fields().is_empty() {
		return Ok(0);
	}

	prep_fields_for_update(&mut fields)?;
	let sql = format!("UPDATE {} SET {} WHERE id = ?", B::TABLE, fields.sql_setters());
	let mut values = fields_to_values(&fields)?;
	values.push(to_sqlite_value(&id)?);
	mm.db().exec(sql, params_from_iter(values)).await
}

// region:    --- Support

fn fields_to_values(fields: &SqliteFields) -> Result<Vec<Value>> {
	// Preserve the field order for positional binds and own the values for blocking execution.
	fields.values_as_dyn_to_sql_vec().into_iter().map(to_sqlite_value).collect()
}

fn to_sqlite_value(value: &dyn ToSql) -> Result<Value> {
	match value.to_sql()? {
		ToSqlOutput::Owned(value) => Ok(value),
		ToSqlOutput::Borrowed(value) => match value {
			ValueRef::Null => Ok(Value::Null),
			ValueRef::Integer(value) => Ok(Value::Integer(value)),
			ValueRef::Real(value) => Ok(Value::Real(value)),
			ValueRef::Text(value) => {
				// Reject invalid UTF-8 rather than silently changing the text being bound.
				let text = std::str::from_utf8(value).map_err(|err| format!("Invalid SQLite text: {err}"))?;
				Ok(Value::Text(text.to_owned()))
			},
			ValueRef::Blob(value) => Ok(Value::Blob(value.to_vec())),
		},
		#[allow(unreachable_patterns)]
		_ => Err("Unsupported ToSqlOutput type".into()),
	}
}

// endregion: --- Support
