//! Maps each controller to its row type, trusted table name, and entity kind.

use crate::model::bmc::base::EntityType;
use modql::SqliteFromRow;
use modql::field::HasSqliteFields;

pub(in crate::model::bmc) trait DbBmc {
	type Entity: HasSqliteFields + SqliteFromRow + Send + 'static;

	const TABLE: &'static str;
	const ENTITY_TYPE: EntityType;
}
