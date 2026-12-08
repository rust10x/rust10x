// region:    --- Modules

mod db;

pub(in crate::model) use db::Db;

pub(in crate::model) const SCHEMA: &str = include_str!("schema.sql");

// endregion: --- Modules
