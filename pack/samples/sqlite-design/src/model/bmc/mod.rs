// region:    --- Modules

mod base;
mod chat_bmc;
mod message_bmc;

pub(super) use base::SCHEMA;
pub use chat_bmc::ChatBmc;
pub use message_bmc::MessageBmc;

// endregion: --- Modules
