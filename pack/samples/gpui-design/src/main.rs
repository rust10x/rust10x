// region:    --- Modules

mod action;
mod app;
mod error;
mod global;
mod support;
mod view;
mod win;

pub use error::{Error, Result};

// endregion: --- Modules

fn main() {
	app::run_app();
}
