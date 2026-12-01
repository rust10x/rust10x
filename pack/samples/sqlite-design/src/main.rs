// region:    --- Modules

mod demo;
mod model;

// endregion: --- Modules

use model::Result;

#[tokio::main]
async fn main() -> Result<()> {
	demo::run().await
}
