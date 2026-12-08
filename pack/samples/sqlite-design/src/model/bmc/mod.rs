//! Backend model controllers expose typed operations for each entity.
//!
//! - Entity modules own their inputs and specialized queries.
//! - `base` holds shared model conventions; `support` builds routine CRUD queries.
//! - `Db` executes queries without knowing about specific entities.

// region:    --- Modules

mod base;
mod chat_bmc;
mod message_bmc;
mod support;

pub use chat_bmc::ChatBmc;
pub use message_bmc::MessageBmc;

// endregion: --- Modules
