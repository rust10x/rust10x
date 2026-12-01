use derive_more::{Display, From};

pub type Result<T> = core::result::Result<T, Error>;

#[derive(Debug, Display, From)]
#[display("{self:?}")]
pub enum Error {
	#[from(String, &String, &str)]
	Custom(String),

	MutexPoison,

	// -- Externals
	#[from]
	Rusqlite(rusqlite::Error),

	#[from]
	Join(tokio::task::JoinError),

	#[from]
	SystemTime(std::time::SystemTimeError),

	#[from]
	TryFromInt(std::num::TryFromIntError),
}

// region:    --- Froms

/// Mutex poisoning conversion
impl<T> From<std::sync::PoisonError<T>> for Error {
	fn from(_err: std::sync::PoisonError<T>) -> Self {
		Self::MutexPoison
	}
}

// endregion: --- Froms

// region:    --- Error Boilerplate

/// Standard error integration
impl std::error::Error for Error {}

// endregion: --- Error Boilerplate
