use gpui::{App, Global, px};
use gpui_component::Theme;

const REM_SIZE_STEP: f32 = 4.;
const MIN_REM_SIZE: f32 = 4.;

pub struct ThemeState {
	default_rem_size: f32,
	rem_size: f32,
}

impl Global for ThemeState {}

/// Constructor
impl ThemeState {
	pub fn new(rem_size: f32) -> Self {
		let rem_size = rem_size.max(MIN_REM_SIZE);
		Self {
			default_rem_size: rem_size,
			rem_size,
		}
	}
}

/// Accessors
impl ThemeState {
	pub fn rem_size(&self) -> f32 {
		self.rem_size
	}

	pub fn zoom_level(&self) -> i32 {
		((self.rem_size - self.default_rem_size) / REM_SIZE_STEP).round() as i32
	}
}

/// Rem size adjustments
impl ThemeState {
	pub fn set_zoom_level(&mut self, level: i32) {
		self.rem_size = (self.default_rem_size + level as f32 * REM_SIZE_STEP).max(MIN_REM_SIZE);
	}

	pub fn zoom_in(&mut self) {
		self.rem_size += REM_SIZE_STEP;
	}

	pub fn zoom_out(&mut self) {
		self.rem_size = (self.rem_size - REM_SIZE_STEP).max(MIN_REM_SIZE);
	}

	pub fn zoom_reset(&mut self) {
		self.rem_size = self.default_rem_size;
	}
}

/// Apply zoom to all component windows.
impl ThemeState {
	pub fn apply_zoom(app: &mut App, update: impl FnOnce(&mut Self)) {
		let theme_state = app.global_mut::<Self>();
		update(theme_state);
		let rem_size = px(theme_state.rem_size());
		Theme::global_mut(app).font_size = rem_size;
		app.refresh_windows();
	}
}

// region:    --- Tests

#[cfg(test)]
mod tests {
	use super::ThemeState;

	#[test]
	fn set_zoom_level_uses_the_startup_scale_and_clamps_to_the_minimum() {
		let mut theme = ThemeState::new(28.);

		theme.set_zoom_level(2);
		assert_eq!(theme.rem_size(), 36.);
		assert_eq!(theme.zoom_level(), 2);

		theme.set_zoom_level(-99);
		assert_eq!(theme.rem_size(), 4.);
		assert_eq!(theme.zoom_level(), -6);

		theme.set_zoom_level(0);
		assert_eq!(theme.rem_size(), 28.);
		assert_eq!(theme.zoom_level(), 0);
	}

	#[test]
	fn zoom_level_counts_steps_from_the_startup_scale() {
		let mut theme = ThemeState::new(32.);
		assert_eq!(theme.zoom_level(), 0);

		theme.zoom_in();
		assert_eq!(theme.zoom_level(), 1);

		theme.zoom_out();
		theme.zoom_out();
		assert_eq!(theme.zoom_level(), -1);

		for _ in 0..8 {
			theme.zoom_out();
		}
		assert_eq!(theme.zoom_level(), -7);

		theme.zoom_reset();
		assert_eq!(theme.zoom_level(), 0);
	}

	#[test]
	fn zoom_changes_rem_size_in_four_pixel_steps() {
		let mut theme = ThemeState::new(32.);

		theme.zoom_in();
		assert_eq!(theme.rem_size(), 36.);
		theme.zoom_in();
		assert_eq!(theme.rem_size(), 40.);
		theme.zoom_out();
		assert_eq!(theme.rem_size(), 36.);
	}

	#[test]
	fn zoom_out_stops_at_four_pixels() {
		let mut theme = ThemeState::new(6.);

		theme.zoom_out();
		assert_eq!(theme.rem_size(), 4.);
		theme.zoom_out();
		assert_eq!(theme.rem_size(), 4.);
		theme.zoom_in();
		assert_eq!(theme.rem_size(), 8.);
	}

	#[test]
	fn zoom_reset_restores_the_initial_rem_size() {
		let mut theme = ThemeState::new(28.);

		theme.zoom_in();
		theme.zoom_reset();
		assert_eq!(theme.rem_size(), 28.);

		theme.zoom_out();
		theme.zoom_reset();
		assert_eq!(theme.rem_size(), 28.);
	}
}

// endregion: --- Tests
