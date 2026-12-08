//! Shared SQLite CRUD entry points and controller metadata.

// region:    --- Modules

mod crud_fns;
mod db_bmc;
mod prep_fields;

pub(super) use crud_fns::{create, get, update};
pub(super) use db_bmc::DbBmc;

// endregion: --- Modules
