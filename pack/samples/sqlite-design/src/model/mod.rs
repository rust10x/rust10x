// region:    --- Modules

mod bmc;
mod common;
mod entities;
mod error;
mod model_manager;
mod store;

pub use bmc::{ChatBmc, MessageBmc};
pub use common::{EpochUs, Id};
pub use entities::{Author, Chat, ChatForCreate, ChatForUpdate, Message, MessageForCreate, MessageForUpdate};
pub use error::{Error, Result};
pub use model_manager::ModelManager;

#[cfg(test)]
#[path = "mod_tests.rs"]
mod tests;

// endregion: --- Modules
